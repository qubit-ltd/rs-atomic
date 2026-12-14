# Qubit Atomic 0.19 设计记录

本文记录 `qubit-atomic 0.19.x` 的设计背景，属于历史设计材料，不是当前 API 参考。当前签名、行为和迁移方式以[中文使用手册](user_guide.zh_CN.md)及 rustdoc 为准；部分早期提案措辞可能与最终实现不同。本文基于工作区 0.18.1 和[更早的历史设计](atomic_design.v0.19-design-notes.zh_CN.md)。

## 1. 评审摘要

希望调用者先回答三个问题。这个值代表什么？更新失败时需要什么信息？它是否还负责发布别的数据？常规代码应当能直接写出答案。

```rust
use qubit_atomic::Atomic;
use qubit_atomic::atomic::primitive::AtomicU64;

static NEXT_ID: AtomicU64 = AtomicU64::const_new(1);

fn allocate(next: &Atomic<u64>) -> Result<u64, &'static str> {
    let id = next.relaxed().try_fetch_inc().map_err(|_| "ID 已耗尽")?;
    Ok(id)
}

fn main() -> Result<(), &'static str> {
    let id = allocate(&NEXT_ID)?;
    assert_eq!(id, 1);
    assert_eq!(NEXT_ID.load_relaxed(), 2);
    Ok(())
}
```

`AtomicU64` 是 `Atomic<u64>` 的别名，静态变量可直接传给泛型容器的使用方。读写用 `load_relaxed()`、`store_relaxed(v)`，读改写用 `relaxed().try_fetch_inc()`。视图不提供 `load` 或 `store`。这里 `?` 传播的是转换后的业务错误，调用者也可以直接保留失败时观察到的整数。

默认路径不要求解释 CAS 循环，也不要求传入两个内存序。保留 Java 原子类中“取旧值、取新值、条件替换、函数式更新”的可读性，使用 Rust 的所有权、闭包和 `Result` 表达失败与生命周期。**不承诺 Java volatile 的全局顺序语义。**

| 评审决策 | 0.19 提案 | 代价 |
| --- | --- | --- |
| 默认内存序 | 统一为 Acquire / Release / AcqRel，四个整数方法的默认顺序加强，另提供借用视图 | 默认无法满足需要全局总序的协议 |
| 条件更新 | 统一为 `Result<成功值, 拒绝时的观察值>` | 只关心成功的调用者多写一次 `.ok()` |
| 整数 | 普通加减环绕，显式提供检查式、饱和式、有界操作 | 需在 API 文档首屏说明溢出策略 |
| 状态计数 | 检查式计数和有界增减 | 只保证本次更新符合边界，不跟踪资源所有权 |
| 引用与共享 | 保留 Arc 快照，用标准 `Arc` 共享容器 | 删除四个共享包装类型 |
| 适用范围 | 标量、计数和引用快照。高级协议留给调用方 | 不承诺覆盖所有 std 用法 |
| 工具链 | 整个 workspace 统一 MSRV 1.100.1，Edition 2024 | 生产代码、示例、测试、Loom 和基准使用同一版本下限 |

本库只处理原子操作。资源许可的申请、归还和生命周期管理属于资源预算层，已有 `rs-budget` 的 `ManagedResourcePool` 覆盖这一职责。后续如需原子计数实现，在 `rs-budget` 中评估。两个库之间不因此新增依赖。

## 2. 从并发问题选择抽象

原子性只覆盖一个存储位置的一次操作。设计围绕能被一次提交保持的不变量展开。读取一次后做决定，再调用写入，即使两次都用 SeqCst，也会有竞争窗口。

| 需求 | 推荐表达 | 必须明确的边界 |
| --- | --- | --- |
| 采样序号、包序号 | `Atomic<u64>` 的环绕自增 | 允许重复，跨回绕比较另订协议 |
| 进程内唯一 ID、批量领取区间 | 检查式取旧值并加 N | 耗尽策略、重启和多进程唯一性由上层负责 |
| 请求量、字节数、丢包量 | Relaxed 饱和加法 | 饱和后失去精确总数，不发布业务数据 |
| 活跃数、余额变化 | `AtomicCount`、`AtomicSignedCount` 或定宽整数 | 禁止环绕，财务定点值另定舍入和单位 |
| 并发连接数、已使用字节 | 有界批量加减 | 计数器无法判断谁有权归还、是否已重复归还 |
| 动态阈值、按需唤醒 | 有界更新 | 阈值只是本次输入，不与另一个原子值联动 |
| 首次初始化选主、取消标记 | bool CAS 或小整数状态机 | 抢到初始化权不代表初始化已完成 |
| 脏位、功能位、事件合并 | 位运算、`swap(0)` | 重复事件会合并，不能充当事件队列 |
| 高水位、最近时间戳 | 整数 `fetch_max` | 需要可比较的同一时钟域，另行处理回绕 |
| 测量值、浮点聚合 | 位级 CAS，显式数值策略 | 并发加法顺序影响舍入，不保证可复现 |
| 路由表、配置热更新 | `AtomicRef<Snapshot>` | 一次读取后复用同一快照 |
| 一致更新多个字段 | 单个不可变快照、打包状态字或锁 | 多个独立原子没有事务性 |
| 高频分片统计、等待通知、持久化序列 | 专用计数器、同步原语或外部存储 | 读取精度、阻塞、持久性分别需要额外协议 |

选型原则是先确定不变量，再确定数据宽度和顺序。简单的 `std::sync::atomic` 已经准确表达意图、需要 FFI 布局、裸指针回收或特殊平台指令时，直接使用底层工具。采用率以减少重复并发逻辑衡量，不设清零 std 调用的目标。

