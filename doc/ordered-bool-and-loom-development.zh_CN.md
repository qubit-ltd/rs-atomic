# 有序布尔操作与 Loom 支持开发方案

## 交付范围

为 `Rmw<'_, bool>` 补齐 `Atomic<bool>` 现有的八个布尔专用方法。将现有的 `loom/` 工作区成员 `qubit-atomic-loom` 扩展为独立库包，封装 Loom 0.7.3 的全部公开原子类型和操作。下游在自己的 `loom::model` 中直接使用 `qubit_atomic_loom`，可以按构建配置选择生产原子或模型原子。

所有 Loom 后端、模型接口以及本仓库的 Loom 模型测试均放在 `loom/`。该包依赖 `loom` 和 `qubit-atomic`，生产包的依赖图中没有 Loom，也无需提供 Loom feature。保留生产原子的布局、静态构造、标准库访问器及默认内存序。模型原子在活动的模型内运行期构造。

## 有序布尔操作

在 `Rmw<'_, bool>` 上增加以下方法。方法按现有有序视图惯例接收 `self`。六个 `fetch_*` 方法返回此次操作前的值。

| 方法 | 底层操作 | 传递的顺序 |
| --- | --- | --- |
| `fetch_and(value: bool) -> bool` | `fetch_and(value)` | RMW 成功序 |
| `fetch_or(value: bool) -> bool` | `fetch_or(value)` | RMW 成功序 |
| `fetch_xor(value: bool) -> bool` | `fetch_xor(value)` | RMW 成功序 |
| `fetch_not() -> bool` | `fetch_xor(true)` | RMW 成功序 |
| `fetch_set() -> bool` | `swap(true)` | RMW 成功序 |
| `fetch_clear() -> bool` | `swap(false)` | RMW 成功序 |
| `set_if_false(new: bool) -> Result<(), bool>` | 强 CAS，预期值为 `false` | CAS 成功序和失败序 |
| `set_if_true(new: bool) -> Result<(), bool>` | 强 CAS，预期值为 `true` | CAS 成功序和失败序 |

从现有 `RmwOrder::pair()` 取顺序。五种成功序与失败序分别为 Relaxed/Relaxed、Acquire/Acquire、Release/Relaxed、AcqRel/Acquire、SeqCst/SeqCst。单次无失败的 RMW 只取成功序。条件方法将 CAS 的成功值映射为 `Ok(())`，失败保留 `Err(observed)`。候选值与旧值相同时仍执行原子操作，例如 `flag.rmw(RmwOrder::Release).fetch_or(false)` 仍是 Release RMW，`set_if_true(true)` 成功时仍执行 CAS。布尔组实现直接转发一次底层操作，避免用 load/store 组合或 CAS 重试模拟原生逻辑操作。

现有 `Atomic<bool>` 的八个同名方法统一调用默认 AcqRel 视图。读写仍调用容器上的 `load*()` 和 `store*()`。例如，初始值为 `false` 时，Release `fetch_or(true)` 返回 `false` 并发布置位，后续 AcqRel `fetch_clear()` 读到该次置位时返回 `true` 并清除标志。

## Loom 公共接口

将 `loom = "^0.7"` 声明为 `qubit-atomic-loom` 的普通依赖。模型包从根入口导出容器和有序视图，并重新导出生产包的 `RmwOrder` 以及 Loom 的 `Ordering`、`fence` 和 `spin_loop_hint`。在生产包公开现有的 `RmwOrder::pair()`，让两个包共用一个顺序映射。

| 公开容器 | 对应 Loom 原子 | 专用操作 |
| --- | --- | --- |
| `LoomAtomicBool` | `AtomicBool` | 上述八个布尔方法及 `fetch_nand`。 |
| `LoomAtomicU8/U16/U32/U64/Usize` | 对应无符号整数原子 | `fetch_add`、`fetch_sub`、`fetch_and`、`fetch_nand`、`fetch_or`、`fetch_xor`、`fetch_not`、`fetch_min`、`fetch_max`，以及生产标量对应的自增减、检查式、饱和式和限值更新。 |
| `LoomAtomicI8/I16/I32/I64/Isize` | 对应有符号整数原子 | 同样提供底层整数 RMW 和生产有符号标量对应的算术方法。 |
| `LoomAtomicPtr<T>` | `AtomicPtr<T>` | 使用下文的通用操作。指针按 Loom 原样传递，封装不解引用指针，也不接管其指向对象的所有权。 |

`LoomAtomicU64` 和 `LoomAtomicI64` 遵循 Loom 的 `cfg(target_has_atomic = "64")`。各容器提供以下接口。

- `new`、`into_inner`、`load`、`load_relaxed`、`load_seq_cst`、`store`、`store_relaxed`、`store_seq_cst`。整数和指针转发 Loom 提供的 `with_mut`，所有类型转发 `unsafe unsync_load` 并沿用上游安全前提。
- 在容器及其有序视图上提供 `swap`、强弱 `compare_exchange`、表中的各类型 RMW 方法，以及 `fetch_update`、`update_and_get`、`try_fetch_update`、`try_update_and_get`、`try_update_with`。闭包更新沿用 rs-atomic 的命名和返回契约。例如 `try_fetch_update` 在提交时返回 `Ok(old)`，在闭包拒绝时返回 `Err(observed)`。竞争时闭包可能重试，返回新值的方法取最终提交的候选值。无条件整数加减按位宽环绕。
- `rmw(RmwOrder)`、`relaxed()` 和 `seq_cst()` 返回标记 `#[must_use]` 的借用视图。容器的默认读为 Acquire，默认写为 Release，默认 RMW 为 AcqRel，默认 CAS 失败为 Acquire。有序视图按上文的五组顺序派发。
- `as_loom_atomic()` 返回同一个底层 Loom 原子的借用。通过它可直接调用所有原生接口，包括显式传入独立成功序和失败序、旧式 `compare_and_swap` 及 Loom 原签名的 `fetch_update`。rs-atomic 风格的方法因此可以保有自身的签名，调用者仍可获得底层操作的全部能力。

