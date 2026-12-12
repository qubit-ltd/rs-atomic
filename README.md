# Qubit Atomic

[![Rust CI](https://github.com/qubit-ltd/rs-atomic/actions/workflows/ci.yml/badge.svg)](https://github.com/qubit-ltd/rs-atomic/actions/workflows/ci.yml)
[![Coverage](https://img.shields.io/endpoint?url=https://qubit-ltd.github.io/rs-atomic/coverage-badge.json)](https://qubit-ltd.github.io/rs-atomic/coverage/)
[![Crates.io](https://img.shields.io/crates/v/qubit-atomic.svg?color=blue)](https://crates.io/crates/qubit-atomic)
[![Rust](https://img.shields.io/badge/rust-1.100.1+-blue.svg?logo=rust)](https://www.rust-lang.org)
[![License](https://img.shields.io/badge/license-Apache%202.0-blue.svg)](LICENSE)
[![中文文档](https://img.shields.io/badge/文档-中文版-blue.svg)](README.zh_CN.md)

Qubit Atomic provides familiar atomic values, checked state counters, and replaceable `Arc` snapshots for Rust applications that coordinate threads. It makes common operations concise while keeping the observed value, committed value, memory ordering, and retry behavior visible when those details matter.

## A bounded identifier allocator

Suppose several request handlers allocate IDs from one in-process range. A plain read followed by a write can let concurrent handlers choose the same starting point. A wrapping integer can eventually reuse IDs. A single bounded atomic update reserves the whole range or leaves the counter unchanged:

```rust
use qubit_atomic::Atomic;

fn main() {
    let next = Atomic::new(1_u64);
    assert_eq!(next.relaxed().try_fetch_add_up_to(3, 5), Ok(1));
    assert_eq!(next.relaxed().try_fetch_add_up_to(2, 5), Err(4));
    assert_eq!(next.load_relaxed(), 4);
}
```

The first call reserves `[1, 4)`. The second is rejected because it would exceed the exclusive limit `5`; the stored value remains `4`. The application can reduce the requested batch or report exhaustion. This only coordinates callers sharing this atomic in one process. It does not guarantee uniqueness across processes or after restart; persist allocation state or use a system designed for that scope when needed.

## Install

```toml
[dependencies]
qubit-atomic = "^0.19"
```

The minimum supported Rust version is 1.100.1.

## Choose the value type

- `Atomic<T>` is the general choice for primitive values, flags, arithmetic, and explicit compare-and-exchange.
- `AtomicCount` and `AtomicSignedCount` model state counts where overflow or underflow must be rejected and successful methods return the new value.
- `AtomicRef<T>` publishes immutable `Arc<T>` snapshots and supports short-lived guards and pointer-identity replacement.

Use `Arc::clone` around an atomic to share one container between threads. Loading or cloning the value stored inside it is a separate operation. Concrete wrappers under `atomic::primitive` provide `const_new` and `std` accessors when a static initializer or direct standard atomic interoperability is required and available on the target.

## Memory ordering and boundaries

Default loads use Acquire, stores use Release, and read-modify-write operations use AcqRel with Acquire failure ordering. Since 0.19, integer `fetch_inc`, `fetch_dec`, `fetch_add`, and `fetch_sub` also default to AcqRel. If those four operations are independent metrics and need the earlier Relaxed behavior, call them through `.relaxed()`. Choose ordering from the synchronization protocol, not from method-name intuition. The API does not imply every operation is lock-free on every target: in particular, 128-bit backend behavior depends on the compilation target. No performance figures or universal lock-free guarantee are claimed here.

## Learn more

- [English user guide](doc/user_guide.md) · [中文使用手册](doc/user_guide.zh_CN.md)
- [API documentation](https://docs.rs/qubit-atomic)
- [中文 README](README.zh_CN.md)

## Testing

This workspace currently defines no Cargo features, so `--all-features` and `--no-default-features` do not select different functionality.

```bash
cargo test -p qubit-atomic
cargo test -p qubit-atomic-loom
cargo test --workspace
./.infra/bin/ci-check.sh
./.infra/bin/coverage.sh
```

## License

Copyright (c) 2025 - 2026. Haixing Hu. All rights reserved.

Licensed under the Apache License, Version 2.0. See [LICENSE](LICENSE) for the full license text.

## Contributing

Contributions are welcome. Please follow the Rust API guidelines, keep public API documentation and tests current, and run `./.infra/bin/align-ci.sh` to format code and `./.infra/bin/ci-check.sh` to satisfy CI requirements before submitting a pull request.

## Author

**Haixing Hu** - *Qubit Co. Ltd.*

Repository: [https://github.com/qubit-ltd/rs-atomic](https://github.com/qubit-ltd/rs-atomic)
