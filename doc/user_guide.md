# Qubit Atomic user guide

This guide is for Rust developers using `qubit-atomic 0.19.x` in a concurrent service. Start by allocating request IDs in batches, then use the same service to explore capacity limits, one-time work, and live configuration.

Start with the [allocator example](#integrate-the-allocator-and-check-the-results) to walk through installation, concurrent operation, and error handling. Then find the API by task.

- Values and counts: [scalar access](#read-set-and-extract-a-scalar), [integer bounds](#choose-an-integer-overflow-policy), [state counters](#limit-concurrent-work), and [floating-point metrics](#update-a-floating-point-metric)
- Concurrency: [flags and compare-exchange](#claim-one-time-work-with-a-flag), [memory ordering](#choose-an-ordering-for-the-protocol), and [reference snapshots](#keep-one-configuration-version-per-request)
- Integration and troubleshooting: [statics and interoperation](#initialize-statics-and-use-target-specific-access), [failure diagnosis](#diagnose-failures-and-decide-whether-to-retry), and [common symptoms](#troubleshoot-by-symptom)

To run a Rust snippet without `fn main()`, paste it inside the `main` function of a scratch program.

## Integrate the allocator and check the results

Add the dependency to `Cargo.toml`. The minimum Rust version is 1.100.1.

```toml
[dependencies]
qubit-atomic = "^0.19"
```

Each request batch needs a contiguous range of IDs. Put one `Atomic<u64>` cursor in the service state and pass it by reference to `reserve_ids`. Use `Arc` around the service state when multiple threads need to own it.

`reserve_ids` is the function to keep in the service module. To exercise it, paste the complete example into `src/main.rs` and run `cargo run`. Two workers each reserve three IDs. The assertions check that the ranges are disjoint, additional work is rejected, and the cursor stays at `7`. For the shorter fixed-bound operation, run `cargo run --example counter` from the repository root. [Counter example](../examples/counter.rs)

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

The closure gives `try_update_with` both the candidate cursor and the business result. Returning `Ok((end, range))` attempts to commit `end`. A successful call returns the range from that attempt. A closure error rejects the call without a write from that call. The service can reject `EmptyBatch` as invalid input and respond to `Unavailable` with a smaller batch or an exhaustion error. Another worker can advance the cursor concurrently, so the error's `next` is an observation from this call.

Contention can run the closure again with a new observation. Compute the candidate and range inside the closure. Log or enqueue the work after success, using the returned range directly. Queue failures can leave gaps in the allocated IDs. Use shared storage or an external service if IDs have to remain unique across processes or restarts.

For production `Atomic<T>`, `try_update_with` uses weak compare-exchange. A weak compare-exchange can fail spuriously, so the closure may run again even when the atomic value did not change. If retries should happen only after an observed value mismatch, use `try_update_with_strong_cas` instead.

When the bound is fixed and the caller only needs the starting ID, use `try_fetch_add_up_to` directly. The candidate cursor may equal the limit, which leaves `end_exclusive` outside the allocated range. `Relaxed` suffices here because the cursor only allocates IDs.

## Read, set, and extract a scalar

`Atomic<T>` supports `bool`, all standard integer types, and `f32/f64`. Construct it at runtime with `new(value)` or `From<T>`. Scalar `Default` starts with `T::default()`. Use a suffix or a type argument such as `Atomic::<u64>::new(0)` to specify the integer width. Clone the outer `Arc` when threads need shared ownership of the container.

| Method | Use it to | Return value |
| --- | --- | --- |
| `load()` | Read an observation, for example to sample the cursor | The observed scalar by value |
| `store(value)` | Set the value unconditionally | `()` |
| `swap(value)` | Set the value and collect what it replaced, for example to read and reset a metric | The value this call replaced |
| `into_inner()` | Extract the value when you own the container | The stored scalar, consuming the container |

This example collects one reporting interval. Report the value from `swap(0)`. A separate load and reset would leave room for an increment that the reset could overwrite.

```rust
use qubit_atomic::Atomic;

let requests = Atomic::from(0_u64);
assert_eq!(requests.load(), 0);
requests.store(5);
assert_eq!(requests.swap(0), 5);
assert_eq!(requests.into_inner(), 0);
```

A load gives one observation. Use a conditional update when a decision and a change must happen together. For generic code, `AtomicValue` is the scalar bound. `AtomicNumber`, `AtomicInteger`, `AtomicUnsignedInteger`, and `AtomicFloat` describe narrower sets of supported values. The supported types form a closed set. Some methods, including bounded updates and several ordered arithmetic methods, are implemented on concrete scalar types. Check whether the operation has a generic entry point before using it in generic code.

## Choose an integer overflow policy

A metric, a rolling sequence number, and a finite ID space need different arithmetic policies. Unsigned subtraction below zero is out of range. Signed checked arithmetic enforces both ends of the type's range.

| Policy | Methods | Commit and return value |
| --- | --- | --- |
| Wrapping | `fetch_add/sub/inc/dec`, `add/sub/inc/dec_and_get` | Wrap at the type boundary. The `fetch_*` forms return the previous value and the `*_and_get` forms return the committed value |
| Checked | `try_fetch_add/sub/inc/dec`, `try_add/sub/inc/dec_and_get` | Return `Err(observed)` on overflow or underflow. Success returns `Ok(old)` or `Ok(new)`, respectively |
| Saturating | `fetch_saturating_add/sub` | Clamp to the type range and return the previous value. Suitable for metrics that can stop increasing at the maximum |
| Bounded | Signed and unsigned `try_fetch_inc_up_to` and `try_fetch_dec_down_to`; unsigned `try_fetch_add_up_to` and `try_fetch_sub_down_to` | The candidate may equal the bound. Checked arithmetic still rejects overflow or underflow, including at an extreme value. Return the previous value on success or the observation on rejection |

The example uses `u8` to make the boundary visible. Use checked or bounded operations for an allocator that must avoid reusing an ID. For a saturating metric, a reading at the maximum establishes a lower bound on the count.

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

Both thresholds are inclusive. A zero delta still checks the threshold and may perform a read-modify-write with an unchanged value. The threshold is an input to a single call. If it must be checked atomically with other state, keep the fields in one container or coordinate them through an application-level synchronization mechanism.

### Merge pending events and track extrema

Integer bitwise operations return the entire previous bitset. Use `fetch_or(mask)` to set selected bits, `fetch_and(!mask)` to clear them, `fetch_xor(mask)` to toggle them, and `fetch_not()` to flip all bits. A producer can set a pending bit and a consumer can take all pending bits with `swap(0)`. Repeated events for one bit coalesce. Use a queue for individual event delivery.

`fetch_max(candidate)` tracks a high-water mark and `fetch_min(candidate)` tracks a minimum. Both return the previous value. A concurrency high-water mark increased in this operation if the candidate exceeds the old value returned by `fetch_max`.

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

## Limit concurrent work

Use `AtomicCount` to track in-flight tasks. Call `try_add_up_to(batch, capacity)` before starting work. Schedule the batch after success, or queue it or report the service as busy on rejection. Release the reserved count when tasks finish or fail to start. The application tracks who owns the reservation and whether it has already been released.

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

`Ok(2)` means this call brought the count to two. `Err(2)` means the next batch was rejected at an observed count of two, so the application can try a one-task batch. A successful decrement to zero identifies the operation that reached zero. Close admission before using that transition to signal shutdown completion. A separate `load()` or `is_zero()` is a single observation that can race with later actions.

For a zero delta, the bound still applies to the unchanged candidate:

```rust
use qubit_atomic::AtomicCount;

assert_eq!(AtomicCount::new(6).try_add_up_to(0, 5), Err(6));
assert_eq!(AtomicCount::new(6).try_add_up_to(0, 6), Ok(6));
assert_eq!(AtomicCount::new(4).try_add_up_to(6, 10), Ok(10));
```

`AtomicCount` stores a `usize`. Use `AtomicSignedCount` for an `isize` delta that can cross zero. On both types, ordinary `inc/dec/add/sub` panic on overflow or underflow, and `try_*` methods return `Err(observed)`. Successful counter updates return the new count. Use `Atomic<T>` when you need a fixed integer width or saturating behavior. Ordinary integer addition and subtraction wrap, checked operations reject out-of-range results, and saturating operations clamp to the type boundary.

### Read counters and handle release failures

`new(value)` and `zero()` work in static initializers. Use `load()` for ordinary reads, `load_relaxed()` for independent sampling, and `load_seq_cst()` when a sequentially consistent protocol requires it. `is_zero()`, `is_positive()`, and the signed counter's `is_negative()` each take their own reading. Load once and inspect the local value if the decisions must refer to the same observation.

Use plain `inc/dec/add/sub` when the application guarantees the arithmetic bounds. Match the result from `try_inc/try_dec/try_add/try_sub` when inputs or contention can put the result out of range. The unsigned counter also provides `try_inc_up_to`, `try_add_up_to`, `try_dec_down_to`, and `try_sub_down_to`. Bounds are inclusive and success still returns the new count. For example, `try_sub_down_to(amount, 2)` keeps at least two units recorded after a reduction. The signed counter subtracts the signed argument as written, so subtracting a negative delta increases the count.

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

An arithmetic rejection, whether returned as `Err(observed)` or reported by a panic, means this call made no write. The error or panic reports the value observed by this attempt, not a later value: for example, a decrement rejected at zero can still report `0` even if another thread increments immediately afterward. Concurrent callers may still change the value. If cleanup needs to release a count during destruction, handle the checked error explicitly to avoid unwinding on an underflow.

## Claim one-time work with a flag

Use strong compare-exchange to choose one worker to initialize the service. The caller that changes `false` to `true` proceeds with initialization. Run `cargo run --example boolean_flag` to check that one worker wins under contention. [Boolean flag example](../examples/boolean_flag.rs)

```rust
use qubit_atomic::Atomic;

fn main() {
    let claimed = Atomic::new(false);
    assert_eq!(claimed.compare_exchange(false, true), Ok(false));
    assert_eq!(claimed.compare_exchange(false, true), Err(true));
}
```

`Ok(old)` confirms the transition. `Err(observed)` reports what prevented the exchange. Claiming and completing initialization are separate steps. Use a separate completion state or synchronization primitive if others need to wait for completion. Weak compare-exchange can fail spuriously in a retry loop, so match on the `Result` even when the observed value equals the expected value.

### Maintain a boolean work flag

Use `fetch_set()` and `fetch_clear()` to set and clear a flag unconditionally, or `fetch_not()` to toggle it. Each returns the previous state. For example, request workers can set a refresh flag, and a background worker can claim and clear it with `fetch_clear()`. The logical `fetch_and`, `fetch_or`, and `fetch_xor` methods also return the previous state.

`set_if_false(new)` and `set_if_true(new)` take the value to write and return `Ok(())` on a match or `Err(observed)` otherwise. The new value can equal the expected state. A successful comparison can still perform a same-value write.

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

To select an explicit ordering for a boolean logical operation, call it through `rmw(order)`, for example `flag.rmw(RmwOrder::AcqRel).fetch_and(mask)`. These methods return the old value and still perform an RMW when the value stays the same, preserving the selected ordering.

### Interpret compare-exchange results

Strong compare-exchange fails on an expected-value mismatch. Weak compare-exchange can also fail spuriously and suits a caller prepared to retry. Strong floating-point comparison uses raw bits. Check the returned branch when the method provides one.

| Method | Success | Failure |
| --- | --- | --- |
| `compare_exchange`, `compare_exchange_weak` | `Ok(old)` | `Err(observed)` |
| `compare_set`, `compare_set_weak` | `Ok(())` | `Err(observed)` |
| `compare_and_exchange` | Returns the replaced value directly | Returns the observation directly |
| `compare_and_exchange_weak` | `Ok(old)` | `Err(observed)` |

Use a strong operation for a single attempt and handle the failure. In a retry loop, recompute the candidate using the returned observation to avoid overwriting a concurrent change with a stale candidate. This example shows the loop behind advancing to at least a target. For a high-water mark, `fetch_max` already provides the operation.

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

### Choose an update by its result

| What the caller needs | Method |
| --- | --- |
| The previous or committed value from an unconditional update | `fetch_update` / `update_and_get` |
| An observation when the closure rejects with `None` | `try_fetch_update` returns `Ok(old)` and `try_update_and_get` returns `Ok(new)`. Both return `Err(observed)` on rejection |
| A domain error or a result tied to the successful attempt | `try_update_with` |

Returning the same value as the candidate still attempts a write. A separate load, decision, and store leaves room for another writer. Use one conditional update when the check and the change must commit together.

The closure receives the observation for its current attempt. An unconditional update returns a candidate. A conditional update returns `Some(candidate)` to attempt the write or `None` to reject it. `try_update_with` accepts `Result<(candidate, business_result), business_error>`, as used by the allocator. The example below exercises previous-value, committed-value, and rejected results. Use the return value directly when the application needs the result of this particular operation.

```rust
use qubit_atomic::Atomic;

let batch_size = Atomic::new(2_u64);
assert_eq!(batch_size.fetch_update(|n| n * 2), 2);
assert_eq!(batch_size.update_and_get(|n| n + 1), 5);
assert_eq!(batch_size.try_fetch_update(|n| (n < 6).then_some(6)), Ok(5));
assert_eq!(batch_size.try_update_and_get(|n| (n > 0).then_some(0)), Ok(0));
assert_eq!(batch_size.try_fetch_update(|n| (n > 0).then_some(1)), Err(0));
```

Contention can invalidate a candidate and cause another closure call. A panic in the callback body leaves that attempt uncommitted. A captured-by-value destructor can instead panic after the callback returns normally and its candidate commits; storage then retains the candidate, and the caller cannot infer from the panic whether the write took effect. Writes already made by other calls or by the callback itself remain in effect. A same-value candidate can commit, a rejection ends the call, and a CAS failure can retry with a new observation.

### Choose an ordering for the protocol

| Operation | Default ordering |
| --- | --- |
| Scalar and counter `load` | `Acquire` |
| Scalar `store` | `Release` |
| Scalar read-modify-write and counter updates | `AcqRel`, with `Acquire` on failed CAS |

Use `relaxed()` for read-modify-write on an independent metric or the ID cursor. To publish data through a flag, prepare the data before a release operation and have the reader use an acquire operation that observes the publication. Use `rmw(RmwOrder::…)` or `seq_cst()` when the protocol calls for a different ordering. Loads and stores use methods on the container, such as `load_relaxed()` and `store_seq_cst()`. Reference snapshots use the default synchronization strategy of `arc-swap`.

#### Select explicit load, store, and update orderings

Use scalar `load_relaxed()` / `store_relaxed(value)` when the operation only concerns that storage location. `load_seq_cst()` / `store_seq_cst(value)` participate in the total order of SeqCst operations. For an update, `rmw(order)` borrows an `Rmw<'_, T>` from a scalar or a `CountRmw<'_, T>` from a counter. The `relaxed()` and `seq_cst()` shorthands select the corresponding order. The setting applies to operations through that view. Other calls can still use the container's defaults.

| `RmwOrder` | Successful update | Failed CAS or initial load in a CAS loop |
| --- | --- | --- |
| `Relaxed` | Relaxed | Relaxed |
| `Acquire` | Acquire | Acquire |
| `Release` | Release | Relaxed |
| `AcqRel` | AcqRel | Acquire |
| `SeqCst` | SeqCst | SeqCst |

A failed exchange only reads. With `Release`, the successful write is what can publish earlier writes. This example shows a one-shot publication: the producer writes the payload and sets the flag through a Release swap. The consumer observes that flag with the default Acquire load, then reads the payload. The loop demonstrates ordering. Use a blocking primitive for longer waits.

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

`Rmw` provides generic swap, compare-exchange, and closure updates. Arithmetic and bitwise operations are available according to the concrete scalar type. The counter view preserves the counter's checked operations: `active.relaxed().try_inc_up_to(limit)` still checks capacity.

## Keep one configuration version per request

Store the batch limit and timeout together in an immutable configuration. Load one snapshot per request, then read both fields from it. Use `load_guard()` for short-lived access. Use `load()` to take an owned `Arc<T>`, or `guard.into_arc()` to keep the exact snapshot already observed.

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

A new read gets the new configuration in this example, while the old guard keeps its original snapshot alive. Run `cargo run --example reference` to exercise publication and a rejected edit. `compare_exchange` compares `Arc` allocation identity. `as_arc()` borrows the reference already held by the guard. On a conflict, recompute the edit from the returned snapshot or report a version conflict. Reinstalling the same allocation can make an older expected reference match again. Use a fresh allocation on every publication or track versions when intermediate changes matter. [Reference example](../examples/reference.rs)

`store` publishes directly. `swap` also hands the old snapshot to the caller. Old snapshots survive until their last owner releases them. If a payload destructor can panic, releasing the old value can unwind after publication, and dropping a rejected candidate can unwind before the conflict is returned. The completed publication is not rolled back by a later panic; another write, including one performed by a captured value's destructor, can still change the current snapshot.

### Choose a snapshot publication method

Use `AtomicRef::new(arc)` when you have an `Arc<T>` and `from_value(value)` to allocate the initial snapshot from a `T`. `load()` returns an owned `Arc<T>` suitable for caching or passing to another component. Use `load_guard()` to read fields briefly. Borrow the exact allocation with `guard.as_arc()` for identity comparison, or consume the guard with `into_arc()` to keep an owned reference to that snapshot. Workers sharing the outer container through `Arc::clone` can observe subsequent publications.

| Publication method | Return value and use |
| --- | --- |
| `store(arc)` | Publish unconditionally and return `()`. Use when the caller has already chosen the entire configuration |
| `swap(arc)` | Publish unconditionally and return the replaced `Arc<T>`. Use to retain or control release of the previous snapshot |
| `compare_exchange(&expected, arc)` | Return `Ok(old Arc)` when the identity matches or `Err(observed Arc)` on conflict |
| `fetch_update` / `update_and_get` | Build a candidate from `&Arc<T>` and return the previous or committed snapshot, respectively |
| `try_fetch_update` / `try_update_and_get` | The closure returns `Option<Arc<T>>`. Rejection returns the observed snapshot. Success returns the previous or committed snapshot, respectively |
| `try_update_with` | Have the closure return a candidate and a domain result or a domain error. Use the success value to record information such as the published revision |

This example applies a version rule that a configuration control plane might use. The update checks the requested revision against the snapshot observed on each attempt. Give the observation back to the caller on rejection so it can refresh the configuration or report a conflict.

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

Reference closures can retry too. Build the candidate using the snapshot passed to each attempt. Record the audit event or send a notification after publication. An owned `Arc` or a guard held for a long time also keeps its snapshot alive. Holding one snapshot throughout a request keeps its fields together.

## Update a floating-point metric

`Atomic<f32>` and `Atomic<f64>` provide `fetch_add` and `fetch_sub` for the previous value, and `add_and_get` and `sub_and_get` for the committed value. Express multiplication, scaling, or a range rule in an update closure. Contention can cause arithmetic to be recomputed, and addition order can affect rounding. Choose an application-level aggregation order when the result must be reproducible.

Compare-exchange matches the entire IEEE-754 bit pattern. Positive and negative zero therefore fail to match each other, and NaNs match only when their bits match. Use the `Result` from `compare_exchange` to tell whether the write happened. To enforce a finite-value rule, test `is_finite()` in `try_update_and_get`. Rejection returns the floating-point observation from that attempt.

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

## Migrate from legacy atomic APIs

A value loaded from an atomic and passed to `AtomicRef::new(current.load())` becomes the initial snapshot of a new, independent container. To let several owners observe updates to the same container, wrap that `AtomicRef` in `Arc` and use `Arc::clone` on the outer `Arc`; cloning the loaded payload does not share the container.

For scalar atomics, `as_std_atomic()` borrows the same standard integer or boolean atomic storage, and `as_std_bits()` borrows the integer storage underlying a float. Coordinate direct and wrapper accesses under one ordering protocol. These accessors are not available for every backend; 128-bit values are available only when the target/backend supports them and do not expose these standard-library accessors. Consult the target-specific API for the exact 128-bit accessors and bounds.

## Initialize statics and use target-specific access

The names under `atomic::primitive` are aliases of `Atomic<T>`. Use `new` at runtime and the concrete type's `const_new` for statics. This metric saturates at its maximum value.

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

### Interoperate with standard atomics

Some interfaces accept a reference such as `&std::sync::atomic::AtomicU64`. For scalars backed by a standard-library atomic, `as_std_atomic()` borrows the same storage. For floats, `as_std_bits()` borrows `AtomicU32` for `f32` or `AtomicU64` for `f64`. Coordinate the orderings of direct backend and wrapper calls as part of the same synchronization protocol. Use `to_bits()` / `from_bits()` to convert between float values and their encodings. Arithmetic through the backing integer operates on the encoding itself.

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

## Diagnose failures and decide whether to retry

Distinguish a returned observation, an application error, and a panic. For `Err(observed)` from compare-exchange, recompute from that observation when appropriate. A weak exchange can also fail spuriously. For a checked or bounded update, inspect the observed value, delta, and threshold before retrying. Repeating the same parameters can yield the same rejection. With `try_update_with`, define an application error that carries the reason and any useful observation, such as the allocator's `Unavailable { next }`.

For a panic, check whether it came from counter arithmetic, the callback body, or destruction of a captured value, reference payload, or temporary result. A bounds panic or a panic inside the callback body before commit leaves that attempt uncommitted. If a by-value callback capture panics during destruction after the callback returned normally, the candidate may already be committed; that later panic does not roll back the commit, and another write, including one from the captured value's destructor, may change the current value. After a failed reference CAS, dropping its candidate or previous observation can panic and stop retries. After successful publication, dropping the replaced snapshot can panic before return even though the commit took effect. Use application-level idempotency or recovery rules to decide whether external work is safe to retry. An atomic result covers one container.

## Limits and performance

Each scalar, counter, or reference container coordinates one storage location. Even with `SeqCst`, consecutive loads from separate atomics can observe different moments. Group fields that must agree into one snapshot or protect them with a lock. The application supplies waiting and notification, resource ownership, and cross-process persistence as needed.

This crate requires target support for 8-, 16-, 32-, and 64-bit atomics and pointer-width atomics. `as_std_atomic()` is available only for types backed by a supported standard scalar atomic. Float `as_std_bits()` borrows the standard integer atomic holding its bits (`AtomicU32` or `AtomicU64`), not a floating-point atomic. The 128-bit types use `portable-atomic`, can fall back to locks, and have no standard-library borrow accessor. Reference updates also involve allocation, reference counting, retries, and reclamation. Measure hot paths on the intended target under representative contention, particularly for floating-point arithmetic, checked updates, and snapshot publication.

## Troubleshoot by symptom

| Symptom | What to check |
| --- | --- |
| Allocation or counter update rejected | Use the observation in the result to check the batch, integer boundary, and supplied threshold. Shrink the batch, wait, or return an error according to the application policy |
| A later count differs from the success value | The return value belongs to this commit. A later load may observe another thread's update |
| An update closure runs more than once | Contention can recompute the candidate. Move logging, messaging, and persistence after success |
| A snapshot exchange fails with equal field values | Check whether both references point to the same allocation. Recompute from the observation returned on failure |
| A view has no `load` or `store` | Call the appropriate method on the original container. The view is for read-modify-write |
| A static initializer is ambiguous | Use the concrete alias or qualify the type as in `Atomic::<u64>::const_new(0)` |

## Further reading

- [English README](../README.md)
- [API documentation](https://docs.rs/qubit-atomic)

## Publish and claim a boolean flag

`Atomic<bool>` is useful when one state transition coordinates a flag and nearby
payload data. A producer can store its payload, then publish `true` with a Release
RMW. A consumer that observes the flag with Acquire (or clears it with the
AcqRel default) can use that synchronization to read the payload. This does not
make multiple independent fields an atomic snapshot; use `AtomicRef` or a lock
when they must change together.

```rust
use qubit_atomic::{Atomic, RmwOrder};

let ready = Atomic::new(false);
assert!(!ready.rmw(RmwOrder::Release).fetch_or(true));
assert!(ready.fetch_clear()); // default AcqRel
assert!(!ready.load());       // default Acquire
```

The ordered `fetch_and`, `fetch_or`, `fetch_xor`, `fetch_not`, `fetch_set`, and
`fetch_clear` operations return the value before the operation. `set_if_false(new)` and
`set_if_true(new)` perform one strong compare-exchange: success is `Ok(())`,
while failure is `Err(observed)`. Even when the new value equals the current
value, the requested RMW or compare-exchange still occurs, preserving its
ordering effect.

| Operation | Previous/current value | Default order |
| --- | --- | --- |
| `load()` | observed value | Acquire |
| `store(value)` | no return value | Release |
| `fetch_*`, `swap`, `compare_exchange`, update methods | operation-specific old/new result | AcqRel (CAS failure Acquire) |
| `relaxed()` view | operation-specific result | Relaxed |
| `rmw(RmwOrder::Release)` view | operation-specific result | Release (CAS failure Relaxed) |

Production statics can use `AtomicBool::const_new(false)`. To model interleavings,
use the separate `qubit-atomic-loom` package maintained in the repository's
[`loom/` directory](https://github.com/qubit-ltd/rs-atomic/tree/main/loom),
described in the [Loom guide](https://github.com/qubit-ltd/rs-atomic/blob/main/loom/README.md).
The model package is not shipped in the production crate archive. Production
and model atomics are selected by the caller's build configuration, not a feature
in this crate.

## Check concurrent behavior with Loom

Add Loom as a dev dependency of the application test target and the model package
as a local path dependency while developing in a checkout:

```toml
[dev-dependencies]
loom = "^0.7"
qubit-atomic-loom = { path = "../rs-atomic/loom" }
```

A runnable model keeps all Loom atomics inside `loom::model`. The closure can be
executed repeatedly under different schedules, so it should contain model setup
and assertions rather than external side effects.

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

Run the named example with `cargo +1.100.1 test --locked -p qubit-atomic-loom --test bool_models_tests test_release_or_and_clear_compose_expected_boolean_state -- --exact`; this executes one test.
The package is available from the repository's [`loom/` directory](https://github.com/qubit-ltd/rs-atomic/tree/main/loom),
not in the production crate archive. It declares `publish = false`, so it is not
a crates.io dependency. Production consumers use `qubit-atomic` from crates.io.
Keep Loom out of production dependencies; the root production crate has no Loom
feature or Loom dependency.
See the repository's [Loom README](https://github.com/qubit-ltd/rs-atomic/blob/main/loom/README.md) for the standalone package boundary,
complete type list, raw accessors, pointer safety, and limitations.
