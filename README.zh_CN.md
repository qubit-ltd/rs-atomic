# Qubit Atomic

[![Rust CI](https://github.com/qubit-ltd/rs-atomic/actions/workflows/ci.yml/badge.svg)](https://github.com/qubit-ltd/rs-atomic/actions/workflows/ci.yml)
[![Coverage](https://img.shields.io/endpoint?url=https://qubit-ltd.github.io/rs-atomic/coverage-badge.json)](https://qubit-ltd.github.io/rs-atomic/coverage/)
[![Crates.io](https://img.shields.io/crates/v/qubit-atomic.svg?color=blue)](https://crates.io/crates/qubit-atomic)
[![Rust](https://img.shields.io/badge/rust-1.100.1+-blue.svg?logo=rust)](https://www.rust-lang.org)
[![License](https://img.shields.io/badge/license-Apache%202.0-blue.svg)](LICENSE)
[![English Document](https://img.shields.io/badge/Document-English-blue.svg)](README.md)

Qubit Atomic 为 Rust 程序提供原子值、带边界检查的状态计数器，以及可替换的 `Arc` 快照。它让常见并发操作更直接；需要关注并发语义时，也能明确看到观察值、提交值、内存序和重试行为。

## 场景：有界分配编号

假设多个请求处理线程要从同一段进程内编号空间领取 ID。先读取再写回会让并发请求拿到相同起点；整数环绕后也可能再次使用旧编号。一次有界原子更新可以完整预留一段范围，或者保持原值不动：

```rust
use qubit_atomic::Atomic;

fn main() {
    let next = Atomic::new(1_u64);
    assert_eq!(next.relaxed().try_fetch_add_up_to(3, 5), Ok(1));
    assert_eq!(next.relaxed().try_fetch_add_up_to(2, 5), Err(4));
    assert_eq!(next.load_relaxed(), 4);
}
```

第一次调用预留 `[1, 4)`。第二次会越过不包含在范围内的上界 `5`，因此被拒绝，计数器仍为 `4`。应用可以缩小批量后重试，也可以报告编号耗尽。这只在共享同一个进程内原子值的调用者之间协调，不保证跨进程或重启后的唯一性；这类需求应持久化分配状态，或交给适合该范围的系统。

## 安装

```toml
[dependencies]
qubit-atomic = "^0.19"
```

最低支持 Rust 版本为 1.100.1。

## 如何选择类型

- 基础值、布尔标志、算术和显式比较交换，通常使用 `Atomic<T>`。
- 计数表示需要拒绝溢出或下溢的状态时，选 `AtomicCount` 或 `AtomicSignedCount`；成功方法返回更新后的新值。
- 需要发布不可变 `Arc<T>` 快照、短期 guard 或按指针身份替换时，使用 `AtomicRef<T>`。

需要让多个线程共享同一个容器时，用 `Arc::clone` 包住原子对象。克隆容器与读取容器中的值是两件事。`atomic::primitive` 下的具体包装类型提供 `const_new` 和标准库原子访问器，适用于静态初始化或目标平台支持的标准原子互操作。

## 内存序与适用边界

默认 load 使用 Acquire，store 使用 Release，读改写操作使用 AcqRel，失败读取使用 Acquire。自 0.19 起，整数 `fetch_inc`、`fetch_dec`、`fetch_add`、`fetch_sub` 的默认顺序也改为 AcqRel。若它们只是彼此独立的指标，且要保持旧版 Relaxed 行为，可通过 `.relaxed()` 调用。内存序应根据同步协议选择，不能只凭方法名称判断。API 不保证所有目标上的所有操作都是无锁的；特别是 128 位后端取决于编译目标。本文不作未经测量的性能数字或通用无锁承诺。

## 延伸阅读

- [中文使用手册](doc/user_guide.zh_CN.md) · [English user guide](doc/user_guide.md)
- [API 文档](https://docs.rs/qubit-atomic)
- [English README](README.md)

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
