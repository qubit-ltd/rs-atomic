// =============================================================================
//    Copyright (c) 2025 - 2026 Haixing Hu.
//
//    SPDX-License-Identifier: Apache-2.0
//
//    Licensed under the Apache License, Version 2.0.
// =============================================================================

use std::cell::Cell;
use std::sync::atomic::Ordering;

use loom::model;
use loom::sync::Arc as LoomArc;
use loom::sync::atomic::AtomicIsize as LoomAtomicIsize;
use loom::sync::atomic::AtomicUsize as LoomAtomicUsize;
use loom::sync::atomic::Ordering as LoomOrdering;
use loom::thread::spawn as loom_spawn;

use crate::RmwOrder;

// Model the native backend retry loop with Loom atomics and the production
// ordering policy.
fn try_update_atomic_count_with_ordering<T, L, C, F>(
    mut load: L,
    mut compare_exchange_weak: C,
    mut update: F,
) -> Option<T>
where
    T: Copy,
    L: FnMut(Ordering) -> T,
    C: FnMut(T, T, Ordering, Ordering) -> Result<T, T>,
    F: FnMut(T) -> Option<T>,
{
    let (success, failure) = RmwOrder::AcqRel.pair();
    let mut current = load(failure);
    loop {
        let next = update(current)?;
        match compare_exchange_weak(current, next, success, failure) {
            Ok(_) => return Some(next),
            Err(actual) => current = actual,
        }
    }
}

struct CountPublicationState<T> {
    counter: T,
    data: [LoomAtomicUsize; 2],
}

fn to_loom_ordering(ordering: Ordering) -> LoomOrdering {
    match ordering {
        Ordering::Relaxed => LoomOrdering::Relaxed,
        Ordering::Acquire => LoomOrdering::Acquire,
        Ordering::AcqRel => LoomOrdering::AcqRel,
        _ => unreachable!("counter forwarding only uses Acquire and AcqRel"),
    }
}

fn loom_increment_once(counter: &LoomAtomicUsize) -> usize {
    try_update_atomic_count_with_ordering(
        |ordering| {
            assert_eq!(ordering, Ordering::Acquire);
            counter.load(LoomOrdering::Acquire)
        },
        |current, next, success, failure| {
            assert_eq!(success, Ordering::AcqRel);
            assert_eq!(failure, Ordering::Acquire);
            counter.compare_exchange_weak(current, next, to_loom_ordering(success), to_loom_ordering(failure))
        },
        |current| current.checked_add(1),
    )
    .expect("counter increment should not overflow")
}

fn loom_decrement_once(counter: &LoomAtomicUsize) -> Option<usize> {
    try_update_atomic_count_with_ordering(
        |ordering| {
            assert_eq!(ordering, Ordering::Acquire);
            counter.load(LoomOrdering::Acquire)
        },
        |current, next, success, failure| {
            assert_eq!(success, Ordering::AcqRel);
            assert_eq!(failure, Ordering::Acquire);
            counter.compare_exchange_weak(current, next, to_loom_ordering(success), to_loom_ordering(failure))
        },
        |current| current.checked_sub(1),
    )
}

#[test]
fn test_update_uses_acquire_load_and_acqrel_success_acquire_failure() {
    let loaded = Cell::new(false);
    let result = try_update_atomic_count_with_ordering(
        |ordering| {
            assert_eq!(ordering, Ordering::Acquire);
            loaded.set(true);
            4_usize
        },
        |current, next, success, failure| {
            assert!(loaded.get(), "CAS must follow the initial load");
            assert_eq!((current, next), (4, 5));
            assert_eq!(success, Ordering::AcqRel);
            assert_eq!(failure, Ordering::Acquire);
            Ok(current)
        },
        |current| current.checked_add(1),
    );

    assert_eq!(result, Some(5));
}

#[test]
fn test_rejected_update_does_not_compare_exchange() {
    let mut cas_calls = 0;
    let result = try_update_atomic_count_with_ordering(
        |_| 0_usize,
        |_, _, _, _| {
            cas_calls += 1;
            Err(0)
        },
        |current| current.checked_sub(1),
    );

    assert_eq!(result, None);
    assert_eq!(cas_calls, 0, "rejected updates must not attempt CAS");
}

