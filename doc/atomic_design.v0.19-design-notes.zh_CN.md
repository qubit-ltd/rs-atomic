> **历史设计记录：** 本文记录 0.19 API 的设计决策。当前 API 行为和迁移说明请参阅[中文使用手册](user_guide.zh_CN.md)。

> 本设计说明记录 0.19 API 的决策。当前用法请参阅[中文使用手册](user_guide.zh_CN.md)。0.19 中文设计文档继续作为历史决策记录保留。

# Qubit Atomic 设计说明

本文记录 `qubit-atomic` 的设计决策，不作为 API 参考。具体方法列表、示例和签名以
rustdoc 与 `README.zh_CN.md` 为准；本文只保留语义边界和设计理由。
下方关于 `arc-swap` 内存序的后端细节记录的是编写本文时检查的 1.9.3 版本，属于历史
实现背景，不是当前公共保证。API 契约是引用同步委托给后端默认策略。

## 目标

`qubit-atomic` 是 Rust 原子类型之上的易用封装：

- 为常见场景隐藏显式内存序；
- 提供接近 JDK atomic 的高层操作；
- 通过有序视图和目标限定的标准访问器保留高级出口；
- 让返回值语义清晰、稳定、可预测；
- 当值表示并发状态而不是纯指标时，避免静默 wrap。

本 crate 优先保持公共 API 紧凑，不追求为每个方法提供所有 ordering 变体。需要完全
需要指定顺序时，可对支持的操作使用 `rmw(order)`。本文记录的通用 `inner()` 出口已从当前 API 移除；std 访问器受目标和类型限制。

## 公共类型模型

公共 API 分为四层：

| 类型 | 目的 |
| --- | --- |
| `Atomic<T>` | 支持的基础值类型的泛型入口。 |
| `atomic::primitive::*` | 具体名称是类型别名，提供 `const_new` 用于静态初始化。 |
| `AtomicRef<T>` | 原子替换 `Arc<T>`，并支持指针身份 CAS。 |
| `AtomicCount` / `AtomicSignedCount` | 用于状态计数和差值的 checked counter。 |
| `ArcAtomic*` | 对应 atomic container 的共享所有权封装。 |

基础值默认使用 `Atomic<T>`。`atomic::primitive` 下的具体名称是类型别名，静态初始化使用
`const_new`，同时避免根 API 过宽。

## 返回值语义

命名遵循一组固定规则：

| 模式 | 含义 |
| --- | --- |
| `fetch_*` | 返回成功操作前观察到的旧值。 |
| `*_and_get` | 返回成功提交后的新值。 |
| `try_update` / `try_update_and_get` | 用户回调拒绝当前值时返回 `None`。 |
| checked counter 的 `try_*` 方法 | `None` 表示整次调用未提交写入（越界 panic 也同样未提交）；拒绝轮跳过 CAS，但此前的轮次可能已执行失败 CAS。 |
| `compare_set*` | 返回 `Result<(), actual>`，显式表达成功失败。 |
| `compare_exchange` | 强 CAS 返回 `Result<旧值, actual>`。 |
| `compare_and_exchange` | 保留强 CAS 裸观察值的便捷形状。 |
| `compare_and_exchange_weak` | 返回 `Result<旧值, actual>`，显式表达 weak CAS 可能虚假失败。 |

weak CAS 允许虚假失败。因此 `compare_and_exchange_weak` 不应返回裸值：返回值等于
`current` 并不能证明写入成功。`Result` 形状既保留观察值，又让成功和失败无歧义。

函数式更新闭包使用 `FnMut`。CAS loop 在竞争下可能多次调用闭包，调用方不能依赖回调
只执行一次。累积闭包类型为 `FnMut(T, T) -> T`，必须返回待写入的候选值。返回原值仍会
尝试 CAS 写入这个相同值。若 checked 算术溢出时需要返回 `None` 并跳过写入，请使用
`try_update` 或 `try_update_and_get`。

## 内存序策略

默认内存序策略保持简单：

