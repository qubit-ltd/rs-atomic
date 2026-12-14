# Qubit Atomic Loom 模型包

`qubit-atomic-loom` 为 Loom 原子类型提供包装，补上 `qubit-atomic` 中常用的默认内存序和更新方法。需要枚举线程调度、验证共享原子状态断言时，可在测试中使用它。生产 crate 不依赖 Loom；模型包是独立的 workspace 成员，不会发布到 crates.io。

[English](README.md) · [生产 crate 使用手册](../doc/user_guide.zh_CN.md)

## 在应用中添加依赖

本地 checkout 与调用方项目并列时，可以把模型包作为测试依赖。直接调用 `loom::model` 的测试也要显式依赖 Loom：

```toml
[dev-dependencies]
loom = "^0.7"
qubit-atomic-loom = { path = "../rs-atomic/loom", version = "^0.0" }
```

该路径用于本地开发，应按 checkout 实际位置调整。`qubit-atomic-loom` 设置了 `publish = false`，下游不能将它作为 crates.io 包使用。请将它放在 `[dev-dependencies]` 中；生产应用使用 `qubit-atomic`，并由应用自己的构建配置选择相应实现。此包装包没有用于切换后端的 Cargo feature。

## 运行完整模型

所有模型原子都要在 `loom::model` 闭包中创建。Loom 会探索不同调度并重复运行闭包；断言失败时，表示存在不符合预期的交错。

```rust
use qubit_atomic_loom::{LoomAtomicBool, LoomAtomicUsize, RmwOrder};

fn main() {
    loom::model(|| {
        let flag = LoomAtomicBool::new(false);
        let count = LoomAtomicUsize::new(0);

        assert_eq!(count.fetch_add(1), 0); // 旧值
        assert_eq!(count.load(), 1);
        assert!(!flag.rmw(RmwOrder::Release).fetch_or(true));
        assert!(flag.fetch_clear()); // 默认 AcqRel，返回旧值
        assert!(!flag.load());
    });
}
```

在仓库根目录运行 `cargo +1.100.1 test --locked -p qubit-atomic-loom` 可检查模型包自身。下游模型则使用调用方测试目标的常规 Cargo 命令。模型闭包可能重复执行，因此不要在其中放置 I/O、日志或其他不可重复的外部副作用。

## 类型和共用操作

根模块导出下列容器及对应的借用 RMW 视图：

Loom 原子继承生产包的目标要求：平台须支持 8、16、32、64 位及指针宽度
原子操作。下表还列出各类型的可用条件；例如 64 位包装器要求
`cfg(target_has_atomic = "64")`。

| 类型 | 目标平台 | 专用操作 |
| --- | --- | --- |
| `LoomAtomicBool`、`LoomBoolRmw` | Loom 支持布尔原子的目标 | `fetch_and/or/xor/nand/not/set/clear`、`set_if_false`、`set_if_true` |
| `LoomAtomicU8/U16/U32/Usize` 和 `LoomU8Rmw/U16Rmw/U32Rmw/UsizeRmw` | 支持对应基础类型原子的目标 | 与生产标量对应的整数算术、位运算、min/max、检查式、饱和式和限值操作 |
| `LoomAtomicI8/I16/I32/Isize` 及对应 `Loom*Rmw` 视图 | 支持对应基础类型原子的目标 | 与生产标量对应的有符号整数操作 |
| `LoomAtomicU64/I64`、`LoomU64Rmw/I64Rmw` | 仅在 `cfg(target_has_atomic = "64")` 时提供 | 与其他宽度相同的整数操作族 |
| `LoomAtomicPtr<T>`、`LoomPtrRmw<'_, T>` | 支持指针原子的目标 | 指针交换、比较交换和更新 |

所有容器都提供 `new`、`into_inner`、`load`、`load_relaxed`、`load_seq_cst`、`store`、`store_relaxed`、`store_seq_cst`、`rmw`、`relaxed`、`seq_cst`、`swap`、强弱 `compare_exchange` 以及通用更新方法。共用签名如下：