完整范围以 Loom 公开的原子能力为界。Loom 0.7.3 没有原生 128 位整数、浮点、专用计数器或 `AtomicRef` 对应类型。现有引用容器的所有权及快照契约也不能用裸指针封装替代。模型类型不提供依赖生产布局或静态构造的 API，例如 `as_std_atomic`、`const_new`。弱 CAS 直接转发，Loom 0.7.3 将其委托给强 CAS。SeqCst 原子访问也沿用 Loom 当前的建模范围。公开文档须说明这些限制。

以下模型示例展示默认内存序的计数和标志操作。

```rust
use qubit_atomic_loom::{LoomAtomicBool, LoomAtomicUsize, RmwOrder};

loom::model(|| {
    let flag = LoomAtomicBool::new(false);
    let count = LoomAtomicUsize::new(0);
    assert_eq!(count.fetch_add(1), 0);
    assert_eq!(count.load(), 1);
    assert!(!flag.rmw(RmwOrder::Release).fetch_or(true));
    assert!(flag.fetch_clear());
    assert!(!flag.load());
});
```

## 实现步骤

1. 在根包公开 `RmwOrder::pair()`。在 `src/atomic/atomic/bool_ops.rs` 实现生产视图的八个方法，复用现有 std 原子引用访问路径。既有布尔专用方法委托默认 AcqRel 视图。
2. 在 `loom/src/lib.rs` 导出模型包接口。用私有实现复用通用更新逻辑，用宏生成各宽度的整数容器和视图。原生 RMW 直接转发一次，不用 load/store 或 CAS 重试代替原生操作。派生的检查式、饱和式及闭包更新通过 Loom 原子执行，保留相同值写入的 RMW 或 CAS 语义。两个包通过契约测试核对语义和内存序。
3. 将根包中依赖 Loom 的测试模块迁到 `loom/tests/`，移除根包对 Loom 的开发依赖。保留现有参考模型的覆盖，并新增通过 `qubit_atomic_loom` 公开接口运行的测试。上游模型只使用本工作区拥有的测试夹具。rs-batch 在自己的仓库验证集成。
4. 更新两个包的用户指南、公开 rustdoc、Cargo 清单和锁文件。CI 分别运行生产包测试和模型包测试。实施时检查根包的发布文件清单，并保留 `loom/` 作为工作区成员。rs-batch 可通过 `../rs-atomic/loom` 路径使用该包。

## 验收

- **操作和返回值。** 对六个 `fetch_*` 方法枚举所有适用的真值组合，对两个条件方法枚举预期匹配、源态不匹配和同值写入。对照两个后端，逐次验证旧值或观察值以及最终状态。在共享视图的单元测试中记录操作和顺序，验证五种 `RmwOrder` 的单次派发，特别是 Release RMW、Release CAS 的 Relaxed 失败序和同值写入。
- **通知和发布。** 用公开的 `LoomAtomicBool` 验证 Release OR 与 AcqRel 清除竞争时通知只被领取一次，两个重叠发布可合并。另建模型，让发布线程先以 Relaxed 写入载荷，再通过 Release OR 置位。消费线程以 Acquire 读取或 AcqRel 清除，在观察到对应置位时断言可读到载荷。载荷断言放在发布线程 join 之前，避免 join 代替待验证的同步。
- **条件竞争。** 两个线程竞争 `set_if_false(true)`，验证恰好一个成功、失败者观察到 `true`。
- **整数、指针和原生接口。** 对每个整数宽度检查接口和类型门控，并验证环绕、检查式拒绝、饱和和旧值与新值的返回契约。用两个线程并发递增同一个 `LoomAtomicUsize`，在 join 后验证计数和各自取得的旧值。验证指针的读写、交换、CAS 和条件更新使用同一原子状态。检查各视图操作所转发的内存序，并确认通过 `as_loom_atomic()` 访问的就是封装持有的原子。
- **工作区边界。** 根包独立构建和测试时不引入 Loom，生产布尔原子仍可静态初始化并在模型外使用。模型包可以独立选中构建、测试和生成文档。用依赖树检查两包的依赖方向。

在 Rust 1.100.1 下执行以下命令。

```sh
cargo +1.100.1 test --locked -p qubit-atomic
cargo +1.100.1 test --locked -p qubit-atomic-loom
cargo +1.100.1 doc --locked -p qubit-atomic-loom --no-deps
cargo +1.100.1 tree --locked -p qubit-atomic -e normal,dev
cargo +1.100.1 tree --locked -p qubit-atomic-loom -e normal
```

原布尔方案已用独立样例验证 Release OR 与 AcqRel swap 的竞争场景。独立包和扩展后的接口由上述命令在实施后验证。
