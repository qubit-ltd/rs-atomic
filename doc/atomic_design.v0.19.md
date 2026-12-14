> **Historical design record:** This note describes decisions for the 0.19 API. For current API behavior and migration guidance, see the [user guide](user_guide.md).

> This design note records the decisions made for the 0.19 API. For current usage instructions, see the [user guide](user_guide.md). The earlier 0.19 Chinese design record remains available as a historical decision record.

# Qubit Atomic Design Notes

This document records the design decisions behind `qubit-atomic`. It is not an
API reference. Keep concrete method lists, examples, and signatures in rustdoc
and `README.md`; this document should stay focused on semantics and boundaries.
The backend-specific `arc-swap` ordering note below records the 1.9.3 version
examined when this design note was written; it is historical implementation
context, not a current public guarantee. The API contract delegates reference
synchronization to the backend default strategy.

## Goals

`qubit-atomic` provides a small, ergonomic layer over Rust atomic primitives:

- hide explicit memory ordering for common cases;
- expose high-level operations familiar to users of JDK atomics;
- keep advanced escape hatches available through ordered helpers and target-specific accessors;
- make return-value semantics explicit and predictable;
- avoid silent wrap where the value models state rather than a pure metric.

The crate intentionally favors a compact public API over exposing every
possible ordering variant. When an operation needs an ordering supported by the wrapper, callers can use its ordered RMW view. Direct std access is available only for supported target/type combinations; this historical note's `inner()` references describe the earlier API.

## Public Type Model

The public API has four layers:

| Type | Purpose |
| --- | --- |
| `Atomic<T>` | Generic entry point for supported primitive values. |
| `atomic::primitive::*` | Concrete aliases with `const_new` for static initialization. |
| `AtomicRef<T>` | Atomic `Arc<T>` reference replacement and pointer-identity CAS. |
| `AtomicCount` / `AtomicSignedCount` | Checked counters for stateful counts and deltas. |
| `ArcAtomic*` | Shared-owner wrappers around the corresponding atomic containers. |

`Atomic<T>` is the preferred default for primitive values. Concrete names under
`atomic::primitive` are aliases kept for static initialization through
`const_new`, without expanding the root API.

## Return-Value Semantics

The method names follow a small set of rules:

| Pattern | Meaning |
| --- | --- |
| `fetch_*` | Return the value observed before the successful operation. |
| `*_and_get` | Return the value committed by the successful operation. |
| `try_update` / `try_update_and_get` | Return `None` when the user callback rejects the observed value. |
| Checked counter `try_*` methods | `None` means the whole call committed no write (bounds panic has the same no-commit result); the rejecting iteration skips CAS, though earlier iterations may have failed CAS. |
| `compare_set*` | Return `Result<(), actual>` to make success explicit. |
| `compare_exchange` | Return `Result<old, actual>` for strong CAS. |
| `compare_and_exchange` | Retain the bare observed-value convenience shape for strong CAS. |
| `compare_and_exchange_weak` | Return `Result<old, actual>` so spurious weak-CAS failure is explicit. |

Weak CAS operations can fail spuriously. For that reason,
`compare_and_exchange_weak` must not return a bare value: a value equal to
`current` is not enough to prove success when spurious failure is possible.
The `Result` shape preserves the observed value while making success and
failure unambiguous.

Functional update closures use `FnMut`. CAS loops may call the closure more
than once under contention, so callers must not rely on exactly-once callback
execution. Accumulating closures have type `FnMut(T, T) -> T`: they must return
the candidate value to store. Returning the original value still attempts a
CAS write of that same value. To reject checked arithmetic overflow and skip
the write, use `try_update` or `try_update_and_get` and return `None` from the
closure.

## Memory Ordering Strategy

The default memory ordering policy is deliberately simple:

