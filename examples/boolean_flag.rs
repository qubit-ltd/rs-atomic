// =============================================================================
//    Copyright (c) 2025 - 2026 Haixing Hu.
//
//    SPDX-License-Identifier: Apache-2.0
//
//    Licensed under the Apache License, Version 2.0.
// =============================================================================
//! Uses compare-and-exchange to elect one worker for a one-time action.

use qubit_atomic::Atomic;
use std::sync::Arc;
use std::thread;

fn main() {
    let claimed = Arc::new(Atomic::new(false));
    let mut workers = Vec::new();
    for _ in 0..8 {
        let claimed = Arc::clone(&claimed);
        workers.push(thread::spawn(move || {
            claimed.compare_exchange(false, true).is_ok()
        }));
    }
    let winners = workers
        .into_iter()
        .map(|worker| worker.join().expect("worker completes"))
        .filter(|won| *won)
        .count();
    assert_eq!(winners, 1);
    assert!(claimed.load());
}
