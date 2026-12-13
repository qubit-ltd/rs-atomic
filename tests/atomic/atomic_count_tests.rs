// =============================================================================
//    Copyright (c) 2025 - 2026 Haixing Hu.
//
//    SPDX-License-Identifier: Apache-2.0
//
//    Licensed under the Apache License, Version 2.0.
// =============================================================================

use std::sync::Arc;
use std::thread;

use qubit_atomic::AtomicCount;
use qubit_atomic::AtomicSignedCount;
use qubit_atomic::RmwOrder;

#[test]
fn test_constructors_traits_and_load_orders() {
    #[allow(clippy::declare_interior_mutable_const)]
    const VALUE: AtomicCount = AtomicCount::new(2);
    #[allow(clippy::declare_interior_mutable_const)]
    const ZERO: AtomicCount = AtomicCount::zero();
    let value = VALUE;
    let zero = ZERO;
    assert_eq!(value.load(), 2);
    assert_eq!(zero.load_relaxed(), 0);
    assert_eq!(AtomicCount::default().load_seq_cst(), 0);
    assert_eq!(AtomicCount::from(4).load(), 4);
    assert_eq!(format!("{} {value:?}", VALUE), "2 AtomicCount { value: 2 }");
}

#[test]
fn test_checked_and_bounded_operations_return_new_or_observed_value() {
    let c = AtomicCount::new(6);
    assert_eq!(c.try_add_up_to(4, 10), Ok(10));
    assert_eq!(c.relaxed().try_inc_up_to(10), Err(10));
    assert_eq!(c.try_sub_down_to(10, 0), Ok(0));
    assert_eq!(c.try_dec(), Err(0));
    assert_eq!(c.try_add_up_to(0, 0), Ok(0));
    assert_eq!(c.try_inc_up_to(usize::MAX), Ok(1));
    assert_eq!(AtomicCount::new(usize::MAX).try_add(1), Err(usize::MAX));
}

#[test]
fn test_count_rmw_views_return_committed_values_for_arithmetic() {
    let count = AtomicCount::new(5);
    assert_eq!(count.inc(), 6);
    assert_eq!(count.dec(), 5);
    assert_eq!(count.add(3), 8);
    assert_eq!(count.sub(2), 6);
    assert_eq!(count.load(), 6);

    let count = AtomicCount::new(5);
    let view = count.relaxed();
    assert_eq!(view.inc(), 6);
    assert_eq!(view.dec(), 5);
    assert_eq!(view.add(3), 8);
    assert_eq!(view.sub(2), 6);
    assert_eq!(count.load(), 6);

    let count = AtomicCount::new(5);
    let view = count.seq_cst();
    assert_eq!(view.inc(), 6);
    assert_eq!(view.dec(), 5);
    assert_eq!(view.add(3), 8);
    assert_eq!(view.sub(2), 6);
    assert_eq!(count.load(), 6);

    let count = AtomicCount::new(5);
    let view = count.rmw(RmwOrder::AcqRel);
    assert_eq!(view.inc(), 6);
    assert_eq!(view.dec(), 5);
    assert_eq!(view.add(3), 8);
    assert_eq!(view.sub(2), 6);
    assert_eq!(count.load(), 6);
}

