# Qubit Atomic

[![Rust CI](https://github.com/qubit-ltd/rs-atomic/actions/workflows/ci.yml/badge.svg)](https://github.com/qubit-ltd/rs-atomic/actions/workflows/ci.yml)
[![Coverage](https://img.shields.io/endpoint?url=https://qubit-ltd.github.io/rs-atomic/coverage-badge.json)](https://qubit-ltd.github.io/rs-atomic/coverage/)
[![Crates.io](https://img.shields.io/crates/v/qubit-atomic.svg?color=blue)](https://crates.io/crates/qubit-atomic)
[![Rust](https://img.shields.io/badge/rust-1.100.1+-blue.svg?logo=rust)](https://www.rust-lang.org)
[![License](https://img.shields.io/badge/license-Apache%202.0-blue.svg)](LICENSE)
[![English Document](https://img.shields.io/badge/Document-English-blue.svg)](README.md)

为 Rust 提供类似 JDK 的用户友好原子操作封装。

## 概述

Qubit Atomic 是一个全面的原子操作库，提供易于使用的原子类型和合理的默认内存序，类似于 Java 的 `java.util.concurrent.atomic` 包。它隐藏了内存序的复杂性，让基础类型的转发封装保持轻量，并允许高级用户访问底层类型以进行细粒度控制。

## 设计目标

- **易用性**：通过合理的默认值隐藏内存序复杂性
- **完整性**：提供类似 JDK atomic 类的高级操作
- **安全性**：保证内存安全和线程安全
- **性能**：基础类型使用轻量转发封装，高层操作提供显式对照基准
- **灵活性**：提供范围受控的整数 RMW 显式内存序方法，并保留
  `inner()` 供高级用户使用
- **简洁性**：默认 API 保持常见场景无需显式传入内存序

## 特性

### 🔢 **泛型原子基础类型**
- **整数特例**：`Atomic<i8>`、`Atomic<u8>`、`Atomic<i16>`、`Atomic<u16>`、`Atomic<i32>`、`Atomic<u32>`、`Atomic<i64>`、`Atomic<u64>`、`Atomic<i128>`、`Atomic<u128>`、`Atomic<isize>`、`Atomic<usize>`
- **平台边界**：源码无条件要求 8、16、32、64 位整数原子及指针宽度原子，因为这些后端
  均会编译。原生支持取决于目标平台。`Atomic<i128>` 和 `Atomic<u128>` 使用
  `portable-atomic`，缺少原生 128 位支持时其 fallback 可能使用锁。API 不承诺 lock-free；
  本地检查仅覆盖本机。
- **布尔特例**：`Atomic<bool>`，支持设置、清除、取反、逻辑与/或/异或和条件 CAS
- **浮点特例**：`Atomic<f32>` 和 `Atomic<f64>`，通过 CAS 循环实现算术操作
- **丰富的操作**：自增、自减、加法、减法、乘法、除法、位运算、最大值/最小值
- **函数式更新**：`fetch_update`、`update_and_get`、`try_update`、`try_update_and_get`、`fetch_accumulate`、`accumulate_and_get`
- **const 初始化出口**：`atomic::primitive::AtomicBool`、`AtomicU8`、`AtomicF32` 等具体封装提供 `const fn new`，用于泛型 `Atomic<T>` 不能用于 const 上下文的静态初始化场景

### 🔢 **`AtomicCount` 与 `AtomicSignedCount`**
- **`AtomicCount`**：活跃任务数、进行中请求数、资源使用数等非负计数
- **`AtomicSignedCount`**：差值、余额、积压量、偏移量等有符号计数
- **无环绕语义**：检查式更新，出错时 panic 或返回 `None`，不会发生 wrap
- **归零判断友好**：`inc`、`dec`、`add`、`sub` 返回操作后的新值

### 🔗 **原子引用类型**
- **AtomicRef<T>**：使用 `Arc<T>` 的线程安全原子引用
- **引用更新**：原子交换和 CAS 操作
- **Guard 读取**：`load_guard()` 适用于短生命周期读取，快路径不克隆 `Arc`
- **函数式更新**：用 `fetch_update` / `update_and_get` 原子地转换引用，或用 `try_update` / `try_update_and_get` 条件更新

### 🤝 **共享所有权便利封装**
- **`ArcAtomic<T>`**：`Arc<Atomic<T>>` 的便利 newtype
- **`ArcAtomicRef<T>`**：`Arc<AtomicRef<T>>` 的便利 newtype
- **`ArcAtomicCount` / `ArcAtomicSignedCount`**：计数类型的共享所有权封装
- **共享容器 clone**：克隆 `ArcAtomic*` 值时共享同一个原子容器

### 🎯 **聚焦的公开 API**
- **Atomic<T>**：基础原子值的泛型入口
- **`atomic::primitive::*`**：用于 `const fn new` 场景的具体基础类型封装
- **AtomicRef<T>**：原子的 `Arc<T>` 引用封装
- **显式引用 fork**：`AtomicRef::fork()` 把当前观察到的 `Arc<T>` 放入独立的原子容器
- **`AtomicCount` / `AtomicSignedCount`**：带检查语义、面向状态表达（无静默环绕）
- **`ArcAtomic*` 封装**：不必在每个使用点手写 `Arc<...>` 的共享所有权 API

## 安装

在 `Cargo.toml` 中添加：

```toml
[dependencies]
qubit-atomic = "0.18"
```

## 快速开始

### 指定值类型 `T`

`Atomic<T>` 对基础值类型 `T` 泛型。多数情况下，编译器会根据传给 [`Atomic::new`](https://docs.rs/qubit-atomic/latest/qubit_atomic/struct.Atomic.html#method.new) 的实参推断 `T`，但像 `0` 这样的整型字面量可能在不同位宽之间产生歧义。

此时应显式指定 `T`：在构造函数上使用 [turbofish](https://doc.rust-lang.org/book/appendix-02-operators.html#the-turbofish) 写成 `Atomic::<T>::new(...)`，或为变量添加类型注解：

```rust
use qubit_atomic::Atomic;

let wide: Atomic<u64> = Atomic::new(0);
assert_eq!(wide.load(), 0u64);

let narrow = Atomic::<i16>::new(0);
assert_eq!(narrow.load(), 0i16);
```

### const 初始化

普通代码优先使用 `Atomic<T>`。它是推荐的泛型入口，可以让一个类型覆盖所有基础类型特例，也能保持公开 API 更集中。

稳定 Rust 目前还不能让 `Atomic<T>::new` 在 `const fn` 中调用隐藏 trait 构造函数。需要 `static` 或其他 const 初始化原子值时，使用 `atomic::primitive` 下的具体封装：

```rust
use qubit_atomic::atomic::primitive::{
    AtomicBool,
    AtomicU32,
};

static READY: AtomicBool = AtomicBool::new(false);
static NEXT_ID: AtomicU32 = AtomicU32::new(1);
```

### 示例：并发 `Atomic<i32>`

```rust
use qubit_atomic::Atomic;
use std::sync::Arc;
use std::thread;

fn main() {
    let counter = Arc::new(Atomic::<i32>::new(0));
    let mut handles = vec![];

    // 启动 10 个线程，每个线程递增计数器 1000 次
    for _ in 0..10 {
        let counter = counter.clone();
        let handle = thread::spawn(move || {
            for _ in 0..1000 {
                counter.fetch_inc();
            }
        });
        handles.push(handle);
    }

    // 等待所有线程完成
    for handle in handles {
        handle.join().unwrap();
    }

    // 验证结果
    assert_eq!(counter.load(), 10000);
    println!("最终计数：{}", counter.load());
}
```

### `AtomicCount` 与 `AtomicSignedCount`

纯指标统计使用 `Atomic<T>`。计数值本身属于并发状态（例如活跃任务数或
终止判断）时，使用 `AtomicCount`。

```rust
use qubit_atomic::{
    AtomicCount,
    AtomicSignedCount,
};

fn main() {
    let active_tasks = AtomicCount::zero();

    active_tasks.inc();
    assert!(!active_tasks.is_zero());

    if active_tasks.dec() == 0 {
        println!("所有活跃任务都已完成");
    }

    let backlog_delta = AtomicSignedCount::zero();
    assert_eq!(backlog_delta.add(5), 5);
    assert_eq!(backlog_delta.sub(8), -3);
    assert!(backlog_delta.is_negative());
}
```

### 共享所有权封装

当需要在线程或组件之间共享原子容器本身时，使用 `ArcAtomic*` 封装。
它们的 `clone()` 会克隆外层 `Arc`，因此所有 clone 都观察并修改同一个
原子容器。

```rust
use qubit_atomic::{
    ArcAtomic,
    ArcAtomicCount,
    ArcAtomicRef,
    ArcAtomicSignedCount,
};
use std::sync::Arc;
use std::thread;

fn main() {
    let requests = ArcAtomic::new(0usize);
    let worker_requests = requests.clone();

    let handle = thread::spawn(move || {
        worker_requests.fetch_inc();
    });
    handle.join().expect("worker should finish");

    assert_eq!(requests.load(), 1);
    assert_eq!(requests.strong_count(), 1);

    let active_tasks = ArcAtomicCount::zero();
    let shared_tasks = active_tasks.clone();
    assert_eq!(shared_tasks.inc(), 1);
    assert_eq!(active_tasks.get(), 1);

    let backlog = ArcAtomicSignedCount::zero();
    let shared_backlog = backlog.clone();
    assert_eq!(shared_backlog.sub(3), -3);
    assert_eq!(backlog.get(), -3);

    let config = ArcAtomicRef::from_value(String::from("v1"));
    let same_config = config.clone();
    same_config.store(Arc::new(String::from("v2")));
    assert_eq!(config.load().as_str(), "v2");
}
```

### CAS 循环

```rust
use qubit_atomic::Atomic;

fn increment_even_only(atomic: &Atomic<i32>) -> Result<i32, &'static str> {
    let mut current = atomic.load();
    loop {
        // 只对偶数值进行递增
        if current % 2 != 0 {
            return Err("值为奇数");
        }

        let new = current.checked_add(2).ok_or("increment would overflow")?;
        match atomic.compare_set(current, new) {
            Ok(_) => return Ok(new),
            Err(actual) => current = actual, // 重试
        }
    }
}

fn main() {
    let atomic = Atomic::<i32>::new(10);
    assert_eq!(increment_even_only(&atomic), Ok(12));
    assert_eq!(atomic.load(), 12);

    let odd = Atomic::<i32>::new(11);
    assert_eq!(increment_even_only(&odd), Err("值为奇数"));
    assert_eq!(odd.load(), 11);

    let near_maximum = Atomic::<i32>::new(i32::MAX - 1);
    assert_eq!(increment_even_only(&near_maximum), Err("increment would overflow"));
    assert_eq!(near_maximum.load(), i32::MAX - 1);
}
```

### 函数式更新

```rust
use qubit_atomic::Atomic;

fn main() {
    let atomic = Atomic::<i32>::new(10);

    // 使用函数更新（返回旧值）
    let old_value = atomic.fetch_update(|x| {
        if x < 100 {
            x * 2
        } else {
            x
        }
    });

    assert_eq!(old_value, 10);
    assert_eq!(atomic.load(), 20);
    println!("更新后的值：{}", atomic.load());

    // 更新并返回提交后的新值
    let new_value = atomic.update_and_get(|x| x + 5);
    assert_eq!(new_value, 25);
    assert_eq!(atomic.load(), 25);

    // 条件更新并返回提交后的新值
    let accepted_new = atomic.try_update_and_get(|x| (x < 100).then(|| x.checked_add(5)).flatten());
    assert_eq!(accepted_new, Some(30));
    assert_eq!(atomic.load(), 30);
    let rejected = atomic.try_update_and_get(|x| (x < 30).then(|| x.checked_add(5)).flatten());
    assert_eq!(rejected, None);
    assert_eq!(atomic.load(), 30);
    let maximum = Atomic::<i32>::new(i32::MAX);
    assert_eq!(maximum.try_update_and_get(|x| (x < i32::MAX).then(|| x.checked_add(1)).flatten()), None);
    assert_eq!(maximum.load(), i32::MAX);

    // 累积操作（返回旧值）
    let old_result = atomic.fetch_accumulate(5, |a, b| a + b);
    assert_eq!(old_result, 30);
    assert_eq!(atomic.load(), 35);

    // 累积并返回提交后的新值
    let accumulated = atomic.accumulate_and_get(5, |a, b| a + b);
    assert_eq!(accumulated, 40);
    assert_eq!(atomic.load(), 40);
    println!("累积后的值：{}", atomic.load());
}
```

### 原子引用

```rust
use qubit_atomic::AtomicRef;
use std::sync::Arc;

#[derive(Debug, Clone)]
struct Config {
    timeout: u64,
    max_retries: u32,
}

fn main() {
    let config = Arc::new(Config {
        timeout: 1000,
        max_retries: 3,
    });

    let atomic_config = AtomicRef::new(config);

    // 更新配置
    let new_config = Arc::new(Config {
        timeout: 2000,
        max_retries: 5,
    });

    let old_config = atomic_config.swap(new_config);
    println!("旧配置：{:?}", old_config);
    println!("新配置：{:?}", atomic_config.load());

    // 使用函数更新（返回旧值）
    let old = atomic_config.fetch_update(|current| {
        Arc::new(Config {
            timeout: current.timeout * 2,
            max_retries: current.max_retries + 1,
        })
    });

    println!("更新前的配置：{:?}", old);
    println!("更新后的配置：{:?}", atomic_config.load());

    // 更新并返回提交后的新引用
    let updated = atomic_config.update_and_get(|current| {
        Arc::new(Config {
            timeout: current.timeout + 500,
            max_retries: current.max_retries + 1,
        })
    });
    println!("提交后的配置：{:?}", updated);

    // 短生命周期读取；快路径不会克隆 Arc
    let snapshot = atomic_config.load_guard();
    println!("快照配置：{:?}", snapshot);

    // 条件更新；返回提交后的新引用，拒绝时返回 None
    let accepted = atomic_config.try_update_and_get(|current| {
        (current.timeout < 10_000).then(|| Arc::new(Config {
            timeout: current.timeout + 1000,
            max_retries: current.max_retries,
        }))
    });
    assert!(accepted.is_some());
}
```

### 布尔标志

```rust
use qubit_atomic::Atomic;
use std::sync::Arc;

struct Service {
    running: Arc<Atomic<bool>>,
}

impl Service {
    fn new() -> Self {
        Self {
            running: Arc::new(Atomic::<bool>::new(false)),
        }
    }

    fn start(&self) {
        // 只有当前未运行时才启动
        if self.running.set_if_false(true).is_ok() {
            println!("服务启动成功");
        } else {
            println!("服务已经在运行");
        }
    }

    fn stop(&self) {
        // 只有当前运行时才停止
        if self.running.set_if_true(false).is_ok() {
            println!("服务停止成功");
        } else {
            println!("服务已经停止");
        }
    }

    fn is_running(&self) -> bool {
        self.running.load()
    }
}

fn main() {
    let service = Service::new();

    service.start();
    assert!(service.is_running());

    service.start(); // 重复启动会失败

    service.stop();
    assert!(!service.is_running());

    service.stop(); // 重复停止会失败
}
```

### 浮点数原子操作

```rust
use qubit_atomic::Atomic;
use std::sync::Arc;
use std::thread;

fn main() {
    let sum = Arc::new(Atomic::<f32>::new(0.0));
    let mut handles = vec![];

    // 启动 10 个线程，每个线程累加 100 次
    for _ in 0..10 {
        let sum = sum.clone();
        let handle = thread::spawn(move || {
            for _ in 0..100 {
                sum.fetch_add(0.01);
            }
        });
        handles.push(handle);
    }

    for handle in handles {
        handle.join().unwrap();
    }

    // 注意：由于浮点数精度问题，结果可能不是精确的 10.0
    let result = sum.load();
    println!("累加结果：{:.6}", result);
    println!("误差：{:.6}", (result - 10.0).abs());
}
```

## API 参考

### 通用操作

| 方法 | 描述 | 内存序 |
|-----|------|--------|
| `new(value)` | 创建新的原子值 | - |
| `load()` | 加载当前值 | 基础值 atomic：Acquire；`AtomicRef<T>`：ArcSwap 默认策略 |
| `store(value)` | 存储新值 | 基础值 atomic：Release；`AtomicRef<T>`：ArcSwap 默认策略 |
| `swap(value)` | 交换值，返回旧值 | 基础值 atomic：AcqRel；`AtomicRef<T>`：ArcSwap 默认策略 |
| `compare_set(current, new)` | CAS 操作，显式返回成功或失败 | 整数和布尔基础值：AcqRel/Acquire；浮点基础值：成功 AcqRel、失败 Acquire；`AtomicRef<T>`：ArcSwap 默认策略 |
| `compare_and_exchange(current, new)` | CAS 操作，返回观察值 | 整数和布尔基础值：AcqRel/Acquire；浮点基础值：成功 AcqRel、失败 Acquire；`AtomicRef<T>`：ArcSwap 默认策略 |
| `fetch_update(f)` | 函数式更新，返回旧值 | 整数和布尔基础值：AcqRel/Acquire；浮点基础值：成功 AcqRel、失败 Acquire；`AtomicRef<T>`：ArcSwap 默认策略 |
| `update_and_get(f)` | 函数式更新，返回新值 | 整数和布尔基础值：AcqRel/Acquire；浮点基础值：成功 AcqRel、失败 Acquire；`AtomicRef<T>`：ArcSwap 默认策略 |
| `try_update(f)` | 条件函数式更新，返回 `Option<旧值>` | 整数和布尔基础值：AcqRel/Acquire；浮点基础值：成功 AcqRel、失败 Acquire；`AtomicRef<T>`：ArcSwap 默认策略 |
| `try_update_and_get(f)` | 条件函数式更新，返回 `Option<新值>` | 整数和布尔基础值：AcqRel/Acquire；浮点基础值：成功 AcqRel、失败 Acquire；`AtomicRef<T>`：ArcSwap 默认策略 |
| `inner()` | 访问底层后端类型 | - |

### 基础值 weak CAS 操作

这些方法适用于基础值类型的 `Atomic<T>` 特例。`AtomicRef<T>` 不提供这些方法；
它只暴露强指针 CAS。

| 方法 | 描述 | 内存序 |
|-----|------|--------|
| `compare_set_weak(current, new)` | 弱 CAS，显式返回成功或失败 | AcqRel/Acquire |
| `compare_and_exchange_weak(current, new)` | 弱 CAS，返回 `Ok(观察值)` 或 `Err(实际值)` | AcqRel/Acquire |

### 整数操作

| 方法 | 描述 | 内存序 |
|-----|------|--------|
| `fetch_inc()` | 后增，返回旧值 | Relaxed |
| `fetch_dec()` | 后减，返回旧值 | Relaxed |
| `fetch_add(delta)` | 后加，返回旧值 | Relaxed |
| `fetch_sub(delta)` | 后减，返回旧值 | Relaxed |
| `fetch_inc_with_ordering(ordering)` | 后增，返回旧值 | 调用方指定 |
| `fetch_dec_with_ordering(ordering)` | 后减，返回旧值 | 调用方指定 |
| `fetch_add_with_ordering(delta, ordering)` | 后加，返回旧值 | 调用方指定 |
| `fetch_sub_with_ordering(delta, ordering)` | 后减，返回旧值 | 调用方指定 |
| `fetch_mul(factor)` | 后乘，返回旧值 | 成功 AcqRel、失败 Acquire（CAS 循环） |
| `fetch_div(divisor)` | 后除，返回旧值 | 成功 AcqRel、失败 Acquire（CAS 循环） |
| `fetch_and(value)` | 按位与，返回旧值 | AcqRel |
| `fetch_or(value)` | 按位或，返回旧值 | AcqRel |
| `fetch_xor(value)` | 按位异或，返回旧值 | AcqRel |
| `fetch_not()` | 按位取反，返回旧值 | AcqRel |
| `fetch_max(value)` | 原子取最大值，返回旧值 | AcqRel |
| `fetch_min(value)` | 原子取最小值，返回旧值 | AcqRel |
| `fetch_update(f)` | 函数式更新，返回旧值 | AcqRel/Acquire |
| `update_and_get(f)` | 函数式更新，返回新值 | AcqRel/Acquire |
| `try_update(f)` | 条件函数式更新，返回 `Option<旧值>` | AcqRel/Acquire |
| `try_update_and_get(f)` | 条件函数式更新，返回 `Option<新值>` | AcqRel/Acquire |
| `fetch_accumulate(x, f)` | 累积，返回旧值 | AcqRel/Acquire |
| `accumulate_and_get(x, f)` | 累积，返回新值 | AcqRel/Acquire |

基础整数 `fetch_add`、`fetch_sub`、`fetch_inc`、`fetch_dec` 和 `fetch_mul` 会在类型边界环绕。`fetch_div` 使用 wrapping division，因此有符号 `MIN / -1` 会环绕为 `MIN`；整数除以零仍会 panic。整数累积方法采用调用方闭包选择的算术。用户累积闭包类型为 `FnMut(T, T) -> T`，必须返回待写入的候选值；返回旧值仍会尝试写入相同值。闭包可自行选择 checked、saturating 或 wrapping 算术，原子封装不会强制 checked 行为。若 checked 算术溢出时需要返回 `None` 并跳过写入，请使用 `try_update` 或 `try_update_and_get`。`_with_ordering` 变体仅用于整数读-改-写计数加减操作，适合计数值同时作为同步信号的场景。

### `AtomicCount` / `AtomicSignedCount` 的方法

| 方法 | `AtomicCount` | `AtomicSignedCount` | 内存序 | 描述 |
|-----|-----------------|-----------------------|--------|------|
| `new(value)` | `usize` | `isize` | - | 创建实例 |
| `zero()` | 支持 | 支持 | - | 创建零值实例 |
| `get()` | `usize` | `isize` | Acquire | 读取当前值 |
| `is_zero()` | 支持 | 支持 | Acquire | 判断值是否为零 |
| `is_positive()` | 支持 | 支持 | Acquire | 判断值是否为正 |
| `is_negative()` | 不支持 | 支持 | Acquire | 判断值是否为负 |
| `inc()` | `usize::MAX` 时 panic | `isize::MAX` 时 panic | AcqRel/Acquire | 加一，返回新值 |
| `dec()` | 零值时下溢 panic | `isize::MIN` 时 panic | AcqRel/Acquire | 减一，返回新值 |
| `add(delta)` | 溢出 panic | 溢出/下溢 panic | AcqRel/Acquire | 加 delta，返回新值 |
| `sub(delta)` | 下溢 panic | 溢出/下溢 panic | AcqRel/Acquire | 减 delta，返回新值 |
| `try_add(delta)` | 溢出返回 `None` | 溢出/下溢返回 `None` | AcqRel/Acquire | 检查式加法 |
| `try_dec()` | 零值返回 `None` | 不支持 | AcqRel/Acquire（仅 `AtomicCount`） | 检查式减一 |
| `try_sub(delta)` | 下溢返回 `None` | 溢出/下溢返回 `None` | AcqRel/Acquire | 检查式减法 |

`AtomicCount` 在 `usize::MAX` 拒绝递增，在当前值为零时拒绝减一，且仅在减数大于当前值时
拒绝减法（零减零成功）；`AtomicSignedCount` 在 `isize::MAX` 以上或 `isize::MIN` 以下拒绝更新。
检查式算术会在当前候选对应的 CAS 前拒绝，因此该轮跳过 CAS。例如，`try_sub(2)` 直接观察到
1 时会拒绝，且该轮不执行 CAS。同一次调用此前也可能已执行失败的 CAS 并刷新观察值：它先
观察到 2，另一调用将计数改为 1 后首次 CAS 失败；下一轮观察到 1 并拒绝下溢，不再执行 CAS。返回 `None` 或因越界 panic 表示本次调用
未提交写入；其他线程仍可并发写入。相对地，基础值 `try_update` 等方法可因用户闭包拒绝而返回
`None`。

### 共享所有权封装的方法

`ArcAtomic*` 封装会解引用到底层原子容器，因此可以直接在封装值上调用
`load`、`fetch_inc`、`store`、`inc`、`sub` 等操作。

| 方法 | 适用类型 | 描述 |
|-----|----------|------|
| `new(value)` | `ArcAtomic<T>`、`ArcAtomicCount`、`ArcAtomicSignedCount` | 从初始值创建共享封装 |
| `new(Arc<T>)` | `ArcAtomicRef<T>` | 从已有 `Arc<T>` 创建共享原子引用 |
| `from_value(value)` | `ArcAtomicRef<T>` | 从自有值创建共享原子引用 |
| `from_atomic(...)` | `ArcAtomic<T>` | 封装已有 `Atomic<T>` |
| `from_atomic_ref(...)` | `ArcAtomicRef<T>` | 封装已有 `AtomicRef<T>` |
| `from_count(...)` | `ArcAtomicCount`、`ArcAtomicSignedCount` | 封装已有计数容器 |
| `from_arc(arc)` | 所有 `ArcAtomic*` 封装 | 封装已有 `Arc<...>` 容器 |
| `as_arc()` | 所有 `ArcAtomic*` 封装 | 借用底层 `Arc<...>` |
| `into_arc()` | 所有 `ArcAtomic*` 封装 | 消耗封装并返回底层 `Arc<...>` |
| `strong_count()` | 所有 `ArcAtomic*` 封装 | 返回 `Arc` 强引用数量 |

### 布尔操作

| 方法 | 描述 | 内存序 |
|-----|------|--------|
| `fetch_set()` | 设置为 true，返回旧值 | AcqRel |
| `fetch_clear()` | 设置为 false，返回旧值 | AcqRel |
| `fetch_not()` | 取反，返回旧值 | AcqRel |
| `fetch_and(value)` | 逻辑与，返回旧值 | AcqRel |
| `fetch_or(value)` | 逻辑或，返回旧值 | AcqRel |
| `fetch_xor(value)` | 逻辑异或，返回旧值 | AcqRel |
| `set_if_false(new)` | 如果为 false 则 CAS | AcqRel/Acquire |
| `set_if_true(new)` | 如果为 true 则 CAS | AcqRel/Acquire |

### 浮点数操作

| 方法 | 描述 | 内存序 |
|-----|------|--------|
| `fetch_add(delta)` | 原子加法，返回旧值 | 成功 AcqRel、失败 Acquire（CAS 循环） |
| `fetch_sub(delta)` | 原子减法，返回旧值 | 成功 AcqRel、失败 Acquire（CAS 循环） |
| `fetch_mul(factor)` | 原子乘法，返回旧值 | 成功 AcqRel、失败 Acquire（CAS 循环） |
| `fetch_div(divisor)` | 原子除法，返回旧值 | 成功 AcqRel、失败 Acquire（CAS 循环） |
| `fetch_update(f)` | 函数式更新，返回旧值 | AcqRel/Acquire |
| `update_and_get(f)` | 函数式更新，返回新值 | AcqRel/Acquire |
| `try_update(f)` | 条件函数式更新，返回 `Option<旧值>` | AcqRel/Acquire |
| `try_update_and_get(f)` | 条件函数式更新，返回 `Option<新值>` | AcqRel/Acquire |

对于 `Atomic<f32>` 和 `Atomic<f64>`，强 CAS（`compare_set`、`compare_and_exchange`）比较 IEEE-754 原始位：`+0.0` 与 `-0.0` 不同，NaN 仅在位模式（包括 payload）一致时匹配。整数和布尔值的强 CAS 使用值相等比较。弱 CAS 通过 `Ok` 和 `Err` 定义成功与失败；即使观察到的浮点位与预期匹配，也可能虚假地返回 `Err`。需要明确成功状态时优先使用返回 `Result` 的 `compare_set`。

对于 `try_add`、`try_sub` 和 `try_dec` 等公开 checked counter 操作，`None` 表示本次调用没有写入。拒绝会跳过该轮 CAS，但此前可能已经发生失败的 CAS；其他线程仍可能并发写入。

## 内存序策略

下表中的内存序只描述基础值 `Atomic<T>`、`AtomicCount` 与 `AtomicSignedCount` 操作。
`AtomicRef<T>` 的同步由 `arc-swap` 默认策略提供，不能从这些表格推断它的精确内存序。具体内存序和指令委托给后端，不属于本 crate API 保证。引用读取返回一致的快照，
但不保证是全局最新值。

`AtomicRef<T>` 按 `Arc` 指针身份比较，而不是比较 `T` 内的值。`compare_set` 失败会消耗候选 `Arc`；如果它是最后一个引用，析构会在返回 `Err(actual)` 前运行，析构 panic 会使本次尝试未提交且无法返回失败结果。`compare_and_exchange` 返回观察值：成功时是旧存储 `Arc`，失败时是观察到的当前 `Arc`。无论结果如何都会消耗候选；CAS 不匹配时会先释放候选再返回观察值，因此若候选是最后一个引用，其析构可能先 panic，本次尝试仍未提交。`store` 可能在发布新值后析构被替换的值，因此析构 panic 可能发生在提交之后。`swap` 将被替换的 `Arc` 返回给调用方，由调用方持有并决定何时析构；`swap` 本身不会析构这个返回引用。

条件 `AtomicRef<T>` 更新回调拒绝某次迭代时，该轮跳过 CAS，通常返回 `None`。拒绝路径可能在返回前释放快照的最后一个所有者，析构函数可能 panic。例如，回调可以通过另一操作发布 B 后再拒绝；此前发布的写入不会被撤销。对于函数式更新，`fetch_update` 返回旧观察 `Arc`，因此不会析构它；`update_and_get` 克隆并返回新 `Arc`，提交后可能析构被替换的旧快照。`try_update` 成功时返回 `Some(old)`，把旧快照交给调用方；`try_update_and_get` 返回新快照的克隆，提交后可能析构旧快照。因此，两个返回新值的方法可能在成功提交后因未返回的旧快照析构而 panic。CAS 失败时，旧快照或候选可能在再次调用闭包前释放；其析构 panic 会中断重试。更新回调先计算候选再尝试 CAS；回调 panic 表示本次尝试尚未提交，竞争可能导致回调重试。其他写入和回调副作用不会回滚。返回的 `Arc` 和 guard 会在各自所有权或 guard 生命周期内保持快照有效。

`AtomicRef<T>` 按 `Arc` 指针身份比较。例如，调用方保留对 A 的快照，而存储引用经历
A → B → A 并重新安装同一个 `Arc` A；此时使用旧 A 快照的 CAS 仍可能成功，因为指针匹配，
尽管期间发生过更新。保留该 `Arc` 会避免其分配被复用，但指针身份不记录历史，也不比较
`T` 内部可变数据。若必须检测中间状态变化，应为每个状态版本分配新的快照，或单独设计
单调递增的版本协议。这里描述语义边界，不意味着下游已经发生误用。

`AtomicRef<T>` 函数式更新中，回调执行与捕获值析构发生在不同时间。回调按值持有，退出时会析构其捕获值；成功 CAS 后捕获值析构 panic 不会回滚已提交的更新。拒绝会跳过本轮 CAS，通常返回 `None`；返回前析构最后一个被拒绝快照的所有者可能 panic，但此前发布的写入仍然有效。

| 操作类型 | 默认内存序 | 原因 |
|---------|-----------|------|
| **纯读操作** (`load()`) | `Acquire` | 仅当读取观察到 release store 或其 release sequence 时建立同步；不保证读到全局最新值 |
| **纯写操作** (`store()`) | `Release` | 向观察到该 store 或其 release sequence 的 acquire 操作发布先前写入 |
| **读-改-写操作** (`swap()`、CAS) | `AcqRel` | 读侧仅在读取自 release 或其 release sequence 时建立同步；成功写侧发布先前写入。Acquire 失败 CAS 仅关联实际观察值 |
| **整数 `Atomic<T>` 计数加减操作** (`fetch_inc()`、`fetch_dec()`、`fetch_add()`、`fetch_sub()`) | `Relaxed` | 纯指标场景，无需同步其他数据 |
| **显式内存序整数计数加减** (`fetch_*_with_ordering`) | 调用方指定 | 计数值作为状态信号时需要显式同步语义 |
| **整数 CAS 算术和更新** (`fetch_mul()`、`fetch_div()` 及更新、累积方法) | 成功 `AcqRel` / 失败 `Acquire` | CAS 重试语义 |
| **浮点算术和更新** | 成功 `AcqRel` / 失败 `Acquire` | CAS 重试语义 |
| **`AtomicCount` / `AtomicSignedCount`** (`inc()`、`dec()`) | 初始观察和失败 CAS 为 `Acquire`；成功 CAS 为 `AcqRel` | 值作为并发状态信号；拒绝轮跳过 CAS，此前的轮次可能已执行失败 CAS |
| **位运算操作** (`fetch_and()`、`fetch_or()`) | `AcqRel` | 通常用于标志位同步 |
| **最大/最小值操作** (`fetch_max()`、`fetch_min()`) | `AcqRel` | 常与阈值判断配合使用 |

### 高级用法：显式内存序与底层访问

当整数计数加减需要同步语义时，优先使用 ordered 变体，再考虑访问
`inner()`：

```rust
use std::sync::atomic::Ordering;
use qubit_atomic::Atomic;

let atomic = Atomic::<i32>::new(0);

// 常见场景：使用封装提供的默认值
let value = atomic.load();

// 状态信号计数：保留 wrapper，同时显式选择内存序
atomic.fetch_add_with_ordering(1, Ordering::AcqRel);

// 最底层逃生口：直接访问后端原子类型
let value = atomic.inner().load(Ordering::Relaxed);
atomic.inner().store(42, Ordering::Release);
```

## 与 JDK 对比

| 特性 | JDK | Qubit Atomic | 说明 |
|-----|-----|---------------|------|
| **基础类型** | 3 种类型 | `Atomic<T>` 特例；`atomic::primitive::*` 用于 const 初始化 | Rust 覆盖更多整数、浮点、布尔与计数场景 |
| **内存序** | 隐式（volatile 语义） | 默认值 + 显式内存序整数 RMW + `inner()` 可选 | Rust 更灵活 |
| **弱 CAS** | `weakCompareAndSet` | 基础值类型 `Atomic<T>` 的 `compare_set_weak` | 等价 |
| **引用类型** | `AtomicReference<V>` | `AtomicRef<T>` | Rust 使用 `Arc<T>` |
| **`AtomicCount` / `AtomicSignedCount`** | 手动组合 | `AtomicCount`、`AtomicSignedCount` | 状态跟踪用的非负 / 有符号计数 |
| **共享所有权** | 通常使用对象引用 | `ArcAtomic<T>`、`ArcAtomicRef<T>`、`ArcAtomicCount`、`ArcAtomicSignedCount` | 共享原子容器的便利封装 |
| **可空性** | 允许 `null` | `AtomicRef<T>` 不提供 | 需要原子可空引用时使用 `arc_swap::ArcSwapOption<T>` 或其他同步类型 |
| **位运算** | 部分支持 | 完整支持 | Rust 更强大 |
| **最大/最小值** | Java 9+ 支持 | 支持 | 等价 |
| **API 数量** | 约 20 个方法/类型 | 约 29 个方法/类型 | Rust 提供更多便利方法 |

## 性能考虑

### 轻量的基础类型转发

基础类型封装使用 `#[repr(transparent)]` 和 `#[inline]`。在优化构建中，简单转发方法
旨在编译为对应的底层原子操作：

```rust
use qubit_atomic::Atomic;
use std::sync::atomic::Ordering;

// 我们的封装
let atomic = Atomic::<i32>::new(0);
let value = atomic.load();

// 等价的底层操作
let atomic = std::sync::atomic::AtomicI32::new(0);
let value = atomic.load(Ordering::Acquire);
```

这个范围不包括本身就有额外工作的操作：浮点与 checked count 更新使用 CAS 重试循环，
`AtomicRef<T>` 则保留 `ArcSwap` 的引用计数、回收和重试成本。应在目标工作负载上测量，
而不是预设机器码完全相同。

### 何时使用 `inner()`

当默认内存序和操作语义满足需要时，使用默认 API。仅在以下情况使用 `inner()`：
- 聚焦的 wrapper API 没有暴露所需内存序
- 经测量确认的热点可从另一种合法内存序中获益
- 底层算法需要精确控制后端
- 与直接使用标准库或 `portable-atomic` 后端类型的代码互操作

Criterion 基准会把代表性的 wrapper 操作与等价的 `std`、`arc-swap` 基线对比；结果仍然
取决于目标平台和实际工作负载。

## 依赖项

运行时依赖保持很少：

- `arc-swap` 用于实现 `AtomicRef<T>`。
- `portable-atomic` 为 `Atomic<i128>` 和 `Atomic<u128>` 提供稳定后端；其 lock-free
  保证和 fallback 策略取决于编译目标。

## 测试

当前 workspace 未定义 Cargo feature，因此 `--all-features` 与
`--no-default-features` 不会选择不同的功能集合。

```bash
# 先运行共享的锁定 feature 矩阵
./.infra/bin/locked-feature-matrix.sh run-all

# 再运行项目检查
./.infra/bin/ci-check.sh

# 测试核心 API 和引用封装
cargo test -p qubit-atomic

# 测试 Loom 并发模型
cargo test -p qubit-atomic-loom

# 测试两个包（以及 workspace 中其他成员）
cargo test --workspace

# 运行项目 CI 检查
./.infra/bin/ci-check.sh

# 检查代码覆盖率
./.infra/bin/coverage.sh
```

## 许可证

Copyright (c) 2025 - 2026. Haixing Hu. All rights reserved.

本项目基于 Apache License 2.0 授权。完整许可证文本请参阅
[LICENSE](LICENSE)。

## 贡献

欢迎贡献。请遵循 Rust API 指南并及时更新公共 API 文档与测试。提交 Pull Request 前，
先运行 `./.infra/bin/locked-feature-matrix.sh run-all`，再运行 `./.infra/bin/ci-check.sh`。

## 作者

**Haixing Hu** - *Qubit Co. Ltd.*

仓库地址：[https://github.com/qubit-ltd/rs-atomic](https://github.com/qubit-ltd/rs-atomic)