## 3. 公共类型和所有权

| 根导出 | 值域与构造 | 能力 |
| --- | --- | --- |
| `Atomic<T>` | `new(T)`，T 为 bool、全部标准有符号及无符号整数、f32、f64 | 读写、CAS、更新和按类型开放的运算 |
| `AtomicCount` | `const new(usize)`、`const zero()` | 非负、检查式加减 |
| `AtomicSignedCount` | `const new(isize)`、`const zero()` | 可过零、检查式加减 |
| `AtomicRef<T>` | `new(Arc<T>)`、`from_value(T)` | 非空 Arc 快照、身份 CAS |
| `RmwOrder`、`Rmw<'a, T>` | 读改写顺序及借用视图 | 集中选择更新顺序 |

- 所有标量都使用 `Atomic<T>`。`atomic::primitive` 下的 15 个名称是类型别名，例如 `pub type AtomicU64 = Atomic<u64>;`。别名与原类型共享方法、视图、trait 实现和类型身份。
- 标量支持 `into_inner(self) -> T`。容器均不实现 Copy、隐式快照 Clone、基于当前值的 Eq、Hash 或 Ord。禁止经普通可变引用和原子访问同时修改同一存储。
- `Arc<Atomic<T>>`、`Arc<AtomicCount>`、`Arc<AtomicRef<T>>` 直接表达共享。结构体已经由 Arc 持有时，内部字段通常无需再套 Arc。
- 标量类型集合封闭。所有原子操作均通过固有方法调用。后端 trait、宏和模型检查适配器不作为公共扩展点。
- 不接受任意 `Copy`、裸指针、任意枚举的位重解释。枚举用私有原子整数和穷尽解码封装，保留非法值处理。可空快照可先用 `AtomicRef<Option<T>>`，其空态仍有分配和身份。
- 线程安全随存储类型传播。跨线程共享引用快照要求载荷满足相应 Send + Sync 约束。禁止手写放宽 auto trait。无稳定布局、跨进程共享、信号处理安全或所有平台无锁的承诺。

### 3.1 导出路径与泛型能力

第 3 节表中的类型及以下补充项均从 `qubit_atomic` 根导出，并可通过 `qubit_atomic::atomic` 访问。标量别名只在 `qubit_atomic::atomic::primitive` 下导出，包括 AtomicBool、AtomicF32、AtomicF64，以及与每个标准整数一一对应的 AtomicI8 至 AtomicI128、AtomicU8 至 AtomicU128、AtomicIsize 和 AtomicUsize。

运行期使用 `Atomic::new(1_u64)` 或 `AtomicU64::new(1)`。静态初始化在每个支持的具体类型上定义专有的 `pub const fn const_new(value: T) -> Self`，直接构造该类型的私有后端。使用 `AtomicU64::const_new(1)` 或 `Atomic::<u64>::const_new(1)`，避免多个同名构造函数的解析歧义。泛型 `T: AtomicValue` 只保证普通 `new`。计数器继续提供 const 的 `new` 和 `zero`。

后端存储与派发留在私有层，别名不参与派发。避免让内部存储反过来引用自身别名而形成递归类型。静态构造直接使用后端的安全构造函数，不为泛型 const 初始化引入裸指针转换或自行维护对齐。

| 补充导出 | 约束或用途 |
| --- | --- |
| `CountRmw<'a, T>` | 借用计数器，T 限于 usize、isize，不能通过视图修改计数策略 |
| `SnapshotGuard<T>` | 引用快照的只读保护对象 |
| `AtomicValue: Copy + Send + Sync + 'static` | 所有标量，提供读写、交换、CAS 和函数式更新的泛型约束 |
| `AtomicNumber: AtomicValue` | 整数与浮点共享的加减方法 |
| `AtomicInteger: AtomicNumber` | 整数的位运算、检查式、饱和式及有界运算 |
| `AtomicUnsignedInteger: AtomicInteger` | 无符号整数的批量有界加减 |
| `AtomicFloat: AtomicNumber` | f32、f64 的浮点泛型约束 |

