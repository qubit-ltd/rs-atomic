# Qubit Atomic 使用手册

本手册面向熟悉 Rust、希望在服务中使用原子操作的开发者，适用于 `qubit-atomic 0.19.x`。从一个服务内的批量发号器开始，再处理同一服务的并发容量、一次性操作和配置热更新。

从[接入示例](#接入服务并验证发号)开始，可以走通安装、并发调用和错误处理。随后可按任务查阅。

- 数值与计数：[标量读写](#读取设置和取出原子值)、[整数边界](#为整数更新选择边界策略)、[状态计数](#限制同时运行的任务数)、[浮点指标](#更新浮点指标)
- 并发协调：[布尔与比较交换](#用标志领取一次性操作)、[内存序](#根据同步协议选择内存序)、[引用快照](#让一条请求始终使用同一版配置)
- 集成与排障：[静态初始化和互操作](#静态初始化和平台相关用法)、[失败诊断](#诊断失败与判断是否重试)、[常见症状](#按现象排查)

不带 `fn main()` 的 Rust 片段可以放入临时程序的 `main` 函数运行。

## 接入服务并验证发号

把依赖加入 `Cargo.toml`。最低 Rust 版本为 1.100.1。

```toml
[dependencies]
qubit-atomic = "^0.19"
```

服务要给每批请求分配一段连续的任务编号。所有工作线程必须使用同一个 `Atomic<u64>` 游标。把它放在服务状态里，并将引用传给 `reserve_ids`。如果状态需要跨线程持有，给整个状态套一层 `Arc`。

下面的 `reserve_ids` 可以放进服务模块。将完整代码复制到 `src/main.rs` 后运行 `cargo run`，两个工作线程各领三个编号，断言检查区间互不重叠、耗尽时拒绝且游标保持在 `7`。仓库的 [counter 示例](../examples/counter.rs) 演示固定边界的短写法，可在仓库根目录运行 `cargo run --example counter`。

```rust
use std::{ops::Range, thread};
use qubit_atomic::Atomic;

#[derive(Debug, PartialEq, Eq)]
enum AllocationError {
    EmptyBatch,
    Unavailable { next: u64 },
}

fn reserve_ids(
    next: &Atomic<u64>,
    size: u64,
    end_exclusive: u64,
) -> Result<Range<u64>, AllocationError> {
    next.relaxed().try_update_with(|start| {
        if size == 0 {
            return Err(AllocationError::EmptyBatch);
        }
        let end = start
            .checked_add(size)
            .filter(|&end| end <= end_exclusive)
            .ok_or(AllocationError::Unavailable { next: start })?;
        Ok((end, start..end))
    })
}

fn main() {
    let next = Atomic::new(1_u64);
    let mut ranges = thread::scope(|scope| {
        let a = scope.spawn(|| reserve_ids(&next, 3, 7));
        let b = scope.spawn(|| reserve_ids(&next, 3, 7));
        [a.join().unwrap().unwrap(), b.join().unwrap().unwrap()]
    });
    ranges.sort_by_key(|range| range.start);

    assert_eq!(ranges, [1..4, 4..7]);
    assert_eq!(reserve_ids(&next, 1, 7), Err(AllocationError::Unavailable { next: 7 }));
    assert_eq!(reserve_ids(&next, 0, 7), Err(AllocationError::EmptyBatch));
    assert_eq!(next.load_relaxed(), 7);
}
```

`try_update_with` 把候选游标和业务结果一起交给原子更新。闭包返回 `Ok((end, range))` 时尝试提交 `end`，调用成功后交回该次提交对应的 `range`。如果闭包返回错误，本次调用不写入。服务收到 `EmptyBatch` 可拒绝请求，收到 `Unavailable` 可缩小批量或报告耗尽。其他线程仍可推进游标，所以错误中的 `next` 是这次拒绝所观察的值。

竞争时，库会用新观察值重新调用闭包。闭包只计算候选值和区间。写日志、投递任务等一次性动作放在成功返回后，并直接使用返回的区间。投递失败可能留下编号空洞。跨进程或重启后仍需唯一的编号，应由共享存储或外部服务分配。

生产 `Atomic<T>` 的 `try_update_with` 使用弱比较交换。弱比较交换可能虚假失败，因此即使原子值没有变化，闭包也可能再次执行。如果希望只在观察值不匹配时重试，请改用 `try_update_with_strong_cas`。

固定边界且只需要起点时，可以直接使用 `try_fetch_add_up_to`。其中的上限允许候选游标等于边界，所以 `end_exclusive` 本身不会被发出。编号游标只维护自身状态，使用 `Relaxed` 即可。

## 读取、设置和取出原子值

`Atomic<T>` 支持 `bool`、所有标准整数和 `f32/f64`。运行时用 `new(value)` 或 `From<T>` 构造，标量的 `Default` 使用 `T::default()`。给整数字面量加类型后缀，或写成 `Atomic::<u64>::new(0)`，可以明确整数宽度。需要跨线程持有同一个容器时，克隆外层的 `Arc`。

| 方法 | 何时使用 | 返回值 |
| --- | --- | --- |
| `load()` | 读取当前观察值，例如采样游标 | 观察到的标量副本 |
| `store(value)` | 无条件设置目标值 | `()` |
| `swap(value)` | 无条件设置并收集被替换值，例如读出并清零一批指标 | 本次被替换的值 |
| `into_inner()` | 独占容器所有权时取出最终值 | 容器中的标量，调用消耗容器 |

下面模拟一个指标收集周期。调用 `swap(0)` 后，可用返回值上报这一批数据。用两次操作分开读和清零，会让中途的增量被清零覆盖。

```rust
use qubit_atomic::Atomic;

let requests = Atomic::from(0_u64);
assert_eq!(requests.load(), 0);
requests.store(5);
assert_eq!(requests.swap(0), 5);
assert_eq!(requests.into_inner(), 0);
```

一次读取取得的是当时的观察值。需要让条件和修改一起生效时，使用下面章节的条件更新。泛型代码可用 `AtomicValue` 约束标量读写，用 `AtomicNumber`、`AtomicInteger`、`AtomicUnsignedInteger` 或 `AtomicFloat` 表达更具体的值域。这些约束对应库支持的封闭类型集合。部分方法只实现在具体类型上，例如 `Atomic<u64>` 的有界操作和部分显式内存序算术；泛型参数受整数约束时，仍须核对该方法是否提供泛型入口。

## 为整数更新选择边界策略

整数指标、循环序号和有限的编号空间对溢出有不同要求。对无符号数，减法低于零也算越界；对有符号数，检查覆盖类型的上下界。

| 策略 | 方法 | 提交值与返回值 |
| --- | --- | --- |
| 环绕 | `fetch_add/sub/inc/dec`，`add/sub/inc/dec_and_get` | 到类型边界时环绕。`fetch_*` 返回旧值，`*_and_get` 返回提交的新值 |
| 检查 | `try_fetch_add/sub/inc/dec`，`try_add/sub/inc/dec_and_get` | 越界时返回 `Err(观察值)`。成功分别返回 `Ok(旧值)` 或 `Ok(新值)` |
| 饱和 | `fetch_saturating_add/sub` | 结果截到类型边界，返回旧值。用于允许到达上限后停止增长的指标 |
| 有界 | 有符号和无符号整数的 `try_fetch_inc_up_to`、`try_fetch_dec_down_to`；仅无符号整数的 `try_fetch_add_up_to`、`try_fetch_sub_down_to` | 候选值可以等于边界；checked 算术仍会拒绝溢出或下溢，包括极值处。成功返回旧值，拒绝返回观察值 |

下例用 `u8` 便于看清边界。发号器可以选检查式或有界操作，避免回绕后重复使用编号。指标如果接受饱和，读到最大值时只能知道计数至少到过该上限。

```rust
use qubit_atomic::Atomic;

let value = Atomic::new(254_u8);
assert_eq!(value.fetch_inc(), 254);
assert_eq!(value.try_fetch_inc(), Err(255));
assert_eq!(value.fetch_saturating_add(9), 255);
assert_eq!(value.inc_and_get(), 0);
assert_eq!(value.try_sub_and_get(1), Err(0));
assert_eq!(value.try_add_and_get(4), Ok(4));
assert_eq!(value.try_fetch_add_up_to(1, 5), Ok(4));
assert_eq!(value.try_fetch_sub_down_to(3, 3), Err(5));
assert_eq!(value.try_fetch_dec_down_to(4), Ok(5));
assert_eq!(value.load(), 4);
```

`up_to` 和 `down_to` 都允许候选值恰好等于阈值。零增量也会检查阈值，满足条件可以提交等值的读改写。阈值是本次调用传入的参数。若阈值与其他状态必须一起验证，将它们放入同一容器或由应用同步。

### 合并待处理事件和记录高水位

整数位运算返回更新前的整个位图。用 `fetch_or(mask)` 置位，用 `fetch_and(!mask)` 清除指定的位，用 `fetch_xor(mask)` 翻转指定的位，`fetch_not()` 翻转全部位。工作线程可以置位标记待处理事件，消费者用一次 `swap(0)` 取走标记。同一位重复置位会合并。每次事件都要单独交付时使用队列。

`fetch_max(candidate)` 用于高水位，`fetch_min(candidate)` 用于最小值记录。两者都返回旧值。比如记录最高并发数时，只有候选值大于返回的旧值，才是这次调用提高了高水位。

```rust
use qubit_atomic::Atomic;

let pending = Atomic::new(0_u8);
assert_eq!(pending.fetch_or(0b0011), 0);
assert_eq!(pending.fetch_and(!0b0001), 0b0011);
assert_eq!(pending.fetch_xor(0b0110), 0b0010);
assert_eq!(pending.swap(0), 0b0100);
assert_eq!(pending.fetch_not(), 0);
assert_eq!(pending.swap(0), u8::MAX);

let high_water = Atomic::new(8_usize);
assert_eq!(high_water.fetch_max(12), 8);
assert_eq!(high_water.fetch_max(9), 12);
let minimum = Atomic::new(8_u64);
assert_eq!(minimum.fetch_min(6), 8);
assert_eq!(minimum.load(), 6);
```

## 限制同时运行的任务数

用 `AtomicCount` 跟踪正在运行的任务。任务启动前调用 `try_add_up_to(batch, capacity)`，成功后再调度，拒绝时排队或返回繁忙。任务结束或启动失败后，应用按实际已预留的数量归还。计数器只检查数值边界，申请者身份和重复归还由应用管理。

```rust
use qubit_atomic::AtomicCount;

fn main() {
    let active = AtomicCount::zero();
    assert_eq!(active.try_add_up_to(2, 3), Ok(2));
    assert_eq!(active.try_add_up_to(2, 3), Err(2));
    assert_eq!(active.try_inc_up_to(3), Ok(3));
    assert_eq!(active.try_sub(2), Ok(1));
    assert_eq!(active.try_dec(), Ok(0));
    assert_eq!(active.try_dec(), Err(0));
}
```

`Ok(2)` 表示本次接纳后有两个活跃任务。第二批得到 `Err(2)`，应用可以只尝试接纳一个。减到零表示这次操作把计数降到了零。停机流程还要先关闭接纳入口，才能把归零用于完成判断。`load()` 和 `is_zero()` 都只读一次，后续动作仍可能和其他线程竞争。

零增量仍会按边界检查未变化的候选值：

```rust
use qubit_atomic::AtomicCount;

assert_eq!(AtomicCount::new(6).try_add_up_to(0, 5), Err(6));
assert_eq!(AtomicCount::new(6).try_add_up_to(0, 6), Ok(6));
assert_eq!(AtomicCount::new(4).try_add_up_to(6, 10), Ok(10));
```

`AtomicCount` 使用 `usize`，可正可负的差值用 `AtomicSignedCount`（`isize`）。两者的普通 `inc/dec/add/sub` 在越界时 panic，`try_*` 方法返回 `Err(观察值)`。成功的计数器更新返回新计数。需要固定整数宽度或饱和语义时，选择 `Atomic<T>`。普通整数加减会环绕，检查式操作拒绝越界，饱和加减停在类型边界。

### 查询计数和匹配归还结果

`new(value)` 和 `zero()` 可用于静态初始化。日常用 `load()` 采样，独立指标可用 `load_relaxed()`，顺序一致的协议可用 `load_seq_cst()`。`is_zero()`、`is_positive()` 以及有符号计数的 `is_negative()` 各读取一次。若要基于同一个时点判断正负和零，读取一次后检查局部变量。

普通的 `inc/dec/add/sub` 适合应用已能保证边界的路径。输入或竞争可能使边界检查失败时，用 `try_inc/try_dec/try_add/try_sub` 匹配结果。无符号计数另提供 `try_inc_up_to`、`try_add_up_to`、`try_dec_down_to`、`try_sub_down_to`，阈值包含端点，成功值仍为新计数。比如某类计数必须至少保留两个单位时，用 `try_sub_down_to(amount, 2)` 检查扣减后的数值。对有符号计数，`sub(delta)` 表示减去带符号的参数，因此减去负数会增加计数。

```rust
use qubit_atomic::{AtomicCount, AtomicSignedCount};

let active = AtomicCount::new(5);
assert_eq!(active.try_sub_down_to(3, 2), Ok(2));
assert_eq!(active.try_dec_down_to(2), Err(2));
assert!(active.is_positive());
assert_eq!(active.sub(2), 0);
assert!(active.is_zero());

let balance = AtomicSignedCount::zero();
assert_eq!(balance.dec(), -1);
assert!(balance.is_negative());
assert_eq!(balance.add(4), 3);
assert_eq!(balance.try_sub(-2), Ok(5));
assert_eq!(AtomicSignedCount::new(isize::MIN).try_dec(), Err(isize::MIN));
```

`Err(观察值)` 或边界 panic 表示本次调用没有提交写入。报告值来自被拒绝的尝试，在结果返回或 panic 被观察到时可能已经过期：例如，递减观察到零后被拒绝，即使另一线程在本次调用返回前递增，仍可能报告 `0`。其他调用仍可改变当前值。若归还需要在析构中发生，应显式处理检查式方法的错误，避免清理路径因下溢而 panic。

## 用标志领取一次性操作

多个工作线程同时尝试领取初始化任务时，可以用强比较交换把 `false` 改成 `true`。成功方执行初始化，失败方跳过领取。下面检查两个返回分支。运行 `cargo run --example boolean_flag` 可验证并发下只有一个领取者。

```rust
use qubit_atomic::Atomic;

fn main() {
    let claimed = Atomic::new(false);
    assert_eq!(claimed.compare_exchange(false, true), Ok(false));
    assert_eq!(claimed.compare_exchange(false, true), Err(true));
}
```

`Ok(旧值)` 表示完成了状态切换，`Err(观察值)` 表示本次未提交。领取和完成是两个阶段。其他线程若要等待初始化结束，需要单独的完成状态或同步原语。手写重试循环时可用 `compare_exchange_weak`，即使观察值恰好等于预期值也要检查 `Result`，因为弱比较交换允许虚假失败。

### 用布尔操作维护请求标志

无条件置位和清除可用 `fetch_set()`、`fetch_clear()`，需要翻转就用 `fetch_not()`。它们都返回修改前的状态。比如工作线程置位“需要刷新”，后台线程可以用 `fetch_clear()` 领取并清除这次标志。逻辑组合用 `fetch_and`、`fetch_or`、`fetch_xor`，也都返回旧状态。

`set_if_false(new)` 和 `set_if_true(new)` 接受要写入的布尔值，匹配时返回 `Ok(())`，否则返回 `Err(观察值)`。参数可以和预期状态相同，此时一次成功比较交换仍可提交等值修改。

```rust
use qubit_atomic::Atomic;

let refresh = Atomic::new(false);
assert!(!refresh.fetch_set());
assert!(refresh.fetch_clear());
assert!(!refresh.fetch_not());
assert!(refresh.fetch_and(false));
assert!(!refresh.fetch_or(true));
assert!(refresh.fetch_xor(true));
assert_eq!(refresh.set_if_true(false), Err(false));
assert_eq!(refresh.set_if_false(true), Ok(()));
```

需要为布尔逻辑操作选择显式内存序时，可通过 `rmw(order)` 调用，例如 `flag.rmw(RmwOrder::AcqRel).fetch_and(mask)`。这些方法返回旧值；即使值保持不变，仍会执行读改写并保留所选内存序。

### 读取比较交换结果

强比较交换只在预期值不匹配时失败。弱比较交换可虚假失败，适合调用者已经准备重试的路径。对于浮点强比较交换，匹配依据是原始位。应通过方法的结果分支判断成功。

| 方法 | 成功结果 | 失败结果 |
| --- | --- | --- |
| `compare_exchange`、`compare_exchange_weak` | `Ok(旧值)` | `Err(观察值)` |
| `compare_set`、`compare_set_weak` | `Ok(())` | `Err(观察值)` |
| `compare_and_exchange` | 直接返回被替换的值 | 直接返回观察值 |
| `compare_and_exchange_weak` | `Ok(旧值)` | `Err(观察值)` |

如果只想尝试一次，调用强版本并处理失败。如果要重试，用失败返回的观察值重新计算候选，避免以过期候选覆盖其他线程的更新。下面手写“推进到至少目标值”的循环，实际只需要高水位时，也可直接用 `fetch_max`。

```rust
use qubit_atomic::Atomic;

fn advance_to_at_least(observed_seq: &Atomic<u64>, target: u64) {
    let mut current = observed_seq.load();
    while current < target {
        match observed_seq.compare_exchange_weak(current, target) {
            Ok(_) => return,
            Err(observed) => current = observed,
        }
    }
}

let seq = Atomic::new(6_u64);
advance_to_at_least(&seq, 8);
advance_to_at_least(&seq, 7);
assert_eq!(seq.compare_set(7, 9), Err(8));
assert_eq!(seq.compare_and_exchange(8, 10), 8);
assert_eq!(seq.load(), 10);
```

### 根据结果选择更新方法

| 需要的结果 | 方法 |
| --- | --- |
| 无条件更新，拿到旧值或提交的新值 | `fetch_update` / `update_and_get` |
| 闭包以 `None` 拒绝，调用者需要保留观察值 | `try_fetch_update` 返回 `Ok(旧值)`，`try_update_and_get` 返回 `Ok(新值)`，两者拒绝时都返回 `Err(观察值)` |
| 返回业务错误，或带出与成功提交绑定的结果 | `try_update_with` |

闭包返回与输入相同的候选值仍会尝试提交。读取一次、判断、再写回是多步操作。条件和修改需要一起生效时，将两者放入一次条件更新。

更新闭包接收该轮观察值。无条件方法需要返回一个候选值，条件方法用 `Some(candidate)` 尝试提交、用 `None` 拒绝。`try_update_with` 用 `Result<(候选值, 业务结果), 业务错误>` 区分提交候选与业务拒绝。上面的发号器展示了这种用法。下面单独验证取旧值、取新值和拒绝结果。业务逻辑应使用相应的返回值，避免在成功后再次读取来还原本次结果。

```rust
use qubit_atomic::Atomic;

let batch_size = Atomic::new(2_u64);
assert_eq!(batch_size.fetch_update(|n| n * 2), 2);
assert_eq!(batch_size.update_and_get(|n| n + 1), 5);
assert_eq!(batch_size.try_fetch_update(|n| (n < 6).then_some(6)), Ok(5));
assert_eq!(batch_size.try_update_and_get(|n| (n > 0).then_some(0)), Ok(0));
assert_eq!(batch_size.try_fetch_update(|n| (n > 0).then_some(1)), Err(0));
```

竞争可能让候选失效，库会重新执行闭包。回调函数体在提交前 panic 时，该轮候选尚未提交。按值捕获对象也可能在回调正常返回后、候选提交成功后析构并 panic；提交不会回滚，但析构过程中的后续写入（包括同线程再次调用 `store`）可能在当前值被观察前改变它。其他调用或回调自身已经完成的写入依然有效。候选相等、显式拒绝和比较交换失败分别对应等值提交、结束调用和按新观察值重试。

### 根据同步协议选择内存序

| 操作 | 默认内存序 |
| --- | --- |
| 标量 `load`、计数器 `load` | `Acquire` |
| 标量 `store` | `Release` |
| 标量读改写、计数器更新 | `AcqRel`，失败 CAS 用 `Acquire` |

像编号游标或独立指标可以通过 `relaxed()` 选择宽松的读改写。用标志发布数据时，发布方在准备好数据后执行 release 操作，读方必须用 acquire 操作观察到对应发布，才能借此建立同步。需要其他顺序时，使用 `rmw(RmwOrder::…)` 或 `seq_cst()`。读写使用容器上的方法，如 `load_relaxed()`、`store_seq_cst()`。引用快照的同步由 `arc-swap` 的默认策略提供。

#### 显式读写与读改写视图

标量的 `load_relaxed()` / `store_relaxed(value)` 适用于只关心该存储位置的读写。`load_seq_cst()` / `store_seq_cst(value)` 参与所有 SeqCst 操作的全序。需要替换或累计时，在标量上用 `rmw(order)` 借出 `Rmw<'_, T>`，在计数器上借出 `CountRmw<'_, T>`。快捷方法 `relaxed()`、`seq_cst()` 等价于对应的 `rmw` 调用。选择只作用于通过该视图执行的读改写，容器的默认顺序仍供其他调用使用。

| `RmwOrder` | 成功的读改写 | 失败的 CAS 或 CAS 循环中的初次读取 |
| --- | --- | --- |
| `Relaxed` | Relaxed | Relaxed |
| `Acquire` | Acquire | Acquire |
| `Release` | Release | Relaxed |
| `AcqRel` | AcqRel | Acquire |
| `SeqCst` | SeqCst | SeqCst |

失败的 CAS 只有读取效果。指定 `Release` 时，只有成功写入才能发布先前写入的数据。下面演示单次发布：发布者先写数据，再用带 Release 的 `swap` 置位。读者通过默认 Acquire 的 `load` 观察到置位后，再读取数据。示例用轮询演示顺序；长时间等待适合使用阻塞同步原语。

```rust
use qubit_atomic::{Atomic, RmwOrder};
use std::thread;

let payload = Atomic::new(0_u64);
let ready = Atomic::new(false);
thread::scope(|scope| {
    scope.spawn(|| {
        payload.store_relaxed(42);
        assert!(!ready.rmw(RmwOrder::Release).swap(true));
    });
    while !ready.load() {
        thread::yield_now();
    }
    assert_eq!(payload.load_relaxed(), 42);
});
```

`Rmw` 支持通用的交换、CAS 和闭包更新，并按具体标量类型提供算术和位运算。计数器视图提供计数器允许的检查式与有界方法，调用 `active.relaxed().try_inc_up_to(limit)` 时仍执行容量检查。

## 让一条请求始终使用同一版配置

把需要一起更新的批量上限和超时放在同一个不可变配置里。每条请求只从 `AtomicRef<Config>` 读取一次，再从该快照取出所需字段。短读用 `load_guard()`。需要把快照传给别的组件时，用 `load()` 取得可持有的 `Arc<T>`，或者用 `guard.into_arc()` 继续持有刚读到的那一版。

```rust
use std::sync::Arc;
use qubit_atomic::AtomicRef;

#[derive(Debug)]
struct Config {
    batch_limit: u64,
    timeout_ms: u64,
}

fn main() {
    let config = Arc::new(AtomicRef::from_value(Config {
        batch_limit: 3,
        timeout_ms: 100,
    }));
    let reader = Arc::clone(&config);
    let before = reader.load_guard();

    let replacement = Arc::new(Config {
        batch_limit: 5,
        timeout_ms: 150,
    });
    let old = config.compare_exchange(before.as_arc(), replacement).unwrap();
    assert_eq!((old.batch_limit, old.timeout_ms), (3, 100));

    let after = reader.load();
    assert_eq!((after.batch_limit, after.timeout_ms), (5, 150));
    assert_eq!((before.batch_limit, before.timeout_ms), (3, 100));

    let stale_edit = Arc::new(Config {
        batch_limit: 8,
        timeout_ms: 100,
    });
    let observed = config.compare_exchange(before.as_arc(), stale_edit).unwrap_err();
    assert!(Arc::ptr_eq(&observed, &after));
}
```

示例中的发布完成后，接下来的读取拿到新版配置。此前取得的 guard 在持有期间仍能访问原快照。运行 `cargo run --example reference` 可验证发布和冲突场景。`compare_exchange` 比较 `Arc` 的分配身份，`as_arc()` 借出 guard 已观察的引用。遇到冲突，应用可用 `Err` 返回的快照重算改动，或报告版本冲突。如果中间换走又装回同一个 `Arc`，身份比较仍可能成功。若需要检测中间的替换，每次发布使用新的快照分配或加入版本协议。

`store` 直接发布，`swap` 还把旧快照交给调用方。旧快照会存活到其最后一个所有者释放为止。若载荷的析构可能 panic，要注意替换后的旧值可能在提交后才析构，失败候选也可能在返回冲突结果前析构。提交后的 panic 不会回滚已完成的发布；其他写入（包括捕获对象析构时执行的写入）仍可能改变当前快照。

### 选择引用发布和更新方法

有现成的 `Arc<T>` 时用 `AtomicRef::new(arc)`，持有普通的 `T` 时用 `from_value(value)` 由容器分配初始快照。`load()` 取得拥有所有权的 `Arc<T>`，可以缓存或交给其他组件。短暂读字段用 `load_guard()`。当同一次读既要看字段又要用于身份比较时，用 `guard.as_arc()` 借用同一分配；后续需要拥有同一快照时，消耗 guard 调用 `into_arc()`。用 `Arc::clone` 共享外层容器时，读者会继续得到后续发布的版本。

| 发布方式 | 返回值与用途 |
| --- | --- |
| `store(arc)` | 无条件发布，返回 `()`。适合管理端已经决定要安装哪份完整配置 |
| `swap(arc)` | 无条件发布，返回被替换的 `Arc<T>`。适合调用方要保留或控制释放旧快照 |
| `compare_exchange(&expected, arc)` | 身份匹配时返回 `Ok(旧 Arc)`，否则返回 `Err(观察到的 Arc)` |
| `fetch_update` / `update_and_get` | 闭包基于 `&Arc<T>` 生成下一份快照，分别返回旧快照和提交后的快照 |
| `try_fetch_update` / `try_update_and_get` | 闭包返回 `Option<Arc<T>>`，拒绝时交回该轮观察到的快照，成功时分别返回旧快照或提交的快照 |
| `try_update_with` | 闭包返回候选快照和业务结果，或直接返回业务错误。成功后适合记录本次发布的版本号 |

下面模拟并发管理端的配置版本约束。应用传入候选版本，函数式更新基于每轮看到的最新观察值验证它。拒绝时可以把观察版本交给调用者，让调用者重新读取配置或报告冲突。

```rust
use qubit_atomic::AtomicRef;
use std::sync::Arc;

#[derive(Debug)]
struct Config {
    revision: u64,
    batch_limit: u64,
}

let config = AtomicRef::from_value(Config { revision: 1, batch_limit: 3 });
let revision = config.try_update_with(|current| {
    if current.revision >= 2 {
        return Err(current.revision);
    }
    let next = Arc::new(Config { revision: 2, batch_limit: 5 });
    Ok((next, 2))
});
assert_eq!(revision, Ok(2));
let rejected = config.try_fetch_update(|_| None).unwrap_err();
assert_eq!((rejected.revision, rejected.batch_limit), (2, 5));

let prior = config.fetch_update(|current| Arc::new(Config {
    revision: current.revision + 1,
    batch_limit: current.batch_limit,
}));
assert_eq!(prior.revision, 2);
let owned = config.load_guard().into_arc();
assert_eq!(owned.revision, 3);

config.store(Arc::new(Config { revision: 4, batch_limit: 6 }));
let replaced = config.swap(Arc::new(Config { revision: 5, batch_limit: 7 }));
assert_eq!(replaced.revision, 4);
```

引用闭包同样可能重跑。每次尝试应基于传入的快照构造候选，发布后才记录审计、发送通知。长期保存 `Arc` 或 guard 都会延长相应快照的存活时间。每次请求读取整份快照时，只要持有该快照，各字段就属于同一份配置。

## 更新浮点指标

`Atomic<f32>` 和 `Atomic<f64>` 都支持 `fetch_add`、`fetch_sub` 返回旧值，以及 `add_and_get`、`sub_and_get` 返回成功提交的新值。乘除、缩放或上下界规则可用闭包表达。浮点算术在竞争下会重新计算，累加顺序会影响舍入。需要可复现的聚合时，由应用规定计算顺序。

比较交换匹配完整的 IEEE-754 位模式。`0.0` 和 `-0.0` 不匹配，NaN 也只有位模式相同才匹配。应用可用 `compare_exchange` 的 `Result` 判断是否写入。检查数值范围时用 `try_update_and_get` 检验候选的 `is_finite()`，拒绝值来自当轮读到的浮点数。

```rust
use qubit_atomic::Atomic;

let metric = Atomic::new(-0.0_f64);
assert_eq!(metric.compare_exchange(0.0, 1.0).unwrap_err().to_bits(), (-0.0_f64).to_bits());
assert_eq!(metric.fetch_add(4.0).to_bits(), (-0.0_f64).to_bits());
assert_eq!(metric.sub_and_get(1.0), 3.0);
assert_eq!(metric.try_update_and_get(|current| {
    let candidate = current * f64::INFINITY;
    candidate.is_finite().then_some(candidate)
}), Err(3.0));
```

## 从旧版原子 API 迁移

旧版 `AtomicRef::fork()` 对应 `AtomicRef::new(current.load())`：将读出的值作为新容器的初始快照，因此创建独立容器。旧版 `ArcAtomic*` 共享所有权封装对应 `Arc::new(...)` 和外层 `Arc::clone`；传递已有的 `Arc` 也会共享同一容器。克隆已加载的载荷不会共享容器。

旧版标量 `inner()` 在支持的整数和布尔类型上对应 `as_std_atomic()`，在浮点类型上对应借用位存储的 `as_std_bits()`。直接访问与包装层访问必须遵循同一内存序协议。这些访问器并非所有后端都提供。128 位类型使用 `portable-atomic`，缺少原生支持时可能回退到锁，且没有标准库借用访问器。

## 静态初始化和平台相关用法

`atomic::primitive` 中的类型名是 `Atomic<T>` 的别名。运行时用 `new`，在 `static` 中使用具体类型的 `const_new`。以下指标采用饱和加法，达到上限后读数停在上限。

```rust
use qubit_atomic::Atomic;
use qubit_atomic::atomic::primitive::AtomicU64;

static REQUESTS: AtomicU64 = AtomicU64::const_new(0);

fn record_request(total: &Atomic<u64>) {
    total.relaxed().fetch_saturating_add(1);
}

fn main() {
    record_request(&REQUESTS);
    assert_eq!(REQUESTS.load_relaxed(), 1);
}
```

### 与标准库原子接口互操作

某些接口接收 `&std::sync::atomic::AtomicU64` 一类的引用。对具有标准后端的标量，`as_std_atomic()` 借用同一份存储。浮点的 `as_std_bits()` 借用整数位存储，`f32` 对应 `AtomicU32`，`f64` 对应 `AtomicU64`。直接访问后端时，要让所选内存序与包装层调用遵循同一同步协议。对浮点位存储，先用 `to_bits()` / `from_bits()` 在数值和位模式之间转换。整数位上的算术操作会直接改变位模式。

```rust
use qubit_atomic::Atomic;
use std::sync::atomic::Ordering;

let total = Atomic::new(0_u64);
total.as_std_atomic().store(12, Ordering::Relaxed);
assert_eq!(total.load_relaxed(), 12);

let coefficient = Atomic::new(1.25_f32);
let bits = coefficient.as_std_bits().load(Ordering::Relaxed);
assert_eq!(f32::from_bits(bits), 1.25);
```

## 诊断失败与判断是否重试

先区分观察值、业务错误和 panic。比较交换返回 `Err(observed)` 时，可用该观察值重新计算；弱 CAS 还允许虚假失败。有界更新或数值检查返回 `Err(observed)` 时，先核对观察值、增量和阈值，单纯重试相同参数可能继续失败。使用 `try_update_with` 时，应用定义错误类型，可一并返回拒绝原因和观察数据，例如发号器的 `Unavailable { next }`。

如果调用 panic，检查是计数越界、回调函数体失败，还是按值捕获对象、引用载荷或临时结果析构失败。计数越界及提交前的回调函数体 panic 表示该轮尝试未提交。若按值捕获对象在回调正常返回后析构并 panic，候选可能已经提交；后续 panic 不会回滚该提交，其他写入（包括捕获对象析构时执行的写入）仍可能改变当前值。引用 CAS 失败后，候选快照或先前观察值的析构 panic 会中止重试。成功发布后，释放旧快照也可能在返回前 panic，此时提交已经生效。需要重试外部业务操作时，应基于业务的幂等或恢复协议判断，原子操作的结果只覆盖其单个容器。

## 适用范围与性能

标量、计数器和引用容器各自只协调一个存储位置。多个原子字段即使都使用 `SeqCst`，连续读取也可能看到不同时间点的状态。需要整体一致性的服务字段适合使用快照或锁。等待唤醒、资源凭证和跨进程的持久状态需要应用提供对应机制。

本 crate 要求目标平台支持 8、16、32、64 位和指针宽度的原子操作。`as_std_atomic()` 仅适用于由受支持的 std 标量原子支持的类型。浮点 `as_std_bits()` 借用存放其位模式的 std 整数原子（`AtomicU32` 或 `AtomicU64`），不是浮点原子。128 位整数由 `portable-atomic` 提供，缺少原生支持时回退实现可能使用锁，且没有标准库借用访问器。引用更新还涉及分配、引用计数、竞争重试和回收。评估热点时，在实际目标和竞争强度下测量，尤其要覆盖浮点算术、检查式更新和快照替换。

## 按现象排查

| 现象 | 排查方式 |
| --- | --- |
| 分配或计数更新被拒绝 | 从结果取观察值，核对批量、整数边界和传入的阈值。按业务决定缩小批量、等待或报错 |
| 读到的计数和成功返回值不同 | 返回值属于本次提交。后续读取可能观察到其他线程的更新 |
| 更新闭包执行多次 | 竞争下会重新计算候选。把日志、发送和持久化移到成功分支 |
| 配置字段相同但比较交换失败 | 检查是否为同一个 `Arc` 分配。用失败返回的快照重新计算 |
| 视图找不到 `load` 或 `store` | `rmw` 视图提供读改写操作。到原容器上调用相应读写方法 |
| 静态构造无法解析 | 使用具体别名，或写成 `Atomic::<u64>::const_new(0)` |

## 延伸阅读

- [中文 README](../README.zh_CN.md)
- [API 文档](https://docs.rs/qubit-atomic)

## 发布和领取布尔标志

当一个状态转换需要协调标志及其关联数据时，可以使用 `Atomic<bool>`。生产者先
写入载荷，再通过 Release RMW 将标志置为 `true`。消费者以 Acquire 读到标志，或
使用默认 AcqRel 清除标志后，可以依赖这次同步读取载荷。这并不能让多个独立字段
成为原子快照；字段必须整体切换时，应使用 `AtomicRef` 或锁。

```rust
use qubit_atomic::{Atomic, RmwOrder};

let ready = Atomic::new(false);
assert!(!ready.rmw(RmwOrder::Release).fetch_or(true));
assert!(ready.fetch_clear()); // 默认 AcqRel
assert!(!ready.load());       // 默认 Acquire
```

有序的 `fetch_and`、`fetch_or`、`fetch_xor`、`fetch_not`、`fetch_set` 和 `fetch_clear`
都返回操作前的值。`set_if_false(new)` 和 `set_if_true(new)` 执行一次强比较交换：
成功返回 `Ok(())`，失败返回 `Err(observed)`。即使新旧值相同，方法仍会执行对应的
RMW 或比较交换，因此内存序效果也会保留。

| 操作 | 返回值 | 默认内存序 |
| --- | --- | --- |
| `load()` | 观察到的值 | Acquire |
| `store(value)` | 无返回值 | Release |
| `fetch_*`、`swap`、`compare_exchange`、更新方法 | 依具体方法返回旧值或新值 | AcqRel（CAS 失败序为 Acquire） |
| `relaxed()` 视图 | 依具体方法返回 | Relaxed |
| `rmw(RmwOrder::Release)` 视图 | 依具体方法返回 | Release（CAS 失败序为 Relaxed） |

生产环境中的静态值可用 `AtomicBool::const_new(false)` 初始化。若要穷举并发交错，
请使用仓库 [`loom/` 目录](https://github.com/qubit-ltd/rs-atomic/tree/main/loom)
中的独立 `qubit-atomic-loom` 包，操作说明见 [Loom 指南](https://github.com/qubit-ltd/rs-atomic/blob/main/loom/README.zh_CN.md)。
模型包不会打入生产 crate 归档。调用方通过构建配置选择生产类型或模型类型；本 crate
没有用于切换后端的 feature。

## 使用 Loom 检查并发行为

在应用的测试目标中添加 Loom 和模型包依赖。开发期间可用本地路径引用工作区中的包：

```toml
[dev-dependencies]
loom = "^0.7"
qubit-atomic-loom = { path = "../rs-atomic/loom" }
```

可运行模型必须在 `loom::model` 内创建所有 Loom 原子。模型闭包可能在多种调度下反复
执行，因此其中应放模型初始化和断言，不应放外部副作用。

```text
use qubit_atomic_loom::{LoomAtomicBool, LoomAtomicUsize, RmwOrder};

#[test]
fn test_release_or_and_clear_compose_expected_boolean_state() {
    loom::model(|| {
        let ready = LoomAtomicBool::new(false);
        let count = LoomAtomicUsize::new(0);
        assert_eq!(count.fetch_add(1), 0);
        assert_eq!(count.load(), 1);
        assert!(!ready.rmw(RmwOrder::Release).fetch_or(true));
        assert!(ready.fetch_clear());
        assert!(!ready.load());
    });
}
```

运行 `cargo +1.100.1 test --locked -p qubit-atomic-loom --test bool_models_tests test_release_or_and_clear_compose_expected_boolean_state -- --exact` 可执行该具名示例，预期运行一个测试。
该包可从仓库的 [`loom/` 目录](https://github.com/qubit-ltd/rs-atomic/tree/main/loom)
获取，不会打入生产 crate 归档。它声明了 `publish = false`，因此不是 crates.io
依赖。生产调用方从 crates.io 引入 `qubit-atomic`。Loom 应只放在开发依赖中；生产
crate 不依赖 Loom，也没有 Loom feature。独立包的类型清单、裸访问器、指针安全条件和
能力边界见仓库中的 [Loom README](https://github.com/qubit-ltd/rs-atomic/blob/main/loom/README.zh_CN.md)。
