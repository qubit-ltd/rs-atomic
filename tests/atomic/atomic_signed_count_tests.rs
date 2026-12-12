// =============================================================================
//    Copyright (c) 2025 - 2026 Haixing Hu.
//
//    SPDX-License-Identifier: Apache-2.0
//
//    Licensed under the Apache License, Version 2.0.
// =============================================================================

use std::sync::Arc;
use std::thread;

use qubit_atomic::AtomicSignedCount;
use qubit_atomic::RmwOrder;

#[test]
fn test_constructors_traits_and_sign_checks() {
    #[allow(clippy::declare_interior_mutable_const)]
    const VALUE: AtomicSignedCount = AtomicSignedCount::new(-2);
    #[allow(clippy::declare_interior_mutable_const)]
    const ZERO: AtomicSignedCount = AtomicSignedCount::zero();
    let value = VALUE;
    let zero = ZERO;
    assert!(value.is_negative());
    assert!(AtomicSignedCount::new(1).is_positive());
    assert!(zero.is_zero());
    assert_eq!(AtomicSignedCount::default().load_seq_cst(), 0);
    assert_eq!(AtomicSignedCount::from(-5).load_relaxed(), -5);
    assert_eq!(format!("{} {value:?}", VALUE), "-2 AtomicSignedCount { value: -2 }");
}

#[test]
fn test_checked_arithmetic_accepts_negative_delta_and_reports_observation() {
    let c = AtomicSignedCount::new(3);
    assert_eq!(c.add(-5), -2);
    assert_eq!(c.try_sub(-3), Ok(1));
    assert_eq!(AtomicSignedCount::new(isize::MAX).try_inc(), Err(isize::MAX));
    assert_eq!(AtomicSignedCount::new(isize::MIN).try_dec(), Err(isize::MIN));
    assert_eq!(c.relaxed().try_add(-4), Ok(-3));
}

#[test]
fn test_signed_count_rmw_views_return_committed_values_for_arithmetic() {
    let count = AtomicSignedCount::new(5);
    assert_eq!(count.inc(), 6);
    assert_eq!(count.dec(), 5);
    assert_eq!(count.add(-3), 2);
    assert_eq!(count.sub(-2), 4);
    assert_eq!(count.load(), 4);

    let count = AtomicSignedCount::new(5);
    let view = count.relaxed();
    assert_eq!(view.inc(), 6);
    assert_eq!(view.dec(), 5);
    assert_eq!(view.add(-3), 2);
    assert_eq!(view.sub(-2), 4);
    assert_eq!(count.load(), 4);

    let count = AtomicSignedCount::new(5);
    let view = count.seq_cst();
    assert_eq!(view.inc(), 6);
    assert_eq!(view.dec(), 5);
    assert_eq!(view.add(-3), 2);
    assert_eq!(view.sub(-2), 4);
    assert_eq!(count.load(), 4);

    let count = AtomicSignedCount::new(5);
    let view = count.rmw(RmwOrder::AcqRel);
    assert_eq!(view.inc(), 6);
    assert_eq!(view.dec(), 5);
    assert_eq!(view.add(-3), 2);
    assert_eq!(view.sub(-2), 4);
    assert_eq!(count.load(), 4);
}