#[test]
fn test_count_rmw_views_check_arithmetic_and_preserve_state_on_rejection() {
    for make_view in [0u8, 1, 2, 3] {
        let count = AtomicCount::new(usize::MAX);
        let result = match make_view {
            0 => count.try_inc(),
            1 => count.relaxed().try_inc(),
            2 => count.seq_cst().try_inc(),
            _ => count.rmw(RmwOrder::SeqCst).try_inc(),
        };
        assert_eq!(result, Err(usize::MAX));
        assert_eq!(count.load(), usize::MAX);

        let count = AtomicCount::new(4);
        let added = match make_view {
            0 => count.try_add(3),
            1 => count.relaxed().try_add(3),
            2 => count.seq_cst().try_add(3),
            _ => count.rmw(RmwOrder::Relaxed).try_add(3),
        };
        assert_eq!(added, Ok(7));
        let subtracted = match make_view {
            0 => count.try_sub(2),
            1 => count.relaxed().try_sub(2),
            2 => count.seq_cst().try_sub(2),
            _ => count.rmw(RmwOrder::Relaxed).try_sub(2),
        };
        assert_eq!(subtracted, Ok(5));
        let rejected_add = match make_view {
            0 => count.try_add(usize::MAX),
            1 => count.relaxed().try_add(usize::MAX),
            2 => count.seq_cst().try_add(usize::MAX),
            _ => count.rmw(RmwOrder::Relaxed).try_add(usize::MAX),
        };
        assert_eq!(rejected_add, Err(5));
        assert_eq!(count.load(), 5);
        let rejected_sub = match make_view {
            0 => count.try_sub(6),
            1 => count.relaxed().try_sub(6),
            2 => count.seq_cst().try_sub(6),
            _ => count.rmw(RmwOrder::Relaxed).try_sub(6),
        };
        assert_eq!(rejected_sub, Err(5));
        assert_eq!(count.load(), 5);

        let count = AtomicCount::zero();
        let rejected = match make_view {
            0 => count.try_dec(),
            1 => count.relaxed().try_dec(),
            2 => count.seq_cst().try_dec(),
            _ => count.rmw(RmwOrder::Release).try_dec(),
        };
        assert_eq!(rejected, Err(0));
        assert_eq!(count.load(), 0);
    }
}

#[test]
fn test_count_rmw_bounded_batch_operations_include_endpoints_and_zero_delta() {
    for view_kind in 0..4 {
        let count = AtomicCount::new(4);
        let at_limit = match view_kind {
            0 => count.try_inc_up_to(5),
            1 => count.relaxed().try_inc_up_to(5),
            2 => count.seq_cst().try_inc_up_to(5),
            _ => count.rmw(RmwOrder::AcqRel).try_inc_up_to(5),
        };
        assert_eq!(at_limit, Ok(5));
        let rejected = match view_kind {
            0 => count.try_inc_up_to(5),
            1 => count.relaxed().try_inc_up_to(5),
            2 => count.seq_cst().try_inc_up_to(5),
            _ => count.rmw(RmwOrder::AcqRel).try_inc_up_to(5),
        };
        assert_eq!(rejected, Err(5));
        assert_eq!(count.load(), 5);

        let count = AtomicCount::new(3);
        let at_floor = match view_kind {
            0 => count.try_dec_down_to(2),
            1 => count.relaxed().try_dec_down_to(2),
            2 => count.seq_cst().try_dec_down_to(2),
            _ => count.rmw(RmwOrder::Release).try_dec_down_to(2),
        };
        assert_eq!(at_floor, Ok(2));
        let rejected = match view_kind {
            0 => count.try_dec_down_to(2),
            1 => count.relaxed().try_dec_down_to(2),
            2 => count.seq_cst().try_dec_down_to(2),
            _ => count.rmw(RmwOrder::Release).try_dec_down_to(2),
        };
        assert_eq!(rejected, Err(2));
        assert_eq!(count.load(), 2);

        let count = AtomicCount::new(7);
        let at_limit = match view_kind {
            0 => count.try_add_up_to(3, 10),
            1 => count.relaxed().try_add_up_to(3, 10),
            2 => count.seq_cst().try_add_up_to(3, 10),
            _ => count.rmw(RmwOrder::AcqRel).try_add_up_to(3, 10),
        };
        assert_eq!(at_limit, Ok(10));
        let zero_delta = match view_kind {
            0 => count.try_add_up_to(0, 10),
            1 => count.relaxed().try_add_up_to(0, 10),
            2 => count.seq_cst().try_add_up_to(0, 10),
            _ => count.rmw(RmwOrder::AcqRel).try_add_up_to(0, 10),
        };
        assert_eq!(zero_delta, Ok(10));
        let above_limit = match view_kind {
            0 => count.try_add_up_to(1, 10),
            1 => count.relaxed().try_add_up_to(1, 10),
            2 => count.seq_cst().try_add_up_to(1, 10),
            _ => count.rmw(RmwOrder::AcqRel).try_add_up_to(1, 10),
        };
        assert_eq!(above_limit, Err(10));
        assert_eq!(count.load(), 10);

        let count = AtomicCount::new(5);
        let at_floor = match view_kind {
            0 => count.try_sub_down_to(3, 2),
            1 => count.relaxed().try_sub_down_to(3, 2),
            2 => count.seq_cst().try_sub_down_to(3, 2),
            _ => count.rmw(RmwOrder::Release).try_sub_down_to(3, 2),
        };
        assert_eq!(at_floor, Ok(2));
        let zero_delta = match view_kind {
            0 => count.try_sub_down_to(0, 2),
            1 => count.relaxed().try_sub_down_to(0, 2),
            2 => count.seq_cst().try_sub_down_to(0, 2),
            _ => count.rmw(RmwOrder::Release).try_sub_down_to(0, 2),
        };
        assert_eq!(zero_delta, Ok(2));
        let below_floor = match view_kind {
            0 => count.try_sub_down_to(1, 2),
            1 => count.relaxed().try_sub_down_to(1, 2),
            2 => count.seq_cst().try_sub_down_to(1, 2),
            _ => count.rmw(RmwOrder::Release).try_sub_down_to(1, 2),
        };
        assert_eq!(below_floor, Err(2));
        assert_eq!(count.load(), 2);

        let overflow = AtomicCount::new(usize::MAX - 1);
        let result = match view_kind {
            0 => overflow.try_add_up_to(2, usize::MAX),
            1 => overflow.relaxed().try_add_up_to(2, usize::MAX),
            2 => overflow.seq_cst().try_add_up_to(2, usize::MAX),
            _ => overflow.rmw(RmwOrder::SeqCst).try_add_up_to(2, usize::MAX),
        };
        assert_eq!(result, Err(usize::MAX - 1));
        assert_eq!(overflow.load(), usize::MAX - 1);

        let underflow = AtomicCount::new(1);
        let result = match view_kind {
            0 => underflow.try_sub_down_to(2, 0),
            1 => underflow.relaxed().try_sub_down_to(2, 0),
            2 => underflow.seq_cst().try_sub_down_to(2, 0),
            _ => underflow.rmw(RmwOrder::SeqCst).try_sub_down_to(2, 0),
        };
        assert_eq!(result, Err(1));
        assert_eq!(underflow.load(), 1);
    }
}

