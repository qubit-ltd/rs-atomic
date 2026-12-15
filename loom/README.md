# Qubit Atomic Loom model package

`qubit-atomic-loom` wraps Loom's atomic primitives with the familiar defaults and update helpers from `qubit-atomic`. Use it in tests when you need Loom to explore thread schedules and check assertions over shared atomic state. The production crate remains independent of Loom; the model package is a separate workspace member and is not published to crates.io.

[简体中文](README.zh_CN.md) · [Production crate guide](../doc/user_guide.md)

## Add it to an application

For a checkout beside the consuming project, add the model package as a local test dependency. Tests that call `loom::model` also depend directly on Loom:

```toml
[dev-dependencies]
loom = "^0.7"
qubit-atomic-loom = { path = "../rs-atomic/loom", version = "^0.19" }
```

The path is for local development and must be adjusted to the checkout location. `qubit-atomic-loom` has `publish = false`, so downstream applications cannot use it as a crates.io package. Keep the dependency under `[dev-dependencies]`; production applications use `qubit-atomic` and select the appropriate implementation through their own build configuration. The wrapper has no backend-selection Cargo feature.

## Run a complete model

Construct model atomics inside the `loom::model` closure. Loom runs the closure under explored schedules; assertion failure reports an invalid interleaving.

```rust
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

Run the named example from the repository root with `cargo +1.100.1 test --locked -p qubit-atomic-loom --test bool_models_tests test_release_or_and_clear_compose_expected_boolean_state -- --exact`; run the full package suite with `cargo +1.100.1 test --locked -p qubit-atomic-loom`. For a downstream model, run the consuming package's test target with its usual Cargo command. Keep I/O, logging, and other irreversible work out of model closures because Loom may execute them repeatedly.

## Types and shared operations

The model package inherits its target support requirements from `qubit-atomic`: the target must support 8-, 16-, 32-, and 64-bit atomics and pointer-width atomics. The table below describes which exported types are available within that package-level requirement.

The root exports these containers and matching borrowed RMW views:

| Type | Available targets | Type-specific operations |
| --- | --- | --- |
| `LoomAtomicBool`, `LoomBoolRmw` | All Loom atomic targets | `fetch_and/or/xor/not/set/clear`, `set_if_false`, `set_if_true`, and direct `fetch_nand` on both the container and its view (via Loom's native operation) |
| `LoomAtomicU8/U16/U32/Usize` and `LoomU8Rmw/U16Rmw/U32Rmw/UsizeRmw` | Targets supporting each primitive | Integer arithmetic, bitwise, min/max, checked, saturating, and bounded operations corresponding to production scalar APIs |
| `LoomAtomicI8/I16/I32/Isize` and matching `Loom*Rmw` views | Targets supporting each primitive | Signed integer operations corresponding to production scalar APIs |
| `LoomAtomicU64/I64`, `LoomU64Rmw/I64Rmw` | Only with `cfg(target_has_atomic = "64")` | Same integer families as other widths |
| `LoomAtomicPtr<T>`, `LoomPtrRmw<'_, T>` | Pointer-atomic targets | Pointer swap, compare-exchange, and update operations |

All containers provide `new`, `into_inner`, `load`, `load_relaxed`, `load_seq_cst`, `store`, `store_relaxed`, `store_seq_cst`, `rmw`, `relaxed`, `seq_cst`, `swap`, strong and weak `compare_exchange`, and the common update methods. Their shared signatures are:

```rust
fn fetch_update(&self, f: impl FnMut(T) -> T) -> T;
fn update_and_get(&self, f: impl FnMut(T) -> T) -> T;
fn try_fetch_update(&self, f: impl FnMut(T) -> Option<T>) -> Result<T, T>;
fn try_update_and_get(&self, f: impl FnMut(T) -> Option<T>) -> Result<T, T>;
fn try_update_with<R, E, F>(&self, f: F) -> Result<R, E>
where
    F: FnMut(T) -> Result<(T, R), E>;
```

Here `T` is the contained scalar or pointer type. Methods on an RMW view take the view by value (`self`) and use its chosen order. `try_fetch_update` returns the old observed value on commit and `Err(observed)` on rejection. `try_update_and_get` returns the committed value or the rejected observation. `try_update_with` returns the caller's associated `R` after commit or `E` on rejection. Contention may call any update closure again with a newer observation; closures must be repeatable and free of external side effects. Do logging, messaging, or persistence after the method returns successfully. A retry can produce a different result than the first attempt.

The default memory orders match `qubit-atomic`: loads use Acquire, stores use Release, and RMW operations use AcqRel. For compare-exchange, default failure ordering is Acquire. `RmwOrder::pair()` maps Relaxed to Relaxed/Relaxed, Acquire to Acquire/Acquire, Release to Release/Relaxed, AcqRel to AcqRel/Acquire, and SeqCst to SeqCst/SeqCst. Non-CAS RMWs use only the success ordering.

For operations not covered by the wrapper, `as_loom_atomic()` borrows the same underlying Loom primitive. It supports Loom's native operations and explicit orderings, including its original `fetch_update` signature and `compare_and_swap`. Do not mix direct and wrapper calls with orderings that violate one synchronization protocol.

## Pointer and raw-access safety

`LoomAtomicPtr<T>` transfers pointer values only. It does not dereference a pointer, allocate or free the pointee, or own its lifetime. The application must keep every dereferenced object alive for every thread and schedule that may use its address, and must enforce aliasing and mutation rules independently. Models can compare addresses without dereferencing them. `with_mut` is available for integer and pointer wrappers only while the caller has exclusive `&mut` access; it grants access to the atomic slot, not to a pointer's pointee. `into_inner` consumes the container and returns its value.

`unsync_load` is unsafe and inherits Loom's backend requirement that the atomic value currently be invisible to other threads. The read itself establishes no synchronization, and prior accesses without a happens-before relationship may violate Loom's model. Use a normally ordered atomic read when accessing the value concurrently. The model crate re-exports Loom's `Ordering`, `fence`, and `spin_loop_hint` for use in model tests.

## Modeling boundaries

The wrapper covers Loom's supported atomic primitives. There is no model type for 128-bit integers, floating point, `AtomicCount`, `AtomicSignedCount`, or `AtomicRef`. Production-only layout and static APIs such as `const_new` and `as_std_atomic` are not present. Model atomics require runtime construction inside an active model; production statics remain available through `qubit-atomic`.

Loom 0.7.3 implements weak compare-exchange by delegating to strong compare-exchange, so this backend does not explore spurious weak-CAS failure. Production weak compare-exchange follows the selected atomic backend and may fail spuriously; that behavior is outside this model. SeqCst atomics follow Loom's modeled semantics and limitations; do not treat the model as proof of behavior outside Loom's model. Models can only establish properties represented by their threads, state, and assertions.

## Packaging

The model package lives in the repository's [`loom/` directory](https://github.com/qubit-ltd/rs-atomic/tree/main/loom). It is not included in the production `qubit-atomic` crate archive. `qubit-atomic-loom` declares `publish = false`; use it from a repository checkout as a workspace or local path package. Keep production dependencies and examples free of the model crate. Applications that need to maintain models outside this repository can vendor or fork the model source.
