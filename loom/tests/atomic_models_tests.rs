// =============================================================================
//    Copyright (c) 2025 - 2026 Haixing Hu.
//
//    SPDX-License-Identifier: Apache-2.0
//
//    Licensed under the Apache License, Version 2.0.
// =============================================================================

use loom::model;
use loom::sync::atomic::AtomicBool;
use loom::sync::atomic::AtomicUsize;
use loom::sync::atomic::Ordering;
use loom::sync::Arc;
use loom::thread::spawn;
use loom::thread::yield_now;

struct CountPublicationState {
    counter: AtomicUsize,
    data: [AtomicUsize; 2],
}

/// Models a checked decrement independently to verify Loom publication.
fn decrement_once(counter: &AtomicUsize) -> usize {
    let mut current = counter.load(Ordering::Acquire);
    loop {
        let next = current
            .checked_sub(1)
            .expect("count must remain nonnegative");
        match counter.compare_exchange_weak(current, next, Ordering::AcqRel, Ordering::Acquire) {
            Ok(_) => return next,
            Err(actual) => current = actual,
        }
    }
}

#[test]
/// Basic Loom release/acquire example; this does not exercise the production
/// wrapper.
fn test_loom_release_acquire_visibility() {
    model(|| {
        let data = Arc::new(AtomicUsize::new(0));
        let ready = Arc::new(AtomicBool::new(false));

        let data_writer = data.clone();
        let ready_writer = ready.clone();
        let writer = spawn(move || {
            data_writer.store(42, Ordering::Relaxed);
            ready_writer.store(true, Ordering::Release);
        });

        let data_reader = data.clone();
        let ready_reader = ready.clone();
        let reader = spawn(move || {
            while !ready_reader.load(Ordering::Acquire) {
                yield_now();
            }
            assert_eq!(data_reader.load(Ordering::Relaxed), 42);
        });

        writer.join().expect("writer thread panicked");
        reader.join().expect("reader thread panicked");
    });
}

#[test]
fn test_loom_count_zero_publishes_all_completed_data() {
    model(|| {
        let state = Arc::new(CountPublicationState {
            counter: AtomicUsize::new(2),
            data: [AtomicUsize::new(0), AtomicUsize::new(0)],
        });
        let mut handles = Vec::new();
        for index in 0..2 {
            let state = Arc::clone(&state);
            handles.push(spawn(move || {
                state.data[index].store(1, Ordering::Relaxed);
                if decrement_once(&state.counter) == 0 {
                    assert_eq!(state.data[0].load(Ordering::Relaxed), 1);
                    assert_eq!(state.data[1].load(Ordering::Relaxed), 1);
                }
            }));
        }
        let observed_state = Arc::clone(&state);
        let observer = spawn(move || {
            if observed_state.counter.load(Ordering::Acquire) == 0 {
                assert_eq!(observed_state.data[0].load(Ordering::Relaxed), 1);
                assert_eq!(observed_state.data[1].load(Ordering::Relaxed), 1);
            }
        });
        observer.join().expect("observer must finish");
        for handle in handles {
            handle.join().expect("writer must finish");
        }
    });
}
