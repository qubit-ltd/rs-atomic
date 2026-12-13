// =============================================================================
//    Copyright (c) 2025 - 2026 Haixing Hu.
//
//    SPDX-License-Identifier: Apache-2.0
//
//    Licensed under the Apache License, Version 2.0.
// =============================================================================

//! Independent Loom synchronization references for small atomic histories.
//!
//! These models use Loom atomics directly and do not instantiate or validate
//! `qubit-atomic` production code. They cover only the bounded thread schedules
//! and state sizes written here; they make no claim about `std` or `arc-swap`
//! internals, other atomic types, or unbounded executions. The zero-publication
//! model uses at most 100 branch steps and two preemptions.

use loom::model::Builder;
use loom::model::model;
use loom::sync::Arc;
use loom::sync::atomic::AtomicUsize;
use loom::sync::atomic::Ordering;
use loom::thread;

fn add_bounded(value: &AtomicUsize, delta: usize, limit: usize) -> Result<usize, usize> {
    let mut observed = value.load(Ordering::Acquire);
    loop {
        let Some(next) = observed.checked_add(delta).filter(|next| *next <= limit) else {
            return Err(observed);
        };
        match value.compare_exchange_weak(observed, next, Ordering::AcqRel, Ordering::Acquire) {
            Ok(_) => return Ok(observed),
            Err(actual) => observed = actual,
        }
    }
}

fn subtract_bounded(value: &AtomicUsize, delta: usize, floor: usize) -> Result<usize, usize> {
    let mut observed = value.load(Ordering::Acquire);
    loop {
        let Some(next) = observed.checked_sub(delta).filter(|next| *next >= floor) else {
            return Err(observed);
        };
        match value.compare_exchange_weak(observed, next, Ordering::AcqRel, Ordering::Acquire) {
            Ok(_) => return Ok(observed),
            Err(actual) => observed = actual,
        }
    }
}

#[test]
fn test_loom_reference_bounded_add_race_from_six() {
    model(|| {
        let value = Arc::new(AtomicUsize::new(6));
        let left = Arc::clone(&value);
        let right = Arc::clone(&value);
        let a = thread::spawn(move || add_bounded(&left, 3, 10));
        let b = thread::spawn(move || add_bounded(&right, 3, 10));
        let results = [a.join().unwrap(), b.join().unwrap()];
        assert!(results.contains(&Ok(6)));
        assert!(results.contains(&Err(9)));
        assert_eq!(value.load(Ordering::Acquire), 9);
    });
}

#[test]
fn test_loom_reference_competing_decrement_from_one() {
    model(|| {
        let value = Arc::new(AtomicUsize::new(1));
        let left = Arc::clone(&value);
        let right = Arc::clone(&value);
        let a = thread::spawn(move || subtract_bounded(&left, 1, 0));
        let b = thread::spawn(move || subtract_bounded(&right, 1, 0));
        let results = [a.join().unwrap(), b.join().unwrap()];
        assert!(results.contains(&Ok(1)));
        assert!(results.contains(&Err(0)));
        assert_eq!(value.load(Ordering::Acquire), 0);
    });
}

#[test]
fn test_loom_reference_zero_publishes_two_completed_writes() {
    let mut builder = Builder::new();
    builder.preemption_bound = Some(2);
    builder.max_branches = 100;
    builder.check(|| {
        let counter = Arc::new(AtomicUsize::new(2));
        let data = Arc::new([AtomicUsize::new(0), AtomicUsize::new(0)]);
        let mut workers = Vec::new();
        for index in 0..2 {
            let counter = Arc::clone(&counter);
            let data = Arc::clone(&data);
            workers.push(thread::spawn(move || {
                data[index].store(1, Ordering::Relaxed);
                subtract_bounded(&counter, 1, 0)
            }));
        }
        let observed_counter = Arc::clone(&counter);
        let observed_data = Arc::clone(&data);
        let observer = thread::spawn(move || {
            while observed_counter.load(Ordering::Acquire) != 0 {
                thread::yield_now();
            }
            assert_eq!(observed_data[0].load(Ordering::Relaxed), 1);
            assert_eq!(observed_data[1].load(Ordering::Relaxed), 1);
        });
        observer.join().unwrap();
        let results = [workers.remove(0).join().unwrap(), workers.remove(0).join().unwrap()];
        assert!(results.contains(&Ok(1)));
        assert!(results.contains(&Ok(2)));
        assert_eq!(counter.load(Ordering::Acquire), 0);
    });
}

#[test]
fn test_loom_reference_range_allocations_are_disjoint() {
    model(|| {
        let next = Arc::new(AtomicUsize::new(0));
        let left = Arc::clone(&next);
        let right = Arc::clone(&next);
        let a = thread::spawn(move || add_bounded(&left, 3, 10));
        let b = thread::spawn(move || add_bounded(&right, 3, 10));
        let starts = [a.join().unwrap().unwrap(), b.join().unwrap().unwrap()];
        assert_eq!(starts[0].abs_diff(starts[1]), 3);
        assert_eq!(next.load(Ordering::Acquire), 6);
    });
}

#[test]
fn test_loom_reference_weak_cas_retry_preserves_both_increments() {
    model(|| {
        let value = Arc::new(AtomicUsize::new(0));
        let left = Arc::clone(&value);
        let right = Arc::clone(&value);
        let a = thread::spawn(move || add_bounded(&left, 1, 10));
        let b = thread::spawn(move || add_bounded(&right, 1, 10));
        assert!(a.join().unwrap().is_ok());
        assert!(b.join().unwrap().is_ok());
        assert_eq!(value.load(Ordering::Acquire), 2);
    });
}

#[test]
fn test_loom_reference_release_acquire_publishes_payload() {
    model(|| {
        let payload = Arc::new(AtomicUsize::new(0));
        let ready = Arc::new(AtomicUsize::new(0));
        let writer_payload = Arc::clone(&payload);
        let writer_ready = Arc::clone(&ready);
        let writer = thread::spawn(move || {
            writer_payload.store(42, Ordering::Relaxed);
            writer_ready.store(1, Ordering::Release);
        });
        let reader_payload = Arc::clone(&payload);
        let reader_ready = Arc::clone(&ready);
        let reader = thread::spawn(move || {
            while reader_ready.load(Ordering::Acquire) == 0 {
                thread::yield_now();
            }
            assert_eq!(reader_payload.load(Ordering::Relaxed), 42);
        });
        writer.join().unwrap();
        reader.join().unwrap();
    });
}