```rust
fn fetch_update(&self, f: impl FnMut(T) -> T) -> T;
fn update_and_get(&self, f: impl FnMut(T) -> T) -> T;
fn try_fetch_update(&self, f: impl FnMut(T) -> Option<T>) -> Result<T, T>;
fn try_update_and_get(&self, f: impl FnMut(T) -> Option<T>) -> Result<T, T>;
fn try_update_with<R, E, F>(&self, f: F) -> Result<R, E>
where
    F: FnMut(T) -> Result<(T, R), E>;
```

这里的 `T` 表示内部标量或指针类型。RMW 视图的方法按值接收视图（`self`），并使用视图选定的内存序。`try_fetch_update` 提交成功时返回旧观察值，闭包拒绝时返回 `Err(observed)`。`try_update_and_get` 成功返回提交的新值，拒绝时返回观察值。`try_update_with` 成功返回调用方提供的结果 `R`，拒绝时返回 `E`。发生竞争时，任意更新闭包都可能基于新观察值再次调用；闭包必须可重复执行，不能产生外部副作用。日志、消息和持久化应在方法成功返回后处理。重试后的结果可能与首次计算不同。

默认顺序与 `qubit-atomic` 一致：Acquire 读取、Release 写入、AcqRel RMW。比较交换失败默认使用 Acquire。`RmwOrder::pair()` 的映射为：Relaxed 对应 Relaxed/Relaxed，Acquire 对应 Acquire/Acquire，Release 对应 Release/Relaxed，AcqRel 对应 AcqRel/Acquire，SeqCst 对应 SeqCst/SeqCst。非 CAS RMW 只使用成功序。

包装层没有覆盖所有原生操作时，可通过 `as_loom_atomic()` 借用同一个底层 Loom 原子，调用 Loom 原生操作并显式指定顺序，也可使用 Loom 原有签名的 `fetch_update` 和 `compare_and_swap`。布尔容器和 `LoomBoolRmw` 视图都直接提供 `fetch_nand`。直接访问与包装层调用必须遵循同一套同步协议。

## 指针和裸访问的安全要求

`LoomAtomicPtr<T>` 只传递指针值，不会解引用、分配或释放指向对象，也不拥有其生命周期。应用必须确保所有可能执行的线程和调度中，被解引用的对象始终存活，并独立遵守别名与可变性规则。模型可以只比较地址而不解引用。整数和指针包装器提供的 `with_mut` 仅适用于调用方独占持有 `&mut` 的阶段；它只允许访问原子槽位，不会借出指针指向的对象。`into_inner` 会消耗容器并取出其中的值。

`unsync_load` 遵循 Loom 后端的安全约定：读取期间没有其他线程访问该原子，且所有访问都满足 Rust 的同步要求。先前的未同步访问可能使之后的裸读无效，即使调度把两次访问错开；时间错开本身不会建立 happens-before 关系。并发代码优先使用有序 `load`。模型包还重导出 Loom 的 `Ordering`、`fence` 和 `spin_loop_hint`，便于编写模型测试。

## 建模范围

包装层的范围受 Loom 原生原子类型限制。模型 API 没有 128 位整数、浮点数、`AtomicCount`、`AtomicSignedCount` 或 `AtomicRef` 对应类型。依赖生产布局或静态构造的 API（如 `const_new` 和 `as_std_atomic`）也不提供。模型原子必须在活动模型中运行期创建；生产静态值仍由 `qubit-atomic` 支持。

Loom 0.7.3 的弱比较交换会委托给强比较交换，因此此后端不会探索弱 CAS 的虚假失败。SeqCst 原子操作遵循 Loom 的建模语义及其限制；模型结果不能视为对 Loom 模型之外行为的证明。模型只能验证其线程、状态和断言所表达的性质。

## 打包边界

模型包位于仓库的 [`loom/` 目录](https://github.com/qubit-ltd/rs-atomic/tree/main/loom)，不会包含在生产 `qubit-atomic` crate 归档中。`qubit-atomic-loom` 设置了 `publish = false`；请从仓库 checkout 中通过 workspace 或本地路径使用。生产依赖和生产示例不要引入模型包。若应用需要在本仓库之外长期维护并发模型，可以自行 vendor 或 fork 这份源码。
