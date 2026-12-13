// =============================================================================
//    Copyright (c) 2025 - 2026 Haixing Hu.
//
//    SPDX-License-Identifier: Apache-2.0
//
//    Licensed under the Apache License, Version 2.0.
// =============================================================================
//! Publishes immutable configuration snapshots and handles identity conflicts.

use std::sync::Arc;

use qubit_atomic::AtomicRef;

#[derive(Debug, PartialEq, Eq)]
struct Config {
    generation: u64,
    endpoint: String,
}

fn main() {
    let config = AtomicRef::new(Arc::new(Config {
        generation: 1,
        endpoint: "https://one.invalid".to_owned(),
    }));
    let observed = config.load();
    let replacement = Arc::new(Config {
        generation: 2,
        endpoint: "https://two.invalid".to_owned(),
    });
    assert!(config.compare_exchange(&observed, replacement).is_ok());

    let stale = Arc::new(Config {
        generation: 3,
        endpoint: "https://three.invalid".to_owned(),
    });
    let actual = config.load();
    assert!(config.compare_exchange(&observed, stale).is_err());
    assert_eq!(config.load(), actual);
    let guard = config.load_guard();
    assert_eq!(guard.generation, 2);
}