五个能力 trait 均公开且密封。bool 只实现 AtomicValue，布尔专属方法在具体 bool 类型上定义。有符号整数目前无需额外约束。默认 `Atomic<T>` 的加减共享泛型实现，需要 `T: AtomicNumber` 及对应的数值后端约束。有序 `Rmw` 加减由具体整数和浮点类型实现，详见[§6.1 整数](#61-整数)。计数视图的无符号专属操作只对 `CountRmw<'_, usize>` 开放。

### 3.2 标准 trait 契约

| 类型 | 标准 trait |
| --- | --- |
| `Atomic<T>` 及其别名 | Default、From<T>、Debug、Display，默认值取 T 的默认值 |
| AtomicCount、AtomicSignedCount | Default 为零，分别保留 From<usize>、From<isize>，保留 Debug、Display |
| AtomicRef<T> | T 支持时分别提供 Debug、Display，无隐式初值 |
| SnapshotGuard<T> | Deref<Target = T>，T 支持时提供 Debug |
| RmwOrder | Copy、Clone、Debug、PartialEq、Eq、Hash |
| Rmw、CountRmw | Copy、Clone，复制借用和顺序，共享原存储 |

容器格式化只读一次快照，Display 格式化该值，Debug 可附带类型名。格式化不会锁定后续状态。共享通过 Arc 表达，Send、Sync 按底层类型和载荷约束自动推导。

### 3.3 返回值使用规则

- 给纯读取方法（含 `load*`、`is_*`）、`Rmw`、`CountRmw`、`SnapshotGuard` 标记 `#[must_use]`，防止创建视图或获取快照后意外丢弃。
- CAS 和可拒绝更新返回的 `Result` 已要求处理。确实允许拒绝时可显式忽略，禁止在封装内部丢失错误信息。
- 无条件修改本身就是有效用途。`store`、`swap`、无条件的 `fetch_*`、`*_and_get` 及两种计数器的普通增减均不额外标记 `#[must_use]`。

## 4. 一次操作的结果

### 4.1 标量最小接口

下表省略 `&self`，所有结果均来自本次操作。成功后其他线程可能已经再次写入。

| 方法 | 返回 | 语义 |
| --- | --- | --- |
| `load()` / `store(value)` | `T` / `()` | 一次读 / 一次写 |
| `swap(value)` | `T` | 无条件交换，返回旧值 |
| `compare_exchange(expected, new)` | `Result<T, T>` | 强 CAS，成功返回旧值，失败返回观察值 |
| `compare_exchange_weak(expected, new)` | `Result<T, T>` | 可虚假失败，只适合重试协议 |
| `compare_and_exchange(current, new)` | `T` | 保留的强 CAS 便捷方法，返回观察值，调用方自行判断是否等于 expected |
| `compare_and_exchange_weak(current, new)` | `Result<T, T>` | 弱 CAS 便捷方法，显式保留成功/失败形状 |
| `compare_set*` | `Result<(), T>` | 强/弱版本都以单元值表达成功，失败保留实际值 |
| `fetch_update(f)` / `update_and_get(f)` | `T` | `FnMut(T) -> T`，返回旧值 / 新值 |
| `try_fetch_update(f)` / `try_update_and_get(f)` | `Result<T, T>` | `FnMut(T) -> Option<T>`，成功返回旧值 / 新值 |
| `try_update_with(f)` | `Result<R, E>` | `FnMut(T) -> Result<(T, R), E>`，提交候选并带回自定义结果 |

统一用 `fetch_*` 表达旧值，`*_and_get` 表达新值。`try_` 更新在拒绝时返回观察值，竞争由库内部重试，显式 CAS 表达单次比较。保留 `compare_set*`、`compare_exchange*` 和兼容的 `compare_and_exchange*` 便捷形状；已移除旧版 `inner()`、`ArcAtomic*`、`fork()`、`fetch_*_with_ordering`、旧 guard Arc 方法和导出的测试辅助入口，替代方式见迁移表。禁止把观察值等于预期值当作 weak CAS 成功的证据。

`try_update_with` 解决“返回本次提交派生的结果”和“携带业务错误”两个问题。例如原子领取半开区间，同步返回整个范围。

```rust
fn reserve(next: &Atomic<u64>, n: u64) -> Result<std::ops::Range<u64>, u64> {
    next.relaxed().try_update_with(|start| {
        if n == 0 { return Err(start); }
        let end = start.checked_add(n).ok_or(start)?;
        Ok((end, start..end))
    })
}
```

假设从 10 领取 3 个编号，成功返回 `10..13` 并存入 13。若竞争者先推进到 12，必须重算并返回 `12..15`。只有最终成功的那次尝试能决定返回值。需要失败时的原值和原因时用 `E = (T, Reason)`。

### 4.2 线性化、重试与异常

1. 先读当前值，闭包产生候选及临时结果，或直接拒绝。拒绝的线性化点是提供该输入的读或失败 CAS。返回时该值可能已过时。拒绝不执行写入，无 Release 效果。
2. 对候选做 CAS。成功的线性化点是该次 RMW。返回新值必须使用提交的候选，禁止提交后重新 load。即使候选等于旧值，也必须完成承诺的 RMW，不能擅自退化为纯读。
3. CAS 失败时丢弃临时结果和候选，使用观察值重试。闭包可能运行多次，含虚假失败。禁止在闭包内发送消息、发放外部资源或依赖精确调用次数。临时对象的 Drop 也可能产生副作用。外部动作应放在成功分支，提交与外部动作之间没有事务保证。
4. 闭包在提交前 panic，本次尝试不写入，其他线程和回调自身的写入不会回滚。提交后旧对象析构 panic 不能撤销提交。不捕获 panic，不引入中毒状态。
5. 不保证公平、重试上界或每个线程必然前进。昂贵构造、不可重复执行、需要超时或取消时，用一次强 CAS 加外部策略或锁。不能以值相同推断期间无人修改，ABA 需要版本协议。

## 5. 内存序是操作的属性

同一对象可能同时需要低成本采样和发布操作。把顺序固定在对象类型上会迫使调用者为一个例外绕开封装。设计采用默认方法和临时借用视图，不改变原对象的配置。

| 操作 | 默认 | 显式入口 |
| --- | --- | --- |
| 读 | Acquire | `load_relaxed()`、`load_seq_cst()` |
| 写 | Release | `store_relaxed(v)`、`store_seq_cst(v)` |
| 单次 RMW、CAS、更新循环 | AcqRel / Acquire | `relaxed()`、`seq_cst()`、`rmw(order)` 后调用同名方法 |

`Rmw<'a, T>` 只借用一个标量，不拥有状态，不提供读写、提取后端或二次改序。计数器提供受限的对应视图 `CountRmw<'a, T>`，只开放计数操作。两类视图都标记 must_use，无分配。顺序通过以下封闭枚举表达，避免无效 load/store 组合。

| RmwOrder | 成功 | 初读、重试读及失败 |
| --- | --- | --- |
| Relaxed | Relaxed | Relaxed |
| Acquire | Acquire | Acquire |
| Release | Release | Relaxed |
| AcqRel | AcqRel | Acquire |
| SeqCst | SeqCst | SeqCst |

`x.relaxed()` 等价于 `x.rmw(RmwOrder::Relaxed)`，`seq_cst()` 同理。单指令无失败的 RMW 只用成功序。预设不穷举所有合法组合。视图只开放 RMW，防止出现 `rmw(RmwOrder::Release).load()` 或 `rmw(RmwOrder::Acquire).store(v)` 等非法组合。即使是 Relaxed，读取也统一写成 `x.load_relaxed()`。引用快照按第 9 节独立处理。

两个快捷入口 `relaxed()` 和 `seq_cst()` 均为正式 API。0.18.1 中整数 `fetch_inc`、`fetch_dec`、`fetch_add`、`fetch_sub` 的默认顺序是 Relaxed，0.19 统一改为 AcqRel。迁移时按第 11.1 节逐处确认。

### 5.1 选择依据

默认初读和失败序为 Acquire。若 `Err(observed)` 来自一次观察到对应 Release 发布或其释放序列的读取，后续读取可依赖这次同步。拒绝不发布数据，观察到相同的数值也不能证明观察到了特定轮次。

- 独立指标或只需唯一性的编号可以 Relaxed。观察到计数增长不意味着能够读取对应任务的结果。
- 发布数据时，写方先准备数据再 Release 发布标记，读方 Acquire 观察到相应发布后才能依赖此前写入。数据本身还要有安全的访问与生命周期协议。标记可复用时需要区分轮次。
- 获得唯一执行权可用 `started.compare_exchange(false, true).is_ok()`。初始化可能失败时用 Idle / Initializing / Ready / Failed，明确回滚与等待策略；一次性初始化优先考虑 OnceLock。
- 多个独立位置的算法若依赖所有参与操作的统一顺序，逐项按证明选择 SeqCst。仅把某一次操作改成 SeqCst 无法补全协议。跨位置快照优先发布一个整体。
- 读改写的 Acquire 不提供 Release 写，Release 不提供 Acquire 读。不能用 Relaxed 观察到归零就推断所有参与者的工作已发布。

不提供全局开关、线程局部默认值或由编译 feature 改变语义的配置。性能收益取决于目标和竞争，不能从顺序名称推导具体延迟。

### 5.2 与标准库互操作

当前 API 删除通用 `inner()`。仅在目标平台和类型确实使用兼容 std 存储时提供相应标准访问器。它们借用同一存储，不分配、不复制值，调用方负责保持与其他访问一致的同步协议。

| 类型 | 入口 | 返回类型示例 |
| --- | --- | --- |
| 整数和 bool | `as_std_atomic(&self)` | `&std::sync::atomic::AtomicU64`、`&std::sync::atomic::AtomicBool` |
| f32、f64 | `as_std_bits(&self)` | 分别为 `&std::sync::atomic::AtomicU32`、`&std::sync::atomic::AtomicU64` |

本 crate 要求目标支持 8、16、32、64 位和指针宽度的原子操作。`as_std_atomic()` 仅适用于由受支持的 std 标量原子支持的类型；浮点 `as_std_bits()` 返回底层 std 整数位原子，不是 std 浮点原子。128 位类型使用 `portable-atomic`，没有 std 原子访问器；portable fallback 可能使用锁。跨平台泛型代码不能假设这些访问器存在。计数器和引用不暴露后端。

## 6. 标量运算

### 6.1 整数

表中 `x` 是本次观察值，`delta` 与存储同型。除标明返回新值外，均返回旧值。泛型 `Atomic<T>` 的 `fetch_add/sub` 仅在 `T: AtomicNumber` 且 `T::Primitive: AtomicNumberOps<Value = T>` 时可用，对整数和浮点数共用并采用默认顺序。整数和浮点数的有序加减适用于支持相应操作的具体实现。泛型有序视图的加减是早期提案，尚未实现。表中其余整数专属操作仅在相应具体特化上可用。所有整数类型遵循相同规则，debug 与 release 行为一致。

| 方法族 | 候选或拒绝规则 | 结果 |
| --- | --- | --- |
| `fetch_inc/dec()`、`fetch_add/sub(delta)` | wrapping 加减 | T |
| `inc/dec_and_get()`、`add/sub_and_get(delta)` | 同上，返回新值 | T |
| `try_fetch_inc/dec()`、`try_fetch_add/sub(delta)` | checked 加减，越界拒绝 | Result<T,T> |
| `try_inc/dec_and_get()`、`try_add/sub_and_get(delta)` | 同上，返回新值 | Result<T,T> |
| `fetch_saturating_add/sub(delta)` | 同类型的 saturating 运算 | T |
| `try_fetch_inc_up_to(limit)`（有符号和无符号） | checked_add(1) 成功且候选 ≤ limit；候选可等于 limit，极值溢出仍拒绝 | Result<T,T> |
| `try_fetch_dec_down_to(floor)`（有符号和无符号） | checked_sub(1) 成功且候选 ≥ floor；候选可等于 floor，极值溢出仍拒绝 | Result<T,T> |
| 无符号 `try_fetch_add_up_to(delta, limit)` | checked_add 成功且候选 ≤ limit | Result<T,T> |
| 无符号 `try_fetch_sub_down_to(delta, floor)` | checked_sub 成功且候选 ≥ floor | Result<T,T> |
| `fetch_and/or/xor(mask)`、`fetch_not()` | 位运算 | T |
| `fetch_min/max(v)` | 同型整数序，允许结果相等 | T |

斜线表示展开，例如 `inc_and_get` 和 `dec_and_get`。有符号值可传负增量，减法直接调用对应减法原语，禁止先对 MIN 取负。上界可达，下界可达。检查条件前不求值 `x + 1`，避免 `then_some` 的提前求值。饱和后返回旧值不能判断丢失量，需要精确溢出信息时用检查式操作。

- `Atomic::<u8>::new(255)` 的 `fetch_inc()` 返回 255、存 0；从相同初始值调用 `try_fetch_inc()` 得到 `Err(255)`、保持 255；`fetch_saturating_add(1)` 返回 255、存 255。
- 以 1 初始化的 `try_fetch_inc()` 只发放 1 到 MAX−1，MAX 作为耗尽哨兵。确需发放 MAX 时，用 `try_fetch_update(|x| (x != 0).then(|| x.wrapping_add(1)))`，0 永久表示耗尽。禁止用 `fetch_inc` 后检查旧值来防止回绕。
- `fetch_or(mask) & mask == 0` 表示这些位此前全部为零。若要求仅在全部空闲时置位，应使用条件更新。先检查再无条件 OR 会抢占其他线程的位。

不为所有运算生成“算术策略 × 取新旧值 × 指定顺序”的笛卡尔积。非常用乘除、累积、移位、限幅等通过函数式更新表达。例如 `x.try_fetch_update(|v| v.checked_div(delta))` 同时处理除零与 MIN / -1。只要结果可以从成功旧值无歧义地推出，就不再为低频操作添加取新值别名。

### 6.2 bool

提供 `fetch_set()`、`fetch_clear()`、`fetch_not()`、`fetch_and/or/xor(bool)`，均返回旧值。`set_if_false`、`set_if_true` 仍是便捷入口，返回 `Result<(), actual>`。有序 bool 位运算可用 `flag.rmw(order).fetch_update(|old| old & mask)`；它返回旧值，显式使用所选 RMW 顺序，且竞争可能导致闭包重试。无条件置位即使已为 true 也执行 RMW。只允许一方从 false 转到 true 时使用强 CAS。取消标记只记录状态，不唤醒阻塞任务，不保证请求被处理。

### 6.3 f32、f64

底层分别按 u32、u64 位表示进行读写和比较。正负零的位模式不同，相同 NaN 位模式可匹配，不同 payload 不匹配。判断成功必须匹配 Result。无算术的交换保持原始位模式。算术结果遵循该浮点运算本身，不承诺 NaN payload 不变。

提供 `fetch_add/sub(delta)` 和 `add/sub_and_get(delta)`。浮点加减可能产生无穷、NaN 或舍入到原值。有限值约束可用 `try_update_and_get(|x| { let y = x + delta; y.is_finite().then_some(y) })`。乘除、不同 NaN 策略的最大最小值、全序比较由调用方在闭包中明确。取新值返回已提交的确切位模式，禁止二次计算。需要确定性归约时改用固定顺序的批量聚合。

## 7. 计数器

`AtomicCount` 和 `AtomicSignedCount` 保护算术语义。前者适合活跃量，后者适合正负偏差。定宽协议字段用 `Atomic<u64>` 等。两者都没有 store、reset、任意闭包更新或直接可写的 inner。需要周期清零的指标用普通整数 `swap(0)`，避免重置仍有持有者的活跃数。

| 方法 | 约定 |
| --- | --- |
| `load()`、`load_relaxed()`、`load_seq_cst()` | 读取当前样本 |
| `is_zero()`、`is_positive()`、有符号的 `is_negative()` | 单次默认读取，仅供观察 |
| `inc()`、`dec()`、`add(delta)`、`sub(delta)` | 返回新值，越界 panic 且本次不写入 |
| `try_inc()`、`try_dec()`、`try_add(delta)`、`try_sub(delta)` | 返回 Ok(新值) 或 Err(观察值) |
| `try_inc_up_to(limit)`、`try_dec_down_to(floor)` | 新值分别 ≤ limit、≥ floor 且无溢出时返回 Ok(新值)，否则返回 Err(观察值) |
| 仅非负的 `try_add_up_to(delta, limit)` | checked_add 成功且新值 ≤ limit 才提交 |
| 仅非负的 `try_sub_down_to(delta, floor)` | checked_sub 成功且新值 ≥ floor 才提交 |

两种计数器都提供 `relaxed(&self)`、`seq_cst(&self)`、`rmw(&self, order: RmwOrder)`。三个入口对 `AtomicCount` 均返回 `CountRmw<'_, usize>`，对 `AtomicSignedCount` 均返回 `CountRmw<'_, isize>`。视图只包含上表的修改方法，保留各自的结果契约。

边界一律约束新值，并包含端点。非负计数器的 `try_inc_up_to(limit)` 等价于 `try_add_up_to(1, limit)`，`try_dec_down_to(floor)` 等价于 `try_sub_down_to(1, floor)`。无符号标量的对应方法遵循相同条件，成功时取旧值。批量有界操作只接受无符号类型，避免负增量反转方向而绕开另一侧边界。有符号的自定义区间用整数标量的条件更新表达。

计数器的短名统一返回新值，便于 `if pending.dec() == 0 { … }`。只有这次从 1 到 0 的转换触发分支。未来仍可有新的 1 → 0，永久关闭需要单独的封闭协议。非负计数为零时 try_dec 拒绝，有符号计数则可降到 −1。增量为零仍检查边界，通过时执行 RMW。

在 `Drop` 中优先使用 `try_dec()` 或 `try_sub(delta)`。失败表明计数不变量可能被破坏，应走不会 panic 的诊断路径，保留错误信息。栈展开时再次 panic 可能导致进程终止，析构路径也不能依赖 `debug_assert!` 避免这一风险。

动态阈值在操作开始前取样。例如当前为 7、阈值刚降至 5，额外申请应拒绝，原有占用可正常释放。若要求“缩容和申请严格串行”，需将容量和占用打包为一个原子状态或用锁。独立读两个原子值无法提供该保证。

## 8. 有界批量更新示例

用定宽整数记录已使用字节。一次申请必须全额计入或完全拒绝。先检查 `used + size <= limit` 再单独写入，既可能算术溢出，也可能让两个线程同时通过检查。

```rust
let bytes = Atomic::<u64>::new(6);
assert_eq!(bytes.try_fetch_add_up_to(4, 10), Ok(6));   // 旧值 6，存入 10
assert_eq!(bytes.try_fetch_add_up_to(1, 10), Err(10)); // 不写入
assert_eq!(bytes.try_fetch_sub_down_to(3, 7), Ok(10)); // 旧值 10，存入 7
assert_eq!(bytes.try_fetch_sub_down_to(1, 7), Err(7));

let count = AtomicCount::new(6);
assert_eq!(count.try_add_up_to(4, 10), Ok(10));        // 计数器返回新值
```

两个标量方法均返回成功前的旧值或拒绝时的观察值。阈值包含端点，增量为零仍检查边界。若当前值为 MAX，增加 1 即使上限为 MAX 也拒绝。计数器复用相同的检查和提交逻辑，从成功旧值与增量推导新值，无需再次读取。

并发时，两个线程从 6 各加 3，上限为 10，且没有其他写入。恰好一次返回 `Ok(6)`，另一次返回 `Err(9)`。这里仅约束一次数值变化，调用者仍需确保所有写入遵守同一边界。

## 9. 引用快照

`AtomicRef<T>` 要求 `T: Sized`，持有一个非空 `Arc<T>`。适合读多写少、一次发布完整配置的场景。底层采用 arc-swap，保持自己的读保护和回收协议。不给它套用标量的顺序表，也不暴露弱 CAS。

**发布保证。** 写方通过 `store`、`swap`、成功的 CAS 或函数式更新发布快照。读方通过 `load` 或 `load_guard` 观察到该次发布时，发布前的初始化写入对读方可见。契约约束可见性，不指定后端的单条指令或全局总序。发布后通过内部可变性进行的修改仍需独立同步。

| 方法 | 契约 |
| --- | --- |
| `load() -> Arc<T>` | 持有快照，适合保存、跨线程交付或跨 await 使用 |
| `load_guard() -> SnapshotGuard<T>` | 库自己的只读保护对象，Deref 到 T，适合短读，不承诺始终零成本 |
| `store(Arc<T>)`、`swap(Arc<T>) -> Arc<T>` | 发布新快照，后者返回旧快照 |
| `compare_exchange(&Arc<T>, Arc<T>) -> Result<Arc<T>, Arc<T>>` | 按分配身份强比较，成功返回旧 Arc，失败返回观察到的 Arc |
| `fetch_update`、`update_and_get` | 回调 `FnMut(&Arc<T>) -> Arc<T>`，分别返回旧、新 Arc |
| `try_fetch_update`、`try_update_and_get` | 回调返回 Option<Arc<T>>，拒绝时返回 Err(观察到的 Arc) |
| `try_update_with` | 回调从 &Arc<T> 产生 Result<(Arc<T>, R), E>，只返回成功尝试的 R 或拒绝的 E |
| `SnapshotGuard::as_arc(&self) -> &Arc<T>` | 借用已检查快照的身份，供强 CAS 使用 |
| `SnapshotGuard::into_arc(self) -> Arc<T>` | 消耗 guard，持有同一快照，不重新读取容器 |

```rust
use qubit_atomic::AtomicRef;
use std::sync::Arc;

fn advance(version: &AtomicRef<u64>, next: u64) -> Result<Arc<u64>, Arc<u64>> {
    let guard = version.load_guard();
    if next <= *guard {
        return Err(guard.into_arc());
    }
    version.compare_exchange(guard.as_arc(), Arc::new(next))
}
```

这里先检查版本，再用同一分配的身份比较。若并发写方已替换快照，CAS 返回它观察到的 Arc。若改为再次 `load()` 作为预期值，可能覆盖尚未检查的新版本。

短读使用 guard。同一线程持有大量 guard 可能耗尽后端的快速读取槽位，后续读取会走较慢的路径。长期保存、跨线程交付或跨 `.await` 时优先使用 `load()` 或 `into_arc()`。guard 的 Send、Sync 由实际后端和载荷自动推导，不承诺所有载荷都能跨线程。对 `AtomicRef<Option<T>>`，临时构造的 `Arc::new(None)` 与已存储的空快照身份不同，比较时应使用实际读取的 Arc。

读者必须复用一次 load 的结果。两次 load 之间可能已经换版。Arc 保护生命期，不冻结内部可变数据。要得到逻辑不可变快照，载荷也必须遵守不可变协议。旧版本直到最后一个持有者释放才可回收，慢读者可能导致峰值内存上升。

比较用 `Arc::ptr_eq` 语义。相同内容的不同分配不匹配。持有预期 Arc 能防止该分配被回收复用，却无法识别 A → B → 同一个 A。需要识别中间更新时，所有写入路径每次发布都必须创建新分配，回滚旧内容也一样。若还要记录版本，必须从当前快照以 checked_add 生成下一版本，通过同一次身份 CAS 发布，冲突后重算，版本耗尽时拒绝。重新发布旧 Arc 会同时恢复旧身份和旧版本号，单靠快照内的版本字段无法检测这种 ABA。CAS 消耗候选 Arc，失败时如需复用须提前保留 clone。高竞争且构造昂贵时优先串行化写方。禁止用基于裸指针读取后自行增加引用计数的方式替代受保护读取。

## 10. 实现边界与成本

1. 单个标量只有一份原子存储。普通路径不携带运行期策略字段，不需要堆分配。支持的常用宽度优先 std，128 位使用 portable-atomic，其他宽度在缺少原生支持时仅在经验证的 portable 后端可用时开放。明确列出目标支持表，无法满足时编译期说明。禁止用普通可变值模拟原子访问。
2. 标量别名直接使用泛型容器的实现。默认方法和常量顺序视图走可内联的同一核心。能直接使用原生 fetch 指令的操作优先直接转发，整数取反优先用 `fetch_xor(!0)`，布尔取反用 `fetch_xor(true)`，布尔置位和清除用 `swap(true)`、`swap(false)`。环绕加减的新值由成功旧值和 wrapping 运算派生。不能用先写后补偿实现 checked 或有界更新。
3. 优先复用后端的条件更新。标准整数用 std 的 `try_update`，浮点通过对应整数位存储更新，128 位通过私有 `AtomicTryUpdate` 适配 `portable-atomic` 的 `fetch_update`。布尔值按相同契约转发。取新值或携带 R、E 时只保留最后一次回调的结果，重试前丢弃上一次候选结果。仅在后端无法表达契约时使用私有 CAS 循环。引用更新沿用受保护的身份比较。计数器复用整数操作。Loom 通过内部适配层复用生产状态转换，不公开 testing 模块。
4. 整个 workspace 的 MSRV 固定为 Rust 1.100.1，Edition 2024，使用 std。库、依赖解析、示例、文档、测试、Loom 和基准均以该版本为最低验收环境。各成员的 Cargo 配置、项目工具链和 CI 保持一致。
5. 不承诺 wait-free、硬实时、所有宽度 lock-free 或所有后端零成本。不自动添加缓存行填充。高竞争下同一写热点仍会串行化，分片计数的读取精度和成本不同，留给专门抽象。0.19 不引入 no_std、async runtime、序列化或持久化协议。

## 11. 用真实需求检验设计

以下仅用于解释设计取舍。上游构建、测试、CI 和基准只使用自有最小场景，不引用或检出使用本库的项目。

| 本次观察的生产用法 | 数量 | 目标写法 | 迁移时检查 |
| --- | ---: | --- | --- |
| 检查式自增 | 7 | `next.relaxed().try_fetch_inc()` 或 `next.try_fetch_inc()` | ID 取旧值还是新值，失败是否需要原值 |
| 条件占位 | 6 | `used.try_inc_up_to(limit)` | 计数器返回新值，旧值需求用标量 |
| 饱和累加 | 4 | `bytes.relaxed().fetch_saturating_add(n)` 或默认顺序 | 是否使用旧值，是否发布数据 |
| 检查式自减 | 2 | `pending.try_dec()` | 归零触发条件和重复归还 |
| 耗尽哨兵 | 1 | `next.relaxed().try_fetch_update(next_state)` | MAX 允许发放一次，0 拒绝 |
| 条件生命周期切换 | 1 | `state.compare_exchange(RUNNING, SHUTTING_DOWN)` | 保留优雅关闭的目标态，运行态有多种编码时改用闭包 |

这 21 处只代表特定更新方法的样本，不能推出全库覆盖率或开发者的选择动机。示例保留两种常见顺序。真实替换还要核对字段类型、外部接口、错误映射、工具链和同一变量的其他访问。

### 11.1 从 0.18.x 迁移

**四个整数方法调用形式不变，默认内存序从 Relaxed 加强为 AcqRel。** 泛型写法和具体整数别名都受影响。保持原先独立统计语义时按下表迁移。若变量还用于发布数据，应重新核对读写双方的同步协议。顺序变化的性能影响需要在目标平台测量。

| 0.18.1 的整数调用 | 0.19 保持原顺序的写法 |
| --- | --- |
| `x.fetch_inc()` | `x.relaxed().fetch_inc()` |
| `x.fetch_dec()` | `x.relaxed().fetch_dec()` |
| `x.fetch_add(delta)` | `x.relaxed().fetch_add(delta)` |
| `x.fetch_sub(delta)` | `x.relaxed().fetch_sub(delta)` |

其余接口按以下规则迁移。

| 旧接口 | 0.19 处理 |
| --- | --- |
| 具体标量类型、静态 `AtomicU64::new(v)` | 具体名称改为别名，静态构造改用 `AtomicU64::const_new(v)`。运行期仍可调用 `new`。移除为别名和对应泛型类型重复编写的 trait 实现 |
| 标量 `inner()` | 无通用替代；目标支持时整数/bool 用 `as_std_atomic()`，float 用 `as_std_bits()` 访问位存储。128 位无 std 访问器；portable fallback 可能使用锁。确需后端专属 API 时直接持有后端 |
| `AtomicRef::fork()` | 用 `AtomicRef::new(current.load())` 创建独立容器。需要共享同一容器时使用 `Arc::clone` |
| 旧 guard 的 Arc 借用和提取 | 使用 `guard.as_arc()`、`guard.into_arc()`，直接解引用现在得到 T |
| `try_update(f) -> Option<T>` | `try_fetch_update(f)`，确实可丢弃失败值才加 `.ok()` |
| `try_update_and_get(f) -> Option<T>` | 同名改 Result，拒绝保留输入 |
| `compare_set`、`compare_set_weak` | 当前名称仍保留，返回 `Result<(), actual>`；需要旧值时改用 `compare_exchange*` |
| `compare_and_exchange`、`compare_and_exchange_weak` | 名称仍保留：强方法返回裸观察值，弱方法返回 `Result<T,T>`；`compare_exchange` 系列均显式返回 `Result<T,T>` |
| `fetch_*_with_ordering` | 用支持该操作的 `rmw(order).fetch_*`；不是所有方法都有有序变体 |
| bool 的 `set_if_false` 等 | 强 CAS 显式给出源态和目标态 |
| 整数 `fetch_mul/div` | `fetch_update(|x| x.wrapping_mul(k))` 等，除零行为单独确认 |
| 浮点 `fetch_mul/div` | `fetch_update(|x| x * k)` 或对应除法 |
| `fetch_accumulate(v, f)`、`accumulate_and_get` | `fetch_update(|x| f(x, v))` 或 `update_and_get` |
| 计数器 `get()`、`try_*` | `load()`、Result，成功仍取新值 |
| `ArcAtomic*` | 用 `Arc::new(...)`、`Arc::clone`，已持有 Arc 时直接传递 |
| 引用 `inner()`、公开后端 guard | 删除前者，后者换为 SnapshotGuard。需要完整后端接口时直接持有 ArcSwap |
| 测试辅助导出 | 移入库内，外部仅依赖公共行为 |

**迁移时优先审查能编译但语义不同的代码。** std 的 `fetch_update` 接受可拒绝回调，目标为 `try_fetch_update`。旧值与新值类型相同，换错方向不会被类型系统发现。不要对失败值重新 load，不要把原 SeqCst 调用静默改成默认值。共享容器 clone 与复制快照必须分别检查。

## 12. 发布验收计划

以下是实施阶段的验收条件，本设计稿未执行验证。

| 层次 | 必须给出的证据 |
| --- | --- |
| API 可用性 | 在 Rust 1.100.1 上验证所有可用标量别名的 const 构造、作为 `&Atomic<T>` 参数传递及视图类型一致性。检查密封约束、方法重叠、目标限定的 std 出口和 `must_use`。用 compile_fail 示例覆盖 `x.relaxed().load()`、非法计数操作 |
| 单线程模型 | 用纯函数对照每个操作的返回值与最终状态。穷举 8 位边界，覆盖宽整数极值、负增量、零增量、上下限相等和非法区间 |
| 竞争与重试 | 注入失败 CAS、虚假失败、候选等值、回调拒绝和 panic。验证丢弃中间 R、返回成功候选、拒绝保留观察值 |
| 并发模型 | 小状态穷举两个线程争用最后一个计数名额、唯一归零转换、并发分配不重号、Release 发布与 Acquire 观察。记录模型范围，不把模型结果外推到未建模后端 |
| 有界批量更新 | 检查达到上下限、越界、算术溢出、零增量、并发冲突、拒绝无写入和标量旧值与计数器新值的差异 |
| 浮点和快照 | 正负零、NaN payload、无穷与舍入。相等内容不同身份、重新发布同一 Arc、长读者、旧对象析构、guard 转 Arc 保持身份、发布可见性、检查后竞争替换、独立容器与共享容器的区别 |
| 平台和文档 | 统一使用 Rust 1.100.1 验收整个 workspace，覆盖 32/64 位代表目标，128 位原生和回退路径。逐个编译正式 API 示例，记录未覆盖的平台 |
| 成本 | 相同顺序、算术、返回值和错误路径下对照直接后端。分别报告无竞争、竞争、拒绝比例、线程数、吞吐、尾延迟和分配。检查常量视图的生成代码及二进制体积 |
| 跨 crate 调用 | 用独立调用方分别开启和关闭 LTO，检查默认方法、`relaxed()`、`seq_cst()` 和运行期 `rmw(order)` 的汇编与体积，覆盖单指令加减和 `try_update_with` 重试路径。依据结果决定内联和分派策略 |
| 默认顺序迁移 | 同一平台、工具链和负载下，对照 0.18.x 默认整数加减、0.19 显式 Relaxed 和 0.19 默认 AcqRel。分别报告相同顺序下的封装成本与改变顺序的成本 |

性能比较必须控制语义。不能拿 Relaxed 环绕自增与 AcqRel 检查式 CAS 的差距衡量封装开销。对默认转发路径，验收重点是没有额外分配、额外原子读写或不必要的运行期分派。对高层路径，验收重点是与等价手写实现相符，且调用者无需重写并发协议。

## 13. 实施顺序

1. 在全部可用标量类型上验证静态构造与泛型容器互通，固定别名、密封能力约束、结果形状和顺序视图。
2. 复用后端实现标量更新，补齐检查式、饱和式和有界操作，再让计数器复用无符号批量更新。
3. 完成引用快照和身份 CAS 契约，迁移库内示例、文档、Loom 与基准。同步公布四个整数方法的默认内存序变更。
4. 按第 12 节核对发布证据。下游迁移独立安排，发布不依赖下游仓库。
