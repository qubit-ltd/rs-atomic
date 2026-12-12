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
fn test_panicking_boundaries_leave_value_unchanged() {
    for (start, run) in [(isize::MAX, 0usize), (isize::MIN, 1usize)] {
        let c = AtomicSignedCount::new(start);
        let result = std::panic::catch_unwind(|| if run == 0 { c.inc() } else { c.dec() });
        assert!(result.is_err());
        assert_eq!(c.load(), start);
    }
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
