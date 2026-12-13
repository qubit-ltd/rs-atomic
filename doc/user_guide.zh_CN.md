# Qubit Atomic 使用手册

本手册面向使用 `qubit-atomic` 0.19 协调 Rust 进程内共享状态的开发者。我们沿用一个服务场景：多个工作线程批量领取编号，随后通过标志协调一次性操作，并发布可替换的配置快照。先完成下面的编号分配，再按需阅读后续专题。项目概览见[中文 README](../README.zh_CN.md)，完整签名见[API 文档](https://docs.rs/qubit-atomic)。

## 一次领取完整编号段

服务从 `next = 1` 开始。每个工作线程申请三个编号，`5` 是不包含在可分配范围内的上界。成功调用返回操作前观察到的值；更新要么整体成功，要么完全不写入：

```rust
use qubit_atomic::Atomic;

fn main() {
    let next = Atomic::new(1_u64);
    assert_eq!(next.relaxed().try_fetch_add_up_to(3, 5), Ok(1));
    assert_eq!(next.relaxed().try_fetch_add_up_to(2, 5), Err(4));
    assert_eq!(next.load_relaxed(), 4);
}
```

第一个工作线程领取 `[1, 4)`。下一个批次的结束位置是 `6`，超过不包含在范围内的上界 `5`，因此返回 `Err(4)`，计数器仍为 `4`，没有部分发号。服务可以缩小批量后重试，也可以返回耗尽错误。这个例子只演示进程内内存协调，不是持久化编号服务。若要保证重启后唯一，应用必须持久化分配状态；多个进程共同分配时，应由共享数据库或专门服务协调。

## 把业务拒绝交给应用处理

有时应用需要在提交前拒绝请求，例如批量大小为零。可以在 `try_update_with` 回调中完成校验和溢出检查。发生竞争时回调可能重跑，所以不要在里面执行外部副作用。成功返回的区间对应真正提交的新值；失败则原子值保持不变：

```rust
use qubit_atomic::Atomic;
use std::ops::Range;

fn allocate(next: &Atomic<u64>, n: u64, limit: u64) -> Result<Range<u64>, &'static str> {
    next.relaxed().try_update_with(|start| {
        if n == 0 { return Err("empty batch"); }
        let end = start.checked_add(n).filter(|&v| v <= limit).ok_or("exhausted")?;
        Ok((end, start..end))
    })
}

fn main() {
    let next = Atomic::new(1_u64);
    assert_eq!(allocate(&next, 3, 5), Ok(1..4));
    assert_eq!(allocate(&next, 2, 5), Err("exhausted"));
    assert_eq!(allocate(&next, 0, 5), Err("empty batch"));
    assert_eq!(next.load_relaxed(), 4);
}
```

函数返回后，服务再决定是否记录日志、写数据库或重试。不要在闭包中发送消息、写数据库或累加另一个指标：比较交换失败后，闭包可能再次执行。也不要再 load 一次来拼出结果；成功尝试返回的区间就是已提交的结果。

## 选择合适的状态类型

基础值和算术使用 `Atomic<T>`。它的 `fetch_*` 返回操作前观察到的值；以 `_and_get` 结尾的方法返回成功提交的新值。`relaxed()` 和 `seq_cst()` 视图为该视图上的读改写操作选择内存序。普通 `load`、`store` 分别采用文档规定的 Acquire 和 Release 默认值。

如果计数表示状态，溢出或下溢就不该环绕，选 `AtomicCount` 或 `AtomicSignedCount`。它们成功时返回更新后的计数，try 方法则在越界时报告错误且不改变值。普通检查式操作会在溢出或下溢时 panic；若析构期间 panic 会中断清理或造成二次 panic，就不要在 `Drop` 中调用这类方法。

静态初始化使用 `atomic::primitive` 下的具体类型及其 `const_new`，例如 `AtomicU64::const_new`；运行期通常使用泛型构造函数 `Atomic<T>::new`。标准库访问器同时受类型和编译目标约束：支持时，`as_std_atomic()` 暴露匹配的标准整数或 bool 原子；浮点类型的 `as_std_bits()` 暴露底层整数位存储，不是标准浮点原子。128 位类型使用 `portable-atomic`，没有对应的 std 原子访问器；任意宽度在目标缺少原生指令时，portable fallback 可能使用锁。

## 分配、计数与算术策略

整数 `fetch_add`、`fetch_sub`、`fetch_inc`、`fetch_dec` 遵循 Rust 原子整数的环绕行为。若指标允许模数回绕，这种语义很合适；有限编号空间则不适用。`try_fetch_add` 和 `try_fetch_sub` 会在算术溢出时拒绝；无符号 `try_fetch_add_up_to`、`try_fetch_sub_down_to` 还会检查候选值的阈值。候选值恰好等于阈值时算成功。`fetch_*` 返回旧值而不是新计数；业务需要提交后的值时应选 `*_and_get`。

例如，`assert_eq!(AtomicCount::new(6).try_add_up_to(0, 5), Err(6))` 会拒绝，因为未变化的候选值仍超过边界；`assert_eq!(AtomicCount::new(6).try_add_up_to(0, 6), Ok(6))` 会接受，而且仍执行读改写操作。相比之下，`try_add_up_to(4, 10)` 返回 `Ok(10)`。边界包含端点，零值不能递减。应用应处理拒绝分支，不要重新读取并猜测期间是否有其他线程改变过状态。完整方法列表及有符号/无符号边界见 API 文档。

## 用布尔标志选出一个工作线程

[布尔标志示例](../examples/boolean_flag.rs)通过 `Arc` 共享 `Atomic<bool>`，让每个工作线程尝试把状态从 `false` 强比较交换为 `true`。只有一个线程能赢得这次状态迁移，示例也会断言胜者恰好一个。抢到执行权并不代表任务已经完成。如果进程可能在领取之后、完成之前退出，单个布尔值无法恢复任务；应分别表示领取和完成状态，或使用持久化任务队列。

有序布尔位运算可用通用更新回调表达：

```rust
use qubit_atomic::atomic::RmwOrder;
use qubit_atomic::Atomic;

let flag = Atomic::new(true);
let mask = false;
let old = flag.rmw(RmwOrder::AcqRel).fetch_update(|old| old & mask);
assert!(old);
assert!(!flag.load());
```

此方法返回旧值。`RmwOrder` 选择读改写顺序；比较交换失败并重试时闭包可能再次运行，因此不要在闭包中执行外部副作用。

只读 load 和写入 store 默认分别采用 Acquire 与 Release。RMW 视图可在支持的顺序对中选择 Relaxed、Acquire、Release、AcqRel 或 SeqCst；比较交换失败时实际执行读取，因此失败顺序不能是 Release 或 AcqRel。SeqCst 为 SeqCst 操作建立统一全序，但不能在缺少正确同步关系时让普通非原子访问自动安全。应依据协议选择足够的内存序，不要机械削弱已有顺序。

## 条件满足时才更新

`compare_exchange` 返回 `Result<observed, actual>`：`Ok` 表示写入成功并携带被替换的值；`Err` 携带阻止本次更新的实际值。`compare_set` 则返回 `Result<(), actual>`；强便捷方法 `compare_and_exchange` 直接返回观察值。弱 `compare_exchange_weak`、`compare_set_weak` 和 `compare_and_exchange_weak` 都返回 `Result`，因为 weak CAS 可能虚假失败；即使实际值看起来等于 expected，也必须检查结果。

`fetch_update` 会不断尝试，直到候选值提交，并返回被替换的观察值；`update_and_get` 返回提交的新值。两者的闭包都是 `FnMut`，竞争时可能执行多次。`try_fetch_update` 和 `try_update_and_get` 的闭包用 `Some(candidate)` 尝试提交候选值，用 `None` 拒绝；拒绝时公共方法返回 `Err(observed_value)`。`try_update_with` 可返回业务错误且保持状态不变。外部副作用放在成功返回之后。需要随结果返回的数据应从成功闭包带出，不要再 load 一次。

以前的 `fetch_*_with_ordering` 现在通过 `rmw(order).fetch_*` 使用。应依据协议选择顺序，并确保失败顺序适用于 load。迁移时不能把显式 SeqCst 悄悄改成默认方法。

## 发布配置快照

[引用示例](../examples/reference.rs)让 `AtomicRef<T>` 保存不可变配置。guard 可解引用为观察到的值，并在短期读取期间保持该快照存活。用 `guard.as_arc()` 借用其中的 `Arc`，用 `guard.into_arc()` 取出 `Arc`；需要拥有快照时也可直接 `load()`。guard 不宜长期持有，否则旧快照会继续存活并延迟回收。

`AtomicRef` 的 `compare_exchange` 比较 `Arc` 分配身份，不比较 `T` 的值。若当前发布的是另一块分配，即使字段相同，旧 expected 也会失败。如果中间换过状态后又重新装回同一个 `Arc`，指针身份无法识别这段 ABA 历史；需要追踪历史时，为每个版本创建新分配，或另设单调版本号。用 `AtomicRef::new(current.load())` 可根据当前快照创建独立容器，之后的替换互不影响。需要共享同一容器时，在 `AtomicRef` 外使用 `Arc::clone`。

`AtomicRef` 使用 `arc-swap` 管理受保护读取与回收，其默认策略可能比基础原子默认内存序更强。不要宣称引用操作在所有平台上有固定指令成本。`SnapshotGuard` 适合短期受保护读取；快照需要逃逸到其他作用域时，应明确取得 `Arc` 所有权。

## 特殊值与目标平台

`Atomic<f32>` 和 `Atomic<f64>` 的 CAS 按原始位比较：`0.0` 与 `-0.0` 不相同，NaN 的 payload 也必须一致。浮点运算可能得到无穷、NaN，或因舍入而保持原值。若业务要求结果有限，应使用条件更新；返回的新浮点数是实际提交的候选位模式，不是再次计算所得。

`i128` 和 `u128` 使用 `portable-atomic`。目标平台决定原生原子支持和 fallback；缺少合适指令时 fallback 可能使用锁。固定宽度整数的宽度不变，`isize` 与 `usize` 则随目标指针宽度变化。浮点类型以及没有对应标准类型的目标组合没有匹配的 `std` 原子访问器。依赖访问器前先核对目标 API，也不要推断所有平台都无锁。

## 从 0.18.x 迁移

搜索标量构造、算术、bool helper、CAS/更新和后端访问器。0.19 中整数 `fetch_inc`、`fetch_dec`、`fetch_add`、`fetch_sub` 名称不变，但默认内存序已加强为 AcqRel。独立指标若明确需要 Relaxed，应逐处改为 `.relaxed().fetch_*`；保留显式顺序时使用 `rmw(order)`。同时检查泛型 `Atomic<T>` 和 `atomic::primitive` 别名：整数专属检查式、有界、位运算、min/max 及有序方法属于具体特化；数值 `fetch_add/sub` 是共享泛型方法。如果值参与发布过程，重新检查同步设计。

| 0.18 接口或假设 | 0.19 迁移方式 |
| --- | --- |
| 具体标量类型；静态 `AtomicU64::new(v)` | 具体类型现在是别名；const 场景用 `AtomicU64::const_new(v)`。运行期仍可用 `new`。删除别名和泛型包装的重复 trait 实现。 |
| 标量 `inner()` | 没有通用替代：仅在目标支持时用 `as_std_atomic()` 访问对应 std 整数/bool 原子，或用 `as_std_bits()` 访问浮点位存储。128 位使用 `portable-atomic`；fallback 可能使用锁。确需后端专属操作时直接持有后端。 |
| `AtomicRef::fork()` | 独立容器使用 `AtomicRef::new(current.load())`；要共享容器则对容器调用 `Arc::clone`。 |
| 旧 guard 的 Arc 借用或提取方法 | 改用 `guard.as_arc()`、`guard.into_arc()`；现在直接解引用得到 `T`。 |
| `try_update(f) -> Option<T>` | 改用 `try_fetch_update(f)`；只有确实要丢弃拒绝值时才加 `.ok()`。 |
| `try_update_and_get(f) -> Option<T>` | 方法名保留；拒绝结果改为 `Result` 并保留被拒绝的输入。 |
| `compare_set`、`compare_set_weak` | 原名称仍保留并返回 `Result<(), actual>`；需要被替换的旧值时使用 `compare_exchange` 系列。 |
| `compare_and_exchange`、`compare_and_exchange_weak` | 两个名称仍保留：强方法返回裸观察值，弱方法返回 `Result<old, actual>`。`compare_exchange` 系列两者均返回 `Result<old, actual>`；迁移时保留所需形状。 |
| `fetch_*_with_ordering` | 改为 `rmw(order).fetch_*`，保留原本想要的顺序对。 |
| 布尔 `set_if_false` 等 | 用强比较交换明确表达源状态和目标状态。 |
| 整数 `fetch_mul/div` | 用 `fetch_update(|x| x.wrapping_mul(k))` 或相应除法；另行确认除零行为。 |
| 浮点 `fetch_mul/div` | 用 `fetch_update(|x| x * k)` 或相应除法。 |
| `fetch_accumulate(v, f)`、`accumulate_and_get` | 用 `fetch_update(|x| f(x, v))` 或 `update_and_get`。 |
| 计数器 `get()` 和 try 方法 | 改用 `load()` 和 `Result`；计数器成功操作仍返回新值。 |
| `ArcAtomic*` | 使用 `Arc::new(...)`、`Arc::clone`；已有 `Arc` 时直接传递。 |
| 引用 `inner()` 和公开后端 guard | 删除 `inner()`；改用 `SnapshotGuard`。确实需要完整后端接口时直接持有 `ArcSwap`。 |
| 导出的测试辅助 API | 将测试移到 crate 内部；外部使用者只依赖公共行为。 |

新旧值的 Rust 类型相同，编译器无法发现把返回方向理解反了。失败后不要重新 load 来重建观察值；保留显式 SeqCst 选择；区分共享原子容器的 clone 与复制出的快照。

## 按现象排查

- **整数字面量或 `Atomic::new(0)` 无法推断类型：** 给变量加类型，或写成 `Atomic::<u64>::new(0)`。
- **静态初始化无法编译：** 使用 `atomic::primitive` 对应的具体类型及其 `const_new`。
- **有序视图没有某个方法：** 核对该方法是否属于视图支持的操作集合；视图有意比完整类型 API 更窄。
- **检查式计数器 panic：** 确认是普通操作溢出还是下溢；输入决定边界时改用 try 方法并处理 `Err`。避免在 `Drop` 中触发潜在 panic。
- **引用 compare-exchange 失败：** 检查分配身份及返回的实际 `Arc`；字段值相同不代表指针身份相同。
- **批量更新被拒绝：** 状态未改变。根据错误重新计算批量或报告耗尽，不要以为已经分配一部分。
- **闭包副作用发生多次：** 闭包位于可重试 CAS loop 中。把副作用移到成功返回之后，并使用返回的提交结果。

## 延伸阅读

- [中文 README](../README.zh_CN.md) · [English user guide](user_guide.md)
- [API 文档](https://docs.rs/qubit-atomic)
- 可运行示例：[`counter.rs`](../examples/counter.rs)、[`boolean_flag.rs`](../examples/boolean_flag.rs)、[`reference.rs`](../examples/reference.rs)