#[test]
fn test_weak_cas_failure_recomputes_same_input_then_returns_committed_value() {
    let mut update_inputs = Vec::new();
    let mut cas_calls = 0;
    let result = try_update_atomic_count_with_ordering(
        |ordering| {
            assert_eq!(ordering, Ordering::Acquire);
            1_usize
        },
        |current, next, success, failure| {
            cas_calls += 1;
            assert_eq!((current, next), (1, 2));
            assert_eq!(success, Ordering::AcqRel);
            assert_eq!(failure, Ordering::Acquire);
            if cas_calls == 1 { Err(current) } else { Ok(current) }
        },
        |current| {
            update_inputs.push(current);
            current.checked_add(1)
        },
    );

    assert_eq!(update_inputs, [1, 1]);
    assert_eq!(cas_calls, 2);
    assert_eq!(result, Some(2));
}

#[test]
fn test_loom_competing_increments_return_linearized_values() {
    model(|| {
        let counter = LoomArc::new(LoomAtomicUsize::new(0));
        let first_counter = LoomArc::clone(&counter);
        let first = loom_spawn(move || loom_increment_once(&first_counter));
        let second_counter = LoomArc::clone(&counter);
        let second = loom_spawn(move || loom_increment_once(&second_counter));

        let mut results = [
            first.join().expect("first increment thread should not panic"),
            second.join().expect("second increment thread should not panic"),
        ];
        results.sort_unstable();

        assert_eq!(results, [1, 2]);
        assert_eq!(counter.load(LoomOrdering::Acquire), 2);
    });
}

#[test]
fn test_loom_competing_decrements_from_one_have_exact_results() {
    model(|| {
        let counter = LoomArc::new(LoomAtomicUsize::new(1));
        let first_counter = LoomArc::clone(&counter);
        let first = loom_spawn(move || loom_decrement_once(&first_counter));
        let second_counter = LoomArc::clone(&counter);
        let second = loom_spawn(move || loom_decrement_once(&second_counter));

        let mut results = [
            first.join().expect("first decrement thread should not panic"),
            second.join().expect("second decrement thread should not panic"),
        ];
        results.sort_unstable();

        assert_eq!(results, [None, Some(0)]);
        assert_eq!(counter.load(LoomOrdering::Acquire), 0);
    });
}

macro_rules! publication_test {
    ($name:ident, $atomic:ty) => {
        #[test]
        fn $name() {
            model(|| {
                let state = LoomArc::new(CountPublicationState {
                    counter: <$atomic>::new(2),
                    data: [LoomAtomicUsize::new(0), LoomAtomicUsize::new(0)],
                });
                let mut handles = Vec::new();
                for index in 0..2 {
                    let state = LoomArc::clone(&state);
                    handles.push(loom_spawn(move || {
                        state.data[index].store(1, LoomOrdering::Relaxed);
                        let result = try_update_atomic_count_with_ordering(
                            |ordering| state.counter.load(to_loom_ordering(ordering)),
                            |current, next, success, failure| {
                                state.counter.compare_exchange_weak(
                                    current,
                                    next,
                                    to_loom_ordering(success),
                                    to_loom_ordering(failure),
                                )
                            },
                            |current| current.checked_sub(1),
                        );
                        if result == Some(0) {
                            assert_eq!(state.data[0].load(LoomOrdering::Relaxed), 1);
                            assert_eq!(state.data[1].load(LoomOrdering::Relaxed), 1);
                        }
                        result
                    }));
                }

                let observed_state = LoomArc::clone(&state);
                let observer = loom_spawn(move || {
                    if observed_state.counter.load(LoomOrdering::Acquire) == 0 {
                        assert_eq!(observed_state.data[0].load(LoomOrdering::Relaxed), 1);
                        assert_eq!(observed_state.data[1].load(LoomOrdering::Relaxed), 1);
                    }
                });

                let mut results = handles
                    .into_iter()
                    .map(|handle| handle.join().expect("decrement thread should not panic"))
                    .collect::<Vec<_>>();
                results.sort_unstable();
                observer.join().expect("observer thread should not panic");

                assert_eq!(results, [Some(0), Some(1)]);
                assert_eq!(state.counter.load(LoomOrdering::Acquire), 0);
            });
        }
    };
}

publication_test!(test_loom_unsigned_decrements_publish_zero_transition, LoomAtomicUsize);
publication_test!(test_loom_signed_decrements_publish_zero_transition, LoomAtomicIsize);
