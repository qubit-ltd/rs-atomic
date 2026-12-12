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
