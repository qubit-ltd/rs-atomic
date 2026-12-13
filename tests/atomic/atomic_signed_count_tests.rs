// =============================================================================
//    Copyright (c) 2025 - 2026 Haixing Hu.
//
//    SPDX-License-Identifier: Apache-2.0
//
//    Licensed under the Apache License, Version 2.0.
// =============================================================================

use std::panic::AssertUnwindSafe;
use std::panic::catch_unwind;
use std::sync::Arc;
use std::thread;

use qubit_atomic::AtomicSignedCount;

static CONST_INITIALIZED_COUNTER: AtomicSignedCount = AtomicSignedCount::new(-42);
static CONST_INITIALIZED_ZERO_COUNTER: AtomicSignedCount = AtomicSignedCount::zero();

#[test]
fn test_new_get() {
    let counter = AtomicSignedCount::new(-42);
    assert_eq!(counter.get(), -42);
}

#[test]
fn test_new_is_const() {
    assert_eq!(CONST_INITIALIZED_COUNTER.get(), -42);
}

#[test]
fn test_zero() {
    let counter = AtomicSignedCount::zero();
    assert_eq!(counter.get(), 0);
    assert!(counter.is_zero());
}

#[test]
fn test_zero_is_const() {
    assert_eq!(CONST_INITIALIZED_ZERO_COUNTER.get(), 0);
    assert!(CONST_INITIALIZED_ZERO_COUNTER.is_zero());
}

#[test]
fn test_default() {
    let counter = AtomicSignedCount::default();
    assert_eq!(counter.get(), 0);
}

#[test]
fn test_from() {
    let counter = AtomicSignedCount::from(-9);
    assert_eq!(counter.get(), -9);
}

#[test]
fn test_sign_checks() {
    let positive = AtomicSignedCount::new(1);
    let zero = AtomicSignedCount::zero();
    let negative = AtomicSignedCount::new(-1);

    assert!(positive.is_positive());
    assert!(!positive.is_zero());
    assert!(!positive.is_negative());

    assert!(zero.is_zero());
    assert!(!zero.is_positive());
    assert!(!zero.is_negative());

    assert!(negative.is_negative());
    assert!(!negative.is_zero());
    assert!(!negative.is_positive());
}

#[test]
fn test_inc_returns_new_value() {
    let counter = AtomicSignedCount::zero();

    assert_eq!(counter.inc(), 1);
    assert_eq!(counter.inc(), 2);
    assert_eq!(counter.get(), 2);
}

#[test]
fn test_dec_returns_new_value() {
    let counter = AtomicSignedCount::zero();

    assert_eq!(counter.dec(), -1);
    assert_eq!(counter.dec(), -2);
    assert_eq!(counter.get(), -2);
}

#[test]
fn test_add_positive_delta_returns_new_value() {
    let counter = AtomicSignedCount::new(2);

    assert_eq!(counter.add(3), 5);
    assert_eq!(counter.get(), 5);
}

#[test]
fn test_add_negative_delta_returns_new_value() {
    let counter = AtomicSignedCount::new(2);

    assert_eq!(counter.add(-5), -3);
    assert_eq!(counter.get(), -3);
}

#[test]
fn test_try_add_success() {
    let counter = AtomicSignedCount::new(-2);

    assert_eq!(counter.try_add(5), Some(3));
    assert_eq!(counter.get(), 3);
}

#[test]
fn test_try_add_overflow_keeps_value() {
    let counter = AtomicSignedCount::new(isize::MAX);

    assert_eq!(counter.try_add(1), None);
    assert_eq!(counter.get(), isize::MAX);
}

#[test]
fn test_try_add_underflow_keeps_value() {
    let counter = AtomicSignedCount::new(isize::MIN);

    assert_eq!(counter.try_add(-1), None);
    assert_eq!(counter.get(), isize::MIN);
}

#[test]
fn test_add_overflow_panics() {
    let counter = AtomicSignedCount::new(isize::MAX);
    let panic = catch_unwind(AssertUnwindSafe(|| counter.inc())).expect_err("counter overflow should panic");
    assert_eq!(
        panic.downcast_ref::<String>().map(String::as_str),
        Some("atomic signed counter out of range")
    );
    assert_eq!(counter.get(), isize::MAX);
}

#[test]
fn test_add_underflow_panics() {
    let counter = AtomicSignedCount::new(isize::MIN);
    let panic = catch_unwind(AssertUnwindSafe(|| counter.add(-1))).expect_err("counter underflow should panic");
    assert_eq!(
        panic.downcast_ref::<String>().map(String::as_str),
        Some("atomic signed counter out of range")
    );
    assert_eq!(counter.get(), isize::MIN);
}

