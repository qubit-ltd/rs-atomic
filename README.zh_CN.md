# Qubit Atomic

[![Rust CI](https://github.com/qubit-ltd/rs-atomic/actions/workflows/ci.yml/badge.svg)](https://github.com/qubit-ltd/rs-atomic/actions/workflows/ci.yml)
[![Coverage](https://img.shields.io/endpoint?url=https://qubit-ltd.github.io/rs-atomic/coverage-badge.json)](https://qubit-ltd.github.io/rs-atomic/coverage/)
[![Crates.io](https://img.shields.io/crates/v/qubit-atomic.svg?color=blue)](https://crates.io/crates/qubit-atomic)
[![Rust](https://img.shields.io/badge/rust-1.100.1+-blue.svg?logo=rust)](https://www.rust-lang.org)
[![License](https://img.shields.io/badge/license-Apache%202.0-blue.svg)](LICENSE)
[![English Document](https://img.shields.io/badge/Document-English-blue.svg)](README.md)

Qubit Atomic 为 Rust 服务提供带默认内存序的原子操作。用一个调用就能检查并更新整数边界，取得更新前或更新后的值，或为并发读者发布一份完整的配置。需要控制同步行为时，可以显式选择内存序。

## 场景：为工作线程批量分配编号

多个线程从同一个原子值领取编号。一次有界加法同时检查剩余额度和预留区间，两个线程成功时会拿到不同的起点。下面的练习用小范围展示成功和拒绝。

```rust
use qubit_atomic::Atomic;

fn main() {
    let next_id = Atomic::new(1_u64);

    assert_eq!(next_id.relaxed().try_fetch_add_up_to(3, 5), Ok(1));
    assert_eq!(next_id.relaxed().try_fetch_add_up_to(2, 5), Err(4));
    assert_eq!(next_id.load_relaxed(), 4);
}
```

第一次返回旧值 `1`，分配区间为 `1..4`。第二次需要把游标从 `4` 推到 `6`，超过上界 `5`，所以返回 `Err(4)`。调用方可以缩小批量或报告编号耗尽。这里的编号只在共享该游标的进程内协调。

## 安装

```toml
[dependencies]
qubit-atomic = "0.19"
```

最低 Rust 版本为 1.100.1。

进程内共享的布尔标志可以用生产标量的静态构造器，并为发布操作选择内存序：

```rust
use qubit_atomic::atomic::primitive::AtomicBool;
use qubit_atomic::RmwOrder;

static READY: AtomicBool = AtomicBool::const_new(false);

fn publish_ready() -> bool {
    READY.rmw(RmwOrder::Release).fetch_or(true)
}

fn clear_ready() -> bool {
    READY.fetch_clear() // 默认 AcqRel；返回清除前的值
}
```

标量默认以 Acquire 读取、Release 写入、AcqRel 执行读改写。只有在值本身需要
原子性、但不承担数据发布职责时，才使用 `relaxed()`。详细顺序表见
[使用手册](doc/user_guide.zh_CN.md)，Loom 模型包见 [模型包指南](loom/README.zh_CN.md)。

## 如何选择类型

| 任务 | 类型 |
| --- | --- |
| 记录指标、分配编号或协调单个标志 | `Atomic<T>`，支持整数、布尔和浮点数 |
| 记录活跃任务数或可正可负的差值 | `AtomicCount` / `AtomicSignedCount`，提供检查式更新并返回新计数 |
| 热更新配置或路由表 | `AtomicRef<T>`，一次发布或读取整份 `Arc<T>` 快照 |

使用标准库的 `Arc` 共享容器。若服务状态结构体已经由 `Arc` 持有，原子字段可以直接放在结构体中。

## 内存序与适用边界

标量默认以 `Acquire` 读、`Release` 写、`AcqRel` 执行读改写。上面的游标只负责发号，因此使用 `relaxed()`。当多个字段必须一起生效时，可以用一份不可变快照表示它们，或由应用用锁维护约束。128 位原子的后端随目标平台变化，回退实现可能使用锁。

## 延伸阅读

- [中文使用手册](doc/user_guide.zh_CN.md)涵盖并发接入、各组 API 的用法、配置发布和排障。
- [API 文档](https://docs.rs/qubit-atomic)
- [Loom 模型指南](https://github.com/qubit-ltd/rs-atomic/blob/main/loom/README.zh_CN.md)，介绍并发模型检查。模型包维护在仓库中，不随生产 crate 的归档发布。

## 测试

当前 workspace 未定义 Cargo feature，因此 `--all-features` 与 `--no-default-features` 不会选择不同功能。

```bash
cargo test -p qubit-atomic
cargo test -p qubit-atomic-loom
cargo test --workspace
./.infra/bin/ci-check.sh
./.infra/bin/coverage.sh
```

## 许可证

Copyright (c) 2025 - 2026. Haixing Hu. All rights reserved.

本项目基于 Apache License 2.0 授权。完整许可证文本请参阅 [LICENSE](LICENSE)。

## 贡献

欢迎贡献。请遵循 Rust API 指南，及时更新公共 API 文档与测试；提交 Pull Request 前，请运行 `./.infra/bin/align-ci.sh` 格式化代码，并运行 `./.infra/bin/ci-check.sh` 检查 CI 要求。

## 作者

**Haixing Hu** - *Qubit Co. Ltd.*

仓库地址：[https://github.com/qubit-ltd/rs-atomic](https://github.com/qubit-ltd/rs-atomic)