#[test]
fn test_count_rmw_panics_at_arithmetic_boundaries_without_writing() {
    let count = AtomicCount::new(usize::MAX);
    assert!(std::panic::catch_unwind(|| count.seq_cst().inc()).is_err());
    assert_eq!(count.load(), usize::MAX);

    let count = AtomicCount::new(0);
    assert!(std::panic::catch_unwind(|| count.rmw(RmwOrder::AcqRel).dec()).is_err());
    assert_eq!(count.load(), 0);

    let count = AtomicCount::new(usize::MAX);
    assert!(std::panic::catch_unwind(|| count.relaxed().add(1)).is_err());
    assert_eq!(count.load(), usize::MAX);

    let count = AtomicCount::zero();
    assert!(std::panic::catch_unwind(|| count.rmw(RmwOrder::Relaxed).sub(1)).is_err());
    assert_eq!(count.load(), 0);
}

#[test]
fn test_panicking_overflow_does_not_write() {
    let c = AtomicCount::new(usize::MAX);
    assert!(std::panic::catch_unwind(|| c.inc()).is_err());
    assert_eq!(c.load(), usize::MAX);
    let c = AtomicCount::zero();
    assert!(std::panic::catch_unwind(|| c.dec()).is_err());
    assert_eq!(c.load(), 0);
}

#[test]
fn test_exactly_one_concurrent_decrement_observes_transition_to_zero() {
    let count = Arc::new(AtomicCount::new(1));
    let workers: Vec<_> = (0..8)
        .map(|_| {
            let count = Arc::clone(&count);
            thread::spawn(move || count.try_dec() == Ok(0))
        })
        .collect();
    let mut transitions = 0;
    for worker in workers {
        transitions += usize::from(worker.join().unwrap());
    }
    assert_eq!(transitions, 1);
}