#[test]
fn test_sub_positive_delta_returns_new_value() {
    let counter = AtomicSignedCount::new(2);

    assert_eq!(counter.sub(5), -3);
    assert_eq!(counter.get(), -3);
}

#[test]
fn test_sub_negative_delta_returns_new_value() {
    let counter = AtomicSignedCount::new(2);

    assert_eq!(counter.sub(-5), 7);
    assert_eq!(counter.get(), 7);
}

#[test]
fn test_try_sub_success() {
    let counter = AtomicSignedCount::new(2);

    assert_eq!(counter.try_sub(5), Some(-3));
    assert_eq!(counter.get(), -3);
}

#[test]
fn test_try_sub_overflow_keeps_value() {
    let counter = AtomicSignedCount::new(isize::MAX);

    assert_eq!(counter.try_sub(-1), None);
    assert_eq!(counter.get(), isize::MAX);
}

#[test]
fn test_try_sub_underflow_keeps_value() {
    let counter = AtomicSignedCount::new(isize::MIN);

    assert_eq!(counter.try_sub(1), None);
    assert_eq!(counter.get(), isize::MIN);
}

#[test]
fn test_try_sub_minimum_delta() {
    let counter = AtomicSignedCount::new(isize::MIN);

    assert_eq!(counter.try_sub(isize::MIN), Some(0));
    assert_eq!(counter.get(), 0);

    assert_eq!(counter.try_sub(isize::MIN), None);
    assert_eq!(counter.get(), 0);
}

#[test]
fn test_sub_overflow_panics() {
    let counter = AtomicSignedCount::new(isize::MAX);
    let panic = catch_unwind(AssertUnwindSafe(|| counter.sub(-1))).expect_err("counter overflow should panic");
    assert_eq!(
        panic.downcast_ref::<String>().map(String::as_str),
        Some("atomic signed counter out of range")
    );
    assert_eq!(counter.get(), isize::MAX);
}

#[test]
fn test_sub_underflow_panics() {
    let counter = AtomicSignedCount::new(isize::MIN);
    let panic = catch_unwind(AssertUnwindSafe(|| counter.dec())).expect_err("counter underflow should panic");
    assert_eq!(
        panic.downcast_ref::<String>().map(String::as_str),
        Some("atomic signed counter out of range")
    );
    assert_eq!(counter.get(), isize::MIN);
}

#[test]
fn test_debug() {
    let counter = AtomicSignedCount::new(-42);

    assert_eq!(format!("{counter:?}"), "AtomicSignedCount { value: -42 }");
}

#[test]
fn test_display() {
    let counter = AtomicSignedCount::new(-42);

    assert_eq!(format!("{counter}"), "-42");
}

#[test]
fn test_concurrent_add() {
    const THREAD_COUNT: usize = 8;
    const ITERATIONS: usize = 1_000;

    let counter = Arc::new(AtomicSignedCount::zero());
    let mut handles = Vec::with_capacity(THREAD_COUNT);

    for _ in 0..THREAD_COUNT {
        let counter = Arc::clone(&counter);
        handles.push(thread::spawn(move || {
            (0..ITERATIONS).map(|_| counter.add(1)).collect::<Vec<_>>()
        }));
    }

    let mut returned_values = handles
        .into_iter()
        .flat_map(|handle| {
            handle
                .join()
                .expect("signed counter add thread should not panic")
        })
        .collect::<Vec<_>>();
    returned_values.sort_unstable();

    let total_operations = THREAD_COUNT * ITERATIONS;
    assert_eq!(
        returned_values,
        (1..=total_operations as isize).collect::<Vec<_>>()
    );
    assert_eq!(counter.get(), total_operations as isize);
}

#[test]
fn test_concurrent_add_and_sub() {
    const THREAD_COUNT: usize = 8;
    const ITERATIONS: usize = 1_000;

    let counter = Arc::new(AtomicSignedCount::zero());
    let mut handles = Vec::with_capacity(THREAD_COUNT * 2);

    for _ in 0..THREAD_COUNT {
        let counter = Arc::clone(&counter);
        handles.push(thread::spawn(move || {
            for _ in 0..ITERATIONS {
                let _ = counter.add(1);
            }
        }));
    }

    for _ in 0..THREAD_COUNT {
        let counter = Arc::clone(&counter);
        handles.push(thread::spawn(move || {
            for _ in 0..ITERATIONS {
                let _ = counter.sub(1);
            }
        }));
    }

    for handle in handles {
        handle.join().expect("signed counter worker thread should not panic");
    }

    assert_eq!(counter.get(), 0);
    assert!(counter.is_zero());
}