| 操作类别 | 默认内存序 | 理由 |
| --- | --- | --- |
| 基础值 `Atomic<T>` `load` | `Acquire` | 当 load 观察到 release sequence 时，让后续操作看到该 release 之前发布的数据；这不保证读到全局最新值。 |
| 基础值 `Atomic<T>` `store` | `Release` | 向 acquire 读取方发布之前的写入。 |
| 基础值 `Atomic<T>` `swap` 与 CAS | 成功 `AcqRel`，失败 `Acquire` | 标准读-改-写同步语义。 |
| 整数 `fetch_add/sub/inc/dec` | `Relaxed` | 常用于纯指标和计数。 |
| 整数有序 helper | 调用方指定 | 计数值同时作为同步信号时使用。 |
| CAS-loop 算术和更新 | 成功 `AcqRel`，失败 `Acquire` | 在重试循环中保留同步语义。 |
| 位运算和 max/min | `AcqRel` | 常用于标志、阈值或共享状态。 |
| `AtomicCount` / `AtomicSignedCount` 检查式更新 | 初始观察和失败 CAS 为 `Acquire`；成功 CAS 为 `AcqRel` | 计数是并发状态信号；拒绝轮跳过 CAS，此前的轮次可能已执行失败 CAS。 |

本表描述基础值 atomic 与 checked counter。`AtomicRef<T>` 的同步由 `arc-swap`
默认策略提供，可能使用更强的内存序。编写本文时检查的 `arc-swap 1.9.3` 文档说明，默认策略下
每个可并发调用的操作至少包含一个 `SeqCst` 原子读-改-写操作
（[带版本的上游文档](https://docs.rs/arc-swap/1.9.3/arc_swap/docs/index.html)）。
这是特定版本的实现信息，不保证未来版本使用精确相同的指令。引用操作返回一致的快照，
但不保证是全局最新值。

这是易用性默认值，不表示所有工作负载都必须使用这些内存序。性能敏感场景可以使用有序
整数有序 helper。通用 `inner()` 已从当前 API 移除。

## 整数语义

基础整数操作遵循 Rust atomic integer 行为：

- `fetch_add`、`fetch_sub`、`fetch_inc`、`fetch_dec` 和 `fetch_mul` 在整数类型边界环绕；
- `fetch_div` 使用 wrapping division，因此有符号 `MIN / -1` 会环绕为 `MIN`；整数
  除以零仍会 panic。整数累积方法采用调用方闭包选择的算术；
- 累积闭包可以自行选择 checked、saturating 或 wrapping 算术，封装不会强制用户代码
  使用 checked 行为。累积闭包必须返回待写入的候选值；返回旧值仍会写入相同值。若
  checked 算术溢出时要返回 `None` 并跳过写入，请使用 `try_update` 或 `try_update_and_get`。

需要拒绝边界越界时使用 `AtomicCount` 或 `AtomicSignedCount`。`AtomicCount` 在
`usize::MAX` 拒绝递增；观察到的计数为零时拒绝递减，且仅当 `delta` 大于观察到的计数时
拒绝减法，因此零减零成功。`AtomicSignedCount` 在高于
`isize::MAX` 或低于 `isize::MIN` 时拒绝更新。检查式算术会在当前候选对应的 CAS 前拒绝，因此该轮跳过 CAS。例如，`try_sub(2)` 直接观察到 1 时会拒绝，且该轮不执行 CAS。同一次调用此前也可能已执行失败的 CAS 并刷新观察值：它先观察到 2，另一调用将计数改为 1 后首次 CAS 失败，下一轮再观察到 1 并拒绝下溢。返回 `None` 或因越界 panic 表示本次调用未提交写入；其他线程仍可并发写入。用户闭包返回 `None` 是另一种拒绝路径，不代表 checked counter 的边界检查行为。

## 浮点语义

浮点 atomic 使用整数 atomic 存储原始 bit：

- `Atomic<f32>` 将 `f32::to_bits()` 存入 `AtomicU32`；
- `Atomic<f64>` 将 `f64::to_bits()` 存入 `AtomicU64`；
- CAS 比较原始 bit pattern，而不是 `PartialEq`。

因此 `0.0` 与 `-0.0` 不会 CAS 匹配，NaN payload 也必须完全一致。需要显式成功标志时，
使用 `compare_set` 或 `compare_set_weak`。

浮点算术通过 CAS loop 实现。它提供便利性，但不替代高竞争场景下的数值稳定累加方案。

## 性能与可移植性边界

性能主张应保持窄范围。基础类型 wrapper 使用 `#[repr(transparent)]`，简单 inline 转发
方法旨在优化为对应的后端操作。CAS-loop 算术、checked counter 更新与引用操作仍然保留
其固有的重试、引用计数、回收或分配成本。

源码因后端无条件编译而要求 8、16、32、64 位整数原子及指针宽度原子；这些能力需按目标
平台确认。`i128` 和 `u128` 使用 `portable-atomic`，缺少原生 128 位指令时 fallback
可能使用锁。调用方不能从 crate API 推导出跨平台的 lock-free 保证。

基准应使用 Criterion，把代表性的 wrapper 操作与语义等价的 `std` 或 `arc-swap` 基线
比较。测量结果只对具体目标与工作负载构成证据，不是可移植的零开销保证。

## 引用语义

`AtomicRef<T>` 基于 `arc_swap::ArcSwap<T>`，存储 `Arc<T>`。CAS 比较的是指针身份，
不是 `T: Eq` 的值相等，也不检查版本或历史。例如，存储引用从 A 变为 B、再重新安装同一个
`Arc` A 后，使用旧 A 快照的 CAS 仍可能成功。保留 A 会避免其分配被复用，但无法检测中间
更新，也不比较内部可变数据。若必须检测中间状态变化，应为每个状态版本分配新快照，或
单独设计单调递增的版本协议。这里只说明语义边界，不表示下游代码已发生误用。
它只暴露强指针 CAS。weak 别名在 `arc_swap` 后端上没有独立语义，反而会让调用方以为
这里存在 weak CAS 的重试规则。

`AtomicRef<T>` 刻意不实现 `Clone`。显式的 `fork()` 方法会创建一个新的 atomic
container，并用 `ArcSwap::load_full()` 按后端默认策略取得的快照初始化；这不等同于指定
单次 Acquire load。两个容器最初共享同一个 `T`，但后续原子操作彼此独立。与并发写入竞争时，
`fork()` 可能观察到较旧的值，不保证
获得全局最新值。多个所有者需要共享同一 atomic container 时，应使用
`ArcAtomicRef<T>` 或 `Arc<AtomicRef<T>>`。

`load_guard()` 适合短生命周期读取，可在 fast path 避免克隆 `Arc`。需要可移动、可保存
的 `Arc<T>` 时使用 `load()`。

## API 扩展原则

只有满足以下条件之一时才新增公共方法：

- 澄清重要返回值语义；
- 防止常见误用；
- 与 crate 中已有操作族保持一致；
- 暴露现有方法无法正确表达的必要能力。

不要因为可以实现就增加 `add_fetch`、`update_fetch` 这类别名。返回新值的操作优先使用
`*_and_get`，因为它可读，并且与 JDK 风格一致。

## 文档分工

文档分工如下：

- rustdoc：权威 API 签名和可运行示例；
- README：用户视角概览和常见工作流；
- 本设计说明：长期设计理由和语义边界。

避免在这里重复完整 API 表。如果一次代码变更需要大规模修改本文，说明本文又写得过细。

## 测试策略

测试应覆盖：

- 各操作族的返回值语义；
- checked 与 wrapping 行为差异；
- 浮点 CAS 的 raw-bit 行为；
- 引用 CAS 的指针身份行为；
- CAS loop 下回调可能重试的行为；
- 通过后端适配器在 Loom 下检查生产环境的 checked-counter CAS 核心；
- 与语义等价直接后端进行 Criterion 对照；
- rustdoc 不覆盖的 Markdown Rust 示例。

Markdown 示例测试应从 README 抽取 Rust code fence，生成临时 crate，并通过本地 path
dependency 编译当前 crate。这样可以防止文档漂移，而不把设计文档变成另一个 API 真相源。

`build.rs` 使用 Markdown 围栏提取器生成 `OUT_DIR` 中的内容，`src/lib.rs` 将其包含在
根库 doctest 中。围栏标签和 Rustdoc `ignore` 属性均已启用。顶层缩进及边界夹具用于保护
围栏识别行为。

README 中独立标记为 `ignore` 或 `compile_fail` 的 Rust 代码块会从生成的 doctest 中排除。其他保留的 Rustdoc 属性会通过生成的围栏传递给 Rustdoc。手写在源码 Rustdoc 中的 `compile_fail` 示例仍由 Rustdoc 验证。