| Operation class | Default ordering | Rationale |
| --- | --- | --- |
| Primitive `Atomic<T>` `load` | `Acquire` | When the load observes a release sequence, make data published before that release visible to subsequent operations; this does not promise the newest global value. |
| Primitive `Atomic<T>` `store` | `Release` | Publish prior writes to acquire readers. |
| Primitive `Atomic<T>` `swap` and CAS | success `AcqRel`, failure `Acquire` | Standard read-modify-write synchronization. |
| Integer `fetch_add/sub/inc/dec` | `Relaxed` | Commonly used for pure metrics and counters. |
| Integer ordered helpers | caller-provided | Use when the counter value is also a synchronization signal. |
| CAS-loop arithmetic and updates | success `AcqRel`, failure `Acquire` | Preserve synchronization across retry loops. |
| Bitwise and max/min operations | `AcqRel` | Often model flags, thresholds, or shared state. |
| Checked `AtomicCount` / `AtomicSignedCount` updates | initial observation and failed CAS `Acquire`; successful CAS `AcqRel` | Counts are concurrent state signals; the rejecting iteration skips CAS, though an earlier iteration may have failed CAS. |

This table describes primitive atomics and checked counters. `AtomicRef<T>`
delegates synchronization to the `arc-swap` default strategy, which may use
stronger ordering. The `arc-swap` 1.9.3 documentation examined when this note was written stated that each
concurrently callable default-strategy operation contains at least one
`SeqCst` atomic read-modify-write operation ([versioned upstream documentation](https://docs.rs/arc-swap/1.9.3/arc_swap/docs/index.html)).
This is version-specific implementation information, not a promise of exact
instructions in future versions. Reference operations return coherent
snapshots without promising the globally newest value.

This policy is a usability default, not a claim that every workload needs these
orderings. Performance-sensitive users can use ordered integer helpers or
`rmw(order)` for a supported ordered operation. The former general `inner()` escape hatch is not part of the current API.

## Integer Semantics

Primitive integer operations intentionally follow Rust atomic integer behavior:

- `fetch_add`, `fetch_sub`, `fetch_inc`, `fetch_dec`, and `fetch_mul` wrap at
the integer type boundary;
- `fetch_div` uses wrapping division, so signed `MIN / -1` wraps to `MIN`;
  integer division by zero still panics. Integer accumulation follows the
  provided closure's arithmetic choice;
- an accumulation closure may choose checked, saturating, or wrapping
  arithmetic; the wrapper does not impose checked behavior on user code.
  Accumulating closures return the candidate to store; returning the old value
  still writes that same value. For checked arithmetic that returns `None` and
  skips the write on overflow, use `try_update` or `try_update_and_get`.

Use `AtomicCount` or `AtomicSignedCount` when boundary violations must be
rejected. `AtomicCount` rejects increment at `usize::MAX`, decrement when the
observed count is zero, and subtraction only when `delta` exceeds the observed
count;
subtracting zero from zero succeeds. `AtomicSignedCount` rejects increment above
`isize::MAX` and decrement or arithmetic below `isize::MIN` (or above
`isize::MAX`). Checked arithmetic rejects the current candidate before that iteration's CAS, so that iteration skips CAS. For example, `try_sub(2)` directly observing 1 rejects without a CAS in that iteration. The same call may already have made an unsuccessful CAS and refreshed its observation: it can observe 2, lose its CAS after another call changes the count to 1, then reject underflow on the next iteration. Returning `None` or panicking on a bounds violation means this call committed no write; other threads may still write concurrently. A user closure returning `None` is a separate rejection path and does not imply checked-counter boundary behavior.

## Floating-Point Semantics

Floating-point atomics are implemented with raw-bit integer atomics:

- `Atomic<f32>` stores `f32::to_bits()` in `AtomicU32`;
- `Atomic<f64>` stores `f64::to_bits()` in `AtomicU64`;
- CAS compares raw bit patterns, not `PartialEq`.

This means `0.0` and `-0.0` do not CAS-match, and NaN payloads must match
exactly. Use `compare_set` or `compare_set_weak` when the caller needs an
explicit success indicator.

Floating-point arithmetic uses CAS loops. It is convenient, not a replacement
for numerically stable accumulation in high-contention workloads.

## Performance and Portability Boundary

The performance claim is deliberately narrow. Primitive wrappers are
`#[repr(transparent)]`, and simple inline forwarding methods are intended to
optimize to their backend operations. CAS-loop arithmetic, checked counter
updates, and reference operations retain their inherent retries, reference
counting, reclamation, or allocation costs.

The source requires 8-, 16-, 32-, and 64-bit integer atomics plus pointer-width
atomics because their backends compile unconditionally; confirm these on each
target. The `i128` and `u128` specializations use `portable-atomic`, whose
fallback may use locks without native 128-bit instructions. Code must not infer
a universal lock-free guarantee from the crate API.

Benchmarks should use Criterion and compare representative wrapper operations
against semantics-equivalent `std` or `arc-swap` baselines. Measurements are
evidence for a particular target and workload, not a portable zero-overhead
guarantee.

## Reference Semantics

`AtomicRef<T>` is backed by `arc_swap::ArcSwap<T>` and stores `Arc<T>` values.
Its CAS operations compare pointer identity, not `T: Eq` value equality or a
version/history token. For example, if a stored reference changes A → B → A by
reinstalling the same `Arc` A, a CAS using an older snapshot of A can succeed.
Keeping A alive prevents allocation reuse, but cannot detect the intervening
update and does not compare interior mutable data. Use a newly allocated
snapshot for each state version, or a separate monotonic version protocol when
intervening changes must be detected. This documents a semantic boundary; it
does not assert that downstream code has misused the API.
It exposes strong pointer CAS only. A weak alias would not provide distinct
semantics over the `arc_swap` backend and would make weak-CAS retry rules look
available where they are not.

`AtomicRef<T>` deliberately does not implement `Clone`. Its explicit `fork()`
method creates a new atomic container initialized with the owned snapshot from
`ArcSwap::load_full()` using the backend default strategy, not a specified
single Acquire load. The two containers initially share the same `T`, but
subsequent atomic operations are independent. A racing writer may mean `fork()`
observes an older value; it does not guarantee the globally latest value. Use
`ArcAtomicRef<T>` or `Arc<AtomicRef<T>>` when owners should share one atomic
container.

`load_guard()` is available for short-lived reads that can avoid cloning the
`Arc` on the fast path. Use `load()` when the caller needs an owned `Arc<T>`.

## API Surface Policy

Add public methods only when they satisfy at least one of these criteria:

- they clarify an important return-value semantic;
- they prevent a common misuse;
- they match an established operation family already present in the crate;
- they expose necessary functionality that cannot be expressed through
  existing methods without losing correctness.

Do not add aliases such as `add_fetch` or `update_fetch` when the existing name
already expresses the return value clearly. Prefer the `*_and_get` family for
new-value returns because it is readable and consistent with the JDK-style API.

## Documentation Policy

The documentation roles are:

- rustdoc: authoritative API signatures and runnable examples;
- README: user-facing overview and common workflows;
- this design note: durable design rationale and semantic boundaries.

Avoid duplicating full API tables here. If a code change requires editing many
places in this document, the document is probably becoming too detailed again.

## Test Policy

The test suite should cover:

- return-value semantics for each operation family;
- checked vs wrapping behavior;
- raw-bit floating-point CAS behavior;
- pointer-identity reference CAS behavior;
- callback retry behavior for CAS loops;
- the production checked-counter CAS core under Loom through a backend adapter;
- Criterion comparisons against semantics-equivalent direct backends;
- Markdown Rust examples that are not covered by rustdoc.

Markdown example tests should compile README snippets against the local crate
through a path dependency. This catches documentation drift without turning the
design document into another API source of truth.

`build.rs` uses the Markdown fence extractor to generate content in `OUT_DIR`,
and `src/lib.rs` includes that generated content in the root library doctest.
Fence labels and Rustdoc `ignore` attributes are enabled. Top-level indentation
and boundary fixtures protect fence recognition behavior.

README Rust blocks with standalone `ignore` or `compile_fail` labels are excluded from generated doctests. Other retained Rustdoc attributes pass through generated fences to Rustdoc. Hand-written source Rustdoc `compile_fail` examples remain validated by Rustdoc.
