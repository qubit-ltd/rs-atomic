# Qubit Atomic

[![Rust CI](https://github.com/qubit-ltd/rs-atomic/actions/workflows/ci.yml/badge.svg)](https://github.com/qubit-ltd/rs-atomic/actions/workflows/ci.yml)
[![Coverage](https://img.shields.io/endpoint?url=https://qubit-ltd.github.io/rs-atomic/coverage-badge.json)](https://qubit-ltd.github.io/rs-atomic/coverage/)
[![Crates.io](https://img.shields.io/crates/v/qubit-atomic.svg?color=blue)](https://crates.io/crates/qubit-atomic)
[![Rust](https://img.shields.io/badge/rust-1.100.1+-blue.svg?logo=rust)](https://www.rust-lang.org)
[![License](https://img.shields.io/badge/license-Apache%202.0-blue.svg)](LICENSE)
[![中文文档](https://img.shields.io/badge/文档-中文版-blue.svg)](README.zh_CN.md)

Qubit Atomic gives Rust services atomic operations with default memory orderings. A single call can check a numeric bound and commit the update, return the previous or committed value, or publish a complete configuration snapshot. Set the ordering explicitly when the operation participates in a synchronization protocol.

## A bounded identifier allocator

Workers reserve batches from one shared cursor. A bounded atomic addition checks capacity and reserves the range in the same operation, so successful calls get distinct starting points. This small example shows both outcomes.

```rust
use qubit_atomic::Atomic;

fn main() {
    let next_id = Atomic::new(1_u64);

    assert_eq!(next_id.relaxed().try_fetch_add_up_to(3, 5), Ok(1));
    assert_eq!(next_id.relaxed().try_fetch_add_up_to(2, 5), Err(4));
    assert_eq!(next_id.load_relaxed(), 4);
}
```

The first call returns the old cursor, `1`, and reserves `1..4`. The second would move the cursor from `4` to `6`, past the limit of `5`, so it returns `Err(4)`. The caller can request a smaller batch or report that the requested range is unavailable. This coordinates workers that share the same cursor within a process.

## Install

```toml
[dependencies]
qubit-atomic = "0.19"
```

The minimum Rust version is 1.100.1.

For process-wide boolean flags, use the production scalar's static constructor and
ordered view:

```rust
use qubit_atomic::atomic::primitive::AtomicBool;
use qubit_atomic::RmwOrder;

static READY: AtomicBool = AtomicBool::const_new(false);

fn publish_ready() -> bool {
    READY.rmw(RmwOrder::Release).fetch_or(true)
}

fn clear_ready() -> bool {
    READY.fetch_clear() // default AcqRel; returns the previous value
}
```

Scalar defaults are Acquire for loads, Release for stores, and AcqRel for
read-modify-write operations. Use `relaxed()` only when the value itself needs
atomicity but does not publish other data. See the [user guide](doc/user_guide.md)
for the ordering table and the [model package guide](loom/README.md) for Loom.

## Choose the value type

| Task | Type |
| --- | --- |
| Record a metric, allocate IDs, or coordinate a flag | `Atomic<T>` for integers, booleans, and floats |
| Track active work or a signed delta | `AtomicCount` / `AtomicSignedCount` for checked updates that return the new count |
| Reload configuration or a routing table | `AtomicRef<T>` to publish and read complete `Arc<T>` snapshots |

Share a container with the standard library's `Arc`. When the service state is already Arc-owned, store the atomic fields directly in that state.

## Memory ordering and boundaries

Scalars default to `Acquire` loads, `Release` stores, and `AcqRel` read-modify-write operations. The cursor above only allocates IDs, so it uses `relaxed()`. Use an immutable snapshot or a lock when several fields must change together. The 128-bit backend depends on the target, and its fallback can use locks.

## Learn more

- [English user guide](doc/user_guide.md) for concurrent integration, API usage, snapshot publication, and troubleshooting.
- [Loom model guide](https://github.com/qubit-ltd/rs-atomic/blob/main/loom/README.md) for exhaustive concurrency models. The model package is maintained in the repository and is not part of the production crate archive.
- [API documentation](https://docs.rs/qubit-atomic)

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
