// =============================================================================
//    Copyright (c) 2025 - 2026 Haixing Hu.
//
//    SPDX-License-Identifier: Apache-2.0
//
//    Licensed under the Apache License, Version 2.0.
// =============================================================================

use loom::model;
use loom::sync::Arc as LoomArc;
use loom::thread::spawn as loom_spawn;
use qubit_atomic_loom::LoomAtomicIsize;
use qubit_atomic_loom::LoomAtomicUsize;
use qubit_atomic_loom::Ordering;
use qubit_atomic_loom::RmwOrder;

// Reference implementation of the retry loop and ordering policy. These Loom
// tests exercise this model, not the production count entrypoint or delegation.
// Loom's weak-CAS model does not generate spurious failures, so these tests do
// not claim to cover production spurious-failure behavior.
fn reference_try_update_atomic_count_with_ordering<T, L, C, F>(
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

fn loom_increment_once(counter: &LoomAtomicUsize) -> usize {
    reference_try_update_atomic_count_with_ordering(
        |ordering| {
            assert_eq!(ordering, Ordering::Acquire);
            counter.as_loom_atomic().load(Ordering::Acquire)
        },
        |current, next, success, failure| {
            assert_eq!(success, Ordering::AcqRel);
            assert_eq!(failure, Ordering::Acquire);
            counter
                .as_loom_atomic()
                .compare_exchange_weak(current, next, success, failure)
        },
        |current| current.checked_add(1),
    )
    .expect("counter increment should not overflow")
}

fn loom_decrement_once(counter: &LoomAtomicUsize) -> Option<usize> {
    reference_try_update_atomic_count_with_ordering(
        |ordering| {
            assert_eq!(ordering, Ordering::Acquire);
            counter.as_loom_atomic().load(Ordering::Acquire)
        },
        |current, next, success, failure| {
            assert_eq!(success, Ordering::AcqRel);
            assert_eq!(failure, Ordering::Acquire);
            counter
                .as_loom_atomic()
                .compare_exchange_weak(current, next, success, failure)
        },
        |current| current.checked_sub(1),
    )
}

#[test]
fn test_loom_reference_increment_loop_returns_linearized_values_under_contention() {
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
        assert_eq!(counter.as_loom_atomic().load(Ordering::Acquire), 2);
    });
}

#[test]
fn test_loom_reference_decrement_loop_has_exact_results_under_contention() {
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
        assert_eq!(counter.as_loom_atomic().load(Ordering::Acquire), 0);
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
                        state.data[index].as_loom_atomic().store(1, Ordering::Relaxed);
                        let result = reference_try_update_atomic_count_with_ordering(
                            |ordering| state.counter.as_loom_atomic().load(ordering),
                            |current, next, success, failure| {
                                state
                                    .counter
                                    .as_loom_atomic()
                                    .compare_exchange_weak(current, next, success, failure)
                            },
                            |current| current.checked_sub(1),
                        );
                        if result == Some(0) {
                            assert_eq!(state.data[0].as_loom_atomic().load(Ordering::Relaxed), 1);
                            assert_eq!(state.data[1].as_loom_atomic().load(Ordering::Relaxed), 1);
                        }
                        result
                    }));
                }

                let observed_state = LoomArc::clone(&state);
                let observer = loom_spawn(move || {
                    if observed_state.counter.as_loom_atomic().load(Ordering::Acquire) == 0 {
                        assert_eq!(observed_state.data[0].as_loom_atomic().load(Ordering::Relaxed), 1);
                        assert_eq!(observed_state.data[1].as_loom_atomic().load(Ordering::Relaxed), 1);
                    }
                });

                let mut results = handles
                    .into_iter()
                    .map(|handle| handle.join().expect("decrement thread should not panic"))
                    .collect::<Vec<_>>();
                results.sort_unstable();
                observer.join().expect("observer thread should not panic");

                assert_eq!(results, [Some(0), Some(1)]);
                assert_eq!(state.counter.as_loom_atomic().load(Ordering::Acquire), 0);
            });
        }
    };
}

publication_test!(
    test_loom_reference_unsigned_decrements_publish_zero_transition,
    LoomAtomicUsize
);
publication_test!(
    test_loom_reference_signed_decrements_publish_zero_transition,
    LoomAtomicIsize
);
