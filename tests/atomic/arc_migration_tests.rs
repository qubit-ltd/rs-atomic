// =============================================================================
//    Copyright (c) 2025 - 2026 Haixing Hu.
//
//    SPDX-License-Identifier: Apache-2.0
//
//    Licensed under the Apache License, Version 2.0.
// =============================================================================

use std::sync::Arc;

use qubit_atomic::AtomicCount;
use qubit_atomic::AtomicRef;
use qubit_atomic::AtomicSignedCount;

use super::support::TestData;

#[test]
fn test_standard_arc_shares_unsigned_count() {
    let count = Arc::new(AtomicCount::new(0));
    let worker = Arc::clone(&count);

    worker.inc();

    assert_eq!(count.load(), 1);
    assert_eq!(Arc::strong_count(&count), 2);
}

#[test]
fn test_standard_arc_shares_signed_count() {
    let count = Arc::new(AtomicSignedCount::new(0));
    let worker = Arc::clone(&count);

    assert_eq!(worker.sub(3), -3);

    assert_eq!(count.load(), -3);
    assert_eq!(Arc::strong_count(&count), 2);
}

#[test]
fn test_standard_arc_shares_reference_replacements() {
    let current = Arc::new(AtomicRef::new(Arc::new(TestData {
        value: 42,
        name: "initial".to_string(),
    })));
    let writer = Arc::clone(&current);

    writer.store(Arc::new(TestData {
        value: 100,
        name: "updated".to_string(),
    }));

    let snapshot = current.load();
    assert_eq!(snapshot.value, 100);
    assert_eq!(snapshot.name, "updated");
    assert_eq!(Arc::strong_count(&current), 2);
}

#[test]
fn test_loaded_snapshot_initializes_independent_reference_container() {
    let current = AtomicRef::new(Arc::new(TestData {
        value: 1,
        name: "one".to_string(),
    }));
    let independent = AtomicRef::new(current.load());

    current.store(Arc::new(TestData {
        value: 2,
        name: "two".to_string(),
    }));

    assert_eq!(current.load().value, 2);
    assert_eq!(independent.load().value, 1);
}
