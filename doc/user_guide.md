# Qubit Atomic user guide

This guide is for Rust developers coordinating shared in-process state with `qubit-atomic` 0.19. It follows one service task: workers reserve bounded batches of identifiers, then publish configuration snapshots and use a flag for one-time work. Begin with the range allocation below; use the later task sections when you need a particular policy. For a compact project overview, see the [README](../README.md); for signatures, see the [API documentation](https://docs.rs/qubit-atomic).

## Reserve a complete range

The service starts with `next = 1`. Each worker asks for a batch of three identifiers, and `5` is the exclusive upper bound. A successful call returns the observed value before the operation. The update is all-or-nothing:

```rust
use qubit_atomic::Atomic;

fn main() {
    let next = Atomic::new(1_u64);
    assert_eq!(next.relaxed().try_fetch_add_up_to(3, 5), Ok(1));
    assert_eq!(next.relaxed().try_fetch_add_up_to(2, 5), Err(4));
    assert_eq!(next.load_relaxed(), 4);
}
```

The first worker owns `[1, 4)`. The next batch would end at `6`, beyond the exclusive limit, so it receives `Err(4)` and the counter remains `4`; no partial identifiers were reserved. The service can retry with a smaller batch or return an exhaustion error. The example is an in-memory coordination exercise, not a durable ID service. The application must persist allocation state if it needs uniqueness across process restarts or coordinate a shared database/service if several processes allocate IDs.

## Turn a business rejection into a retry decision

Sometimes the application must reject a request before committing, for example a zero-sized batch. Put validation and checked arithmetic in `try_update_with`; its callback may be retried after contention, so it must not perform externally visible side effects. On success, the returned range describes the value actually committed. On an error, the atomic value is unchanged:

```rust
use qubit_atomic::Atomic;
use std::ops::Range;

fn allocate(next: &Atomic<u64>, n: u64, limit: u64) -> Result<Range<u64>, &'static str> {
    next.relaxed().try_update_with(|start| {
        if n == 0 { return Err("empty batch"); }
        let end = start.checked_add(n).filter(|&v| v <= limit).ok_or("exhausted")?;
        Ok((end, start..end))
    })
}

fn main() {
    let next = Atomic::new(1_u64);
    assert_eq!(allocate(&next, 3, 5), Ok(1..4));
    assert_eq!(allocate(&next, 2, 5), Err("exhausted"));
    assert_eq!(allocate(&next, 0, 5), Err("empty batch"));
    assert_eq!(next.load_relaxed(), 4);
}
```

The service should report or retry only after this function returns. Do not send a message, write a database row, or increment a separate metric inside the closure: a compare-and-exchange retry can invoke it more than once. Never reload to reconstruct the result; the range returned by the successful attempt is the committed result.

## Choose a state representation

Use `Atomic<T>` for primitive values and arithmetic. Its `fetch_*` methods return the observed value; methods ending in `_and_get` return the value committed by that successful operation. A `relaxed()` or `seq_cst()` view selects the ordering for read-modify-write methods on that view. Plain `load` and `store` use their documented Acquire and Release defaults.

For a state count that must not wrap, use `AtomicCount` or `AtomicSignedCount`. Their successful transition methods return the new count, and their try methods report bounds without changing the stored value. Ordinary checked transitions panic on overflow/underflow; avoid calling those methods from `Drop` if a panic could abort cleanup or cause a second panic.

Use `AtomicU64::const_new` from `atomic::primitive` in a static initializer; generic `Atomic<T>::new` is the normal runtime constructor. Standard accessors depend on both the type and compilation target. `as_std_atomic()` exposes a matching standard integer or bool atomic when supported. `as_std_bits()` exposes the integer bit storage for float atomics, not a standard float atomic. The 128-bit types use `portable-atomic` and have no matching std atomic accessor; a portable fallback on any width may use locks when the target lacks native support.

## Allocate, count, and choose arithmetic policy

Primitive integer `fetch_add`, `fetch_sub`, `fetch_inc`, and `fetch_dec` wrap like Rust atomic integer operations. This is suitable for metrics whose modulo behavior is acceptable, not for a finite ID namespace. Checked `try_fetch_add` and `try_fetch_sub` reject arithmetic overflow; `try_fetch_add_up_to` and `try_fetch_sub_down_to` additionally enforce inclusive candidate thresholds. A threshold equal to the candidate is accepted. The old value returned by a `fetch_*` method is not the new count; use `*_and_get` when the application needs the committed value.

For example, `assert_eq!(AtomicCount::new(6).try_add_up_to(0, 5), Err(6))` rejects because the unchanged candidate is above the bound. `assert_eq!(AtomicCount::new(6).try_add_up_to(0, 6), Ok(6))` accepts and still performs the read-modify-write operation. By comparison, `try_add_up_to(4, 10)` returns `Ok(10)`. Bounds include the endpoint, and a zero count cannot be decremented. Handle rejection as a business branch rather than reloading and guessing whether another worker changed the value. See the API docs for the complete method set and signed/unsigned bounds.

## Elect one worker with a boolean flag

The [boolean flag example](../examples/boolean_flag.rs) shares `Atomic<bool>` through `Arc` and lets each worker try the strong compare-and-exchange from `false` to `true`. Exactly one worker can win that transition; the example asserts one winner. Winning means the worker claimed the action, not that the action completed. If the process can fail between claim and completion, a boolean flag alone cannot recover the work. Represent claim and completion separately or use a durable work queue.

For an ordered boolean bitwise transition, use the general update callback:

```rust
use qubit_atomic::atomic::RmwOrder;
use qubit_atomic::Atomic;

let flag = Atomic::new(true);
let mask = false;
let old = flag.rmw(RmwOrder::AcqRel).fetch_update(|old| old & mask);
assert!(old);
assert!(!flag.load());
```

This returns the old value. `RmwOrder` selects the read-modify-write ordering, and contention may cause the callback to run again after a failed compare-exchange; keep external side effects out of it.

Read-only loads and stores use Acquire and Release by default. RMW views select Relaxed, Acquire, Release, AcqRel, or SeqCst behavior using the supported order pairs; failure of compare-exchange performs a load and cannot use Release or AcqRel. SeqCst adds a single global order among SeqCst operations, but does not make unrelated non-atomic accesses safe without a correct synchronization relationship. Prefer the weakest ordering justified by the protocol; do not weaken an existing protocol mechanically.

## Update only when a condition still holds

`compare_exchange` returns `Result<observed, actual>`: `Ok` means the write occurred and contains the replaced value; `Err` contains the value that prevented the update. `compare_set` instead returns `Result<(), actual>`, and the strong convenience method `compare_and_exchange` returns the observed value directly. Weak `compare_exchange_weak`, `compare_set_weak`, and `compare_and_exchange_weak` return `Result` because weak CAS can fail spuriously; match that result even when the returned actual value appears equal to the expected one.

`fetch_update` retries until a candidate commits and returns the replaced observed value. `update_and_get` returns the committed candidate. Their closures are `FnMut` and may run more than once. The closures for `try_fetch_update` and `try_update_and_get` return `Some(candidate)` to attempt an update or `None` to reject; the public methods return `Err(observed_value)` on rejection. `try_update_with` can return a business error while leaving the state unchanged. Place external effects after success, and carry a needed result out of the successful closure instead of doing a second load.

The ordered helper formerly named `fetch_*_with_ordering` is accessed through `rmw(order).fetch_*`. Select the order once from the operation protocol and keep the failure order valid for a load. Do not silently replace a former explicit SeqCst operation with a default method.

## Publish configuration snapshots

The [reference example](../examples/reference.rs) stores immutable configuration values in `AtomicRef<T>`. A guard dereferences to the observed value and keeps its snapshot alive during a short read; use `guard.as_arc()` to borrow the `Arc`, `guard.into_arc()` to take it, or `load()` when an owned `Arc` is needed. A guard should not be held longer than necessary because it retains the old snapshot and can delay reclamation.

`compare_exchange` on `AtomicRef` compares `Arc` allocation identity, not `T` equality. A stale expected pointer fails if a different allocation is currently published. Reinstalling the exact same `Arc` after an intervening state can create an ABA history that pointer identity cannot detect; use a fresh allocation per version or a separate monotonic version if history matters. To create an independent container from the current snapshot, use `AtomicRef::new(current.load())`; future replacements are independent. Use `Arc::clone` around the `AtomicRef` when callers need the same container.

`AtomicRef` uses `arc-swap` for protected reads and reclamation. Its default strategy may use stronger ordering than the primitive atomic defaults. Avoid claims that each reference operation has a particular portable instruction cost. The `SnapshotGuard` is a protected short-lived read, while `Arc` ownership is explicit when the snapshot must escape.

## Special values and target-specific access

`Atomic<f32>` and `Atomic<f64>` compare CAS operands by raw bits: `0.0` and `-0.0` differ, and NaN payloads must match exactly. Floating-point arithmetic can produce infinity, NaN, or a rounded unchanged value. Use conditional update logic when finite results are a requirement; the committed float is the exact candidate bit pattern, not a second recomputation.

`i128` and `u128` use `portable-atomic`. Native atomic support and any fallback depend on the compilation target; a fallback may use locks. Fixed-width integer types have the stated width, while `isize` and `usize` follow the target pointer width. There is no matching `std` atomic accessor for floating-point types or for target/type combinations without a standard counterpart. Check the target API before depending on an accessor, and do not infer a universal lock-free guarantee.

## Migrate from 0.18.x

Search all scalar construction, arithmetic, boolean helpers, CAS/update calls, and backend accessors. In 0.19, integer `fetch_inc`, `fetch_dec`, `fetch_add`, and `fetch_sub` keep their spelling but default to AcqRel. For independent metrics that intentionally used Relaxed, migrate each call to `.relaxed().fetch_*`; preserve explicit orderings with `rmw(order)`. Check both generic `Atomic<T>` and concrete `atomic::primitive` aliases: integer-only checked, bounded, bitwise, min/max, and ordered operations are specialization methods, while numeric `fetch_add/sub` are shared generic methods. Revisit the synchronization design if the value publishes data.

| 0.18 interface or assumption | 0.19 migration |
| --- | --- |
| Concrete scalar type; static `AtomicU64::new(v)` | Concrete types are aliases; use `AtomicU64::const_new(v)` in const context. Runtime `new` remains available. Remove duplicate trait implementations for aliases and generic wrappers. |
| Scalar `inner()` | There is no general replacement: use `as_std_atomic()` for a matching std integer/bool atomic or `as_std_bits()` for float bit storage only on supported targets. 128-bit atomics use `portable-atomic`; fallback paths may use locks. Hold a backend directly only when backend-specific operations are required. |
| `AtomicRef::fork()` | For an independent container, use `AtomicRef::new(current.load())`; use `Arc::clone` around the container to share that container. |
| Old guard Arc borrow/extract methods | Use `guard.as_arc()` and `guard.into_arc()`; dereferencing now yields `T`. |
| `try_update(f) -> Option<T>` | Use `try_fetch_update(f)`; add `.ok()` only if discarding the rejected value is intentional. |
| `try_update_and_get(f) -> Option<T>` | Name remains; rejection is now `Result` and retains the rejected input. |
| `compare_set`, `compare_set_weak` | The names remain available and return `Result<(), actual>`. Use `compare_exchange` variants when the replaced value is needed. |
| `compare_and_exchange`, `compare_and_exchange_weak` | Both names remain: strong `compare_and_exchange` returns a bare observed value; weak returns `Result<old, actual>`. `compare_exchange` and `compare_exchange_weak` both return `Result<old, actual>`. Preserve the chosen result shape when migrating. |
| `fetch_*_with_ordering` | Use `rmw(order).fetch_*` and preserve the intended ordering pair. |
| Boolean `set_if_false` / `set_if_true` | These convenience methods remain and return `Result<(), actual>`. Use strong `compare_set` for another one-shot state transition, or `rmw(order).fetch_update(|old| ...)` for an ordered computed transition. |
| Integer `fetch_mul/div` | Use `fetch_update(|x| x.wrapping_mul(k))` or the corresponding division; separately preserve the chosen divide-by-zero behavior. |
| Float `fetch_mul/div` | Use `fetch_update(|x| x * k)` or the corresponding division. |
| `fetch_accumulate(v, f)`, `accumulate_and_get` | Use `fetch_update(|x| f(x, v))` or `update_and_get`. |
| Counter `get()` and try methods | Use `load()` and `Result`; successful counter transitions still return the new value. |
| `ArcAtomic*` | Use `Arc::new(...)` and `Arc::clone`; pass an existing `Arc` directly. |
| Reference `inner()` and public backend guard | Remove `inner()`; use `SnapshotGuard`, or hold `ArcSwap` directly when the full backend API is required. |
| Exported testing helpers | Move tests inside the crate; external consumers should depend only on public behavior. |

Old and new values have the same Rust type, so the compiler cannot catch a swapped return-value interpretation. Do not reload after failure to reconstruct an observation. Preserve explicit SeqCst choices, and distinguish cloning a shared container from copying a snapshot.

## Troubleshoot by symptom

- **An integer literal or `Atomic::new(0)` is ambiguous:** annotate the variable or use `Atomic::<u64>::new(0)`.
- **A static initializer does not compile:** use the corresponding concrete type from `atomic::primitive` and its `const_new` constructor.
- **A method is absent on an ordered view:** check that the method belongs to the view's supported operation set; the view is intentionally narrower than the full type API.
- **A checked counter panics:** identify whether an ordinary operation overflowed or underflowed; use a try method and handle its `Err` branch for input-dependent bounds. Avoid a possible panic during `Drop`.
- **Reference compare-exchange fails:** inspect allocation identity and the returned actual `Arc`; equal field values do not establish pointer identity.
- **A batch update is rejected:** the state is unchanged. Recompute the requested batch or report exhaustion based on the error; do not assume a partial reservation.
- **A closure's side effect happened more than once:** it ran inside a retryable CAS loop. Move the effect after the successful return and use the returned committed result.

## Further reading

- [README](../README.md) · [中文使用手册](user_guide.zh_CN.md)
- [API documentation](https://docs.rs/qubit-atomic)
- Runnable examples: [`counter.rs`](../examples/counter.rs), [`boolean_flag.rs`](../examples/boolean_flag.rs), [`reference.rs`](../examples/reference.rs)
