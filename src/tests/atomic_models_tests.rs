// =============================================================================
//    Copyright (c) 2025 - 2026 Haixing Hu.
//
//    SPDX-License-Identifier: Apache-2.0
//
//    Licensed under the Apache License, Version 2.0.
// =============================================================================

use loom::model::Builder;
use loom::model::model;
use loom::sync::Arc;
use loom::sync::atomic::AtomicUsize;
use loom::sync::atomic::Ordering;
use loom::thread;

use crate::atomic::rmw_order::RmwOrder;
use crate::atomic::transition::add_up_to;
use crate::atomic::transition::sub_down_to;

// The publication case bounds Loom to 100 branch steps and two preemptions;
// these small histories do not model unbounded executions.

fn add_once(value: &AtomicUsize, delta: usize, limit: usize) -> Result<usize, usize> {
    let (success, failure) = RmwOrder::AcqRel.pair();
    let mut old = value.load(failure);
    loop {
        let Some(next) = add_up_to(old, delta, limit) else {
            return Err(old);
        };
        match value.compare_exchange_weak(old, next, success, failure) {
            Ok(_) => return Ok(old),
            Err(actual) => old = actual,
        }
    }
}

fn sub_once(value: &AtomicUsize, delta: usize, floor: usize) -> Result<usize, usize> {
    let (success, failure) = RmwOrder::AcqRel.pair();
    let mut old = value.load(failure);
    loop {
        let Some(next) = sub_down_to(old, delta, floor) else {
            return Err(old);
        };
        match value.compare_exchange_weak(old, next, success, failure) {
            Ok(_) => return Ok(old),
            Err(actual) => old = actual,
        }
    }
}

#[test]
fn test_bounded_add_race_from_six_has_one_winner() {
    model(|| {
        let value = Arc::new(AtomicUsize::new(6));
        let left = Arc::clone(&value);
        let right = Arc::clone(&value);
        let a = thread::spawn(move || add_once(&left, 3, 10));
        let b = thread::spawn(move || add_once(&right, 3, 10));
        let results = [a.join().unwrap(), b.join().unwrap()];
        assert!(results.contains(&Ok(6)));
        assert!(results.contains(&Err(9)));
        assert_eq!(value.load(Ordering::Acquire), 9);
    });
}

#[test]
fn test_competing_decrements_from_one_cannot_underflow() {
    model(|| {
        let value = Arc::new(AtomicUsize::new(1));
        let left = Arc::clone(&value);
        let right = Arc::clone(&value);
        let a = thread::spawn(move || sub_once(&left, 1, 0));
        let b = thread::spawn(move || sub_once(&right, 1, 0));
        let results = [a.join().unwrap(), b.join().unwrap()];
        assert!(results.contains(&Ok(1)));
        assert!(results.contains(&Err(0)));
        assert_eq!(value.load(Ordering::Acquire), 0);
    });
}

#[test]
fn test_zero_after_last_decrement_publishes_both_writes() {
    let mut builder = Builder::new();
    builder.preemption_bound = Some(2);
    builder.max_branches = 100;
    builder.check(|| {
        let count = Arc::new(AtomicUsize::new(2));
        let data = Arc::new([AtomicUsize::new(0), AtomicUsize::new(0)]);
        let mut workers = Vec::new();
        for index in 0..2 {
            let count = Arc::clone(&count);
            let data = Arc::clone(&data);
            workers.push(thread::spawn(move || {
                data[index].store(1, Ordering::Relaxed);
                sub_once(&count, 1, 0)
            }));
        }
        let observed_count = Arc::clone(&count);
        let observed_data = Arc::clone(&data);
        let observer = thread::spawn(move || {
            while observed_count.load(Ordering::Acquire) != 0 {
                thread::yield_now();
            }
            assert_eq!(observed_data[0].load(Ordering::Relaxed), 1);
            assert_eq!(observed_data[1].load(Ordering::Relaxed), 1);
        });
        observer.join().unwrap();
        let results = [workers.remove(0).join().unwrap(), workers.remove(0).join().unwrap()];
        assert!(results.contains(&Ok(1)));
        assert!(results.contains(&Ok(2)));
        assert_eq!(count.load(Ordering::Acquire), 0);
    });
}

#[test]
fn test_competing_range_allocations_do_not_overlap() {
    model(|| {
        let next = Arc::new(AtomicUsize::new(0));
        let first = Arc::clone(&next);
        let second = Arc::clone(&next);
        let a = thread::spawn(move || add_once(&first, 3, 10));
        let b = thread::spawn(move || add_once(&second, 3, 10));
        let starts = [a.join().unwrap().unwrap(), b.join().unwrap().unwrap()];
        assert_eq!(starts[0].abs_diff(starts[1]), 3);
        assert_eq!(next.load(Ordering::Acquire), 6);
    });
}

#[test]
fn test_weak_cas_retries_after_competing_increment() {
    model(|| {
        let value = Arc::new(AtomicUsize::new(0));
        let a_value = Arc::clone(&value);
        let b_value = Arc::clone(&value);
        let a = thread::spawn(move || add_once(&a_value, 1, 10));
        let b = thread::spawn(move || add_once(&b_value, 1, 10));
        assert!(a.join().unwrap().is_ok());
        assert!(b.join().unwrap().is_ok());
        assert_eq!(value.load(Ordering::Acquire), 2);
    });
}