#[test]
fn test_drop_path_handles_failed_decrement_without_panicking() {
    struct Guard<'a>(&'a AtomicCount);
    impl Drop for Guard<'_> {
        fn drop(&mut self) {
            if let Err(observed) = self.0.try_dec() {
                let _diagnostic = observed;
            }
        }
    }
    let count = AtomicCount::zero();
    let _guard = Guard(&count);
}

#[test]
fn test_signed_counter_can_decrement_below_zero() {
    assert_eq!(AtomicSignedCount::zero().try_dec(), Ok(-1));
}

#[test]
fn test_dynamic_threshold_is_sampled_for_each_bounded_update() {
    let limit = std::sync::atomic::AtomicUsize::new(8);
    let count = AtomicCount::new(7);
    let sampled = limit.load(std::sync::atomic::Ordering::Acquire);
    assert_eq!(count.try_inc_up_to(sampled), Ok(8));
    limit.store(5, std::sync::atomic::Ordering::Release);
    let sampled = limit.load(std::sync::atomic::Ordering::Acquire);
    assert_eq!(count.try_inc_up_to(sampled), Err(8));
    assert_eq!(count.try_dec_down_to(0), Ok(7));
}

#[test]
fn test_concurrent_increment_and_decrement_stress_preserves_total() {
    const THREADS: usize = 8;
    const ITERATIONS: usize = 1_000;
    let count = Arc::new(AtomicCount::zero());
    let mut workers = Vec::new();

    for _ in 0..THREADS {
        let count = Arc::clone(&count);
        workers.push(thread::spawn(move || {
            for _ in 0..ITERATIONS {
                count.inc();
            }
        }));
    }
    for worker in workers {
        worker.join().expect("increment worker should finish");
    }
    assert_eq!(count.load(), THREADS * ITERATIONS);

    let mut workers = Vec::new();
    for _ in 0..THREADS {
        let count = Arc::clone(&count);
        workers.push(thread::spawn(move || {
            for _ in 0..ITERATIONS {
                count.dec();
            }
        }));
    }
    for worker in workers {
        worker.join().expect("decrement worker should finish");
    }
    assert_eq!(count.load(), 0);
}

#[test]
fn test_concurrent_inc_returns_linearized_values() {
    let counter = Arc::new(AtomicCount::zero());
    let mut handles = Vec::new();

    for _ in 0..2 {
        let counter = Arc::clone(&counter);
        handles.push(thread::spawn(move || counter.inc()));
    }

    let mut results = handles
        .into_iter()
        .map(|handle| handle.join().expect("counter increment thread should not panic"))
        .collect::<Vec<_>>();
    results.sort_unstable();

    assert_eq!(results, [1, 2]);
    assert_eq!(counter.load(), 2);
}

#[test]
fn test_concurrent_try_dec_from_one_has_one_success() {
    let counter = Arc::new(AtomicCount::new(1));
    let mut handles = Vec::new();

    for _ in 0..2 {
        let counter = Arc::clone(&counter);
        handles.push(thread::spawn(move || counter.try_dec()));
    }

    let mut results = handles
        .into_iter()
        .map(|handle| handle.join().expect("counter decrement thread should not panic"))
        .collect::<Vec<_>>();
    results.sort_unstable();

    assert_eq!(results, [Ok(0), Err(0)]);
    assert_eq!(counter.load(), 0);
}

#[test]
fn test_concurrent_try_dec_from_two_has_one_zero_transition() {
    let counter = Arc::new(AtomicCount::new(2));
    let mut handles = Vec::new();

    for _ in 0..2 {
        let counter = Arc::clone(&counter);
        handles.push(thread::spawn(move || counter.try_dec()));
    }

    let mut results = handles
        .into_iter()
        .map(|handle| handle.join().expect("counter decrement thread should not panic"))
        .collect::<Vec<_>>();
    results.sort_unstable();

    assert_eq!(results, [Ok(0), Ok(1)]);
    assert_eq!(results.iter().filter(|result| **result == Ok(0)).count(), 1);
    assert_eq!(counter.load(), 0);
}
