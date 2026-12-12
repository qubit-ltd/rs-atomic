// =============================================================================
//    Copyright (c) 2025 - 2026 Haixing Hu.
//
//    SPDX-License-Identifier: Apache-2.0
//
//    Licensed under the Apache License, Version 2.0.
// =============================================================================

use qubit_atomic::Atomic;

#[test]
fn test_bool_atomic_operations() {
    let value = Atomic::new(false);
    assert!(!value.fetch_set());
    assert!(value.load());
    assert!(value.fetch_clear());
    assert!(!value.load());
    assert!(!value.fetch_not());
    assert!(value.fetch_and(false));
    assert!(!value.fetch_or(true));
    assert!(value.fetch_xor(true));
    assert!(!value.load());
}

#[test]
fn test_bool_compare_and_set_helpers() {
    let value = Atomic::new(false);
    assert!(value.set_if_false(true).is_ok());
    assert_eq!(value.set_if_false(false), Err(true));
    assert!(value.set_if_true(false).is_ok());
    assert_eq!(value.set_if_true(true), Err(false));
}