#[test]
fn test_signed_count_rmw_views_check_arithmetic_and_preserve_state_on_rejection() {
    for view_kind in 0..4 {
        let count = AtomicSignedCount::new(isize::MAX);
        let increment = match view_kind {
            0 => count.try_inc(),
            1 => count.relaxed().try_inc(),
            2 => count.seq_cst().try_inc(),
            _ => count.rmw(RmwOrder::SeqCst).try_inc(),
        };
        assert_eq!(increment, Err(isize::MAX));
        assert_eq!(count.load(), isize::MAX);

        let count = AtomicSignedCount::new(isize::MIN);
        let decrement = match view_kind {
            0 => count.try_dec(),
            1 => count.relaxed().try_dec(),
            2 => count.seq_cst().try_dec(),
            _ => count.rmw(RmwOrder::Release).try_dec(),
        };
        assert_eq!(decrement, Err(isize::MIN));
        assert_eq!(count.load(), isize::MIN);

        let count = AtomicSignedCount::new(4);
        let added = match view_kind {
            0 => count.try_add(-3),
            1 => count.relaxed().try_add(-3),
            2 => count.seq_cst().try_add(-3),
            _ => count.rmw(RmwOrder::AcqRel).try_add(-3),
        };
        assert_eq!(added, Ok(1));
        let subtracted = match view_kind {
            0 => count.try_sub(-2),
            1 => count.relaxed().try_sub(-2),
            2 => count.seq_cst().try_sub(-2),
            _ => count.rmw(RmwOrder::AcqRel).try_sub(-2),
        };
        assert_eq!(subtracted, Ok(3));
        assert_eq!(count.load(), 3);

        let overflow = match view_kind {
            0 => count.try_add(isize::MAX),
            1 => count.relaxed().try_add(isize::MAX),
            2 => count.seq_cst().try_add(isize::MAX),
            _ => count.rmw(RmwOrder::Relaxed).try_add(isize::MAX),
        };
        assert_eq!(overflow, Err(3));
        assert_eq!(count.load(), 3);
        let underflow = match view_kind {
            0 => count.try_sub(isize::MIN),
            1 => count.relaxed().try_sub(isize::MIN),
            2 => count.seq_cst().try_sub(isize::MIN),
            _ => count.rmw(RmwOrder::Release).try_sub(isize::MIN),
        };
        assert_eq!(underflow, Err(3));
        assert_eq!(count.load(), 3);
    }
}

#[test]
fn test_panicking_boundaries_leave_value_unchanged() {
    for (start, run) in [(isize::MAX, 0usize), (isize::MIN, 1usize)] {
        let c = AtomicSignedCount::new(start);
        let result = std::panic::catch_unwind(|| if run == 0 { c.inc() } else { c.dec() });
        assert!(result.is_err());
        assert_eq!(c.load(), start);
    }

    let count = AtomicSignedCount::new(isize::MAX);
    assert!(std::panic::catch_unwind(|| count.seq_cst().inc()).is_err());
    assert_eq!(count.load(), isize::MAX);

    let count = AtomicSignedCount::new(isize::MIN);
    assert!(std::panic::catch_unwind(|| count.rmw(RmwOrder::AcqRel).dec()).is_err());
    assert_eq!(count.load(), isize::MIN);

    let count = AtomicSignedCount::new(isize::MAX);
    assert!(std::panic::catch_unwind(|| count.relaxed().add(1)).is_err());
    assert_eq!(count.load(), isize::MAX);

    let count = AtomicSignedCount::new(isize::MIN);
    assert!(std::panic::catch_unwind(|| count.rmw(RmwOrder::Relaxed).sub(1)).is_err());
    assert_eq!(count.load(), isize::MIN);
}

#[test]
fn test_concurrent_additions_are_all_committed() {
    let count = Arc::new(AtomicSignedCount::zero());
    let threads: Vec<_> = (0..4)
        .map(|_| {
            let count = Arc::clone(&count);
            thread::spawn(move || {
                for _ in 0..500 {
                    count.inc();
                }
            })
        })
        .collect();
    for handle in threads {
        handle.join().unwrap();
    }
    assert_eq!(count.load(), 2_000);
}

#[test]
fn test_concurrent_signed_add_sub_contention_returns_to_zero() {
    const THREADS: usize = 8;
    const ITERATIONS: usize = 1_000;
    let count = Arc::new(AtomicSignedCount::zero());
    let mut workers = Vec::new();

    for _ in 0..THREADS {
        let count = Arc::clone(&count);
        workers.push(thread::spawn(move || {
            for _ in 0..ITERATIONS {
                count.add(1);
            }
        }));
    }
    for _ in 0..THREADS {
        let count = Arc::clone(&count);
        workers.push(thread::spawn(move || {
            for _ in 0..ITERATIONS {
                count.sub(1);
            }
        }));
    }
    for worker in workers {
        worker.join().expect("signed contention worker should finish");
    }
    assert_eq!(count.load(), 0);
}
