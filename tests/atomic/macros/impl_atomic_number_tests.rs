// =============================================================================
//    Copyright (c) 2025 - 2026 Haixing Hu.
//
//    SPDX-License-Identifier: Apache-2.0
//
//    Licensed under the Apache License, Version 2.0.
// =============================================================================

use qubit_atomic::Atomic;

#[test]
fn test_integer_number_arithmetic_remains_available() {
    let atomic = Atomic::<i64>::new(10);

    assert_eq!(atomic.fetch_add(5), 10);
    assert_eq!(atomic.load(), 15);
    assert_eq!(atomic.fetch_sub(3), 15);
    assert_eq!(atomic.load(), 12);
    assert_eq!(atomic.add_and_get(4), 16);
    assert_eq!(atomic.sub_and_get(2), 14);
    assert_eq!(atomic.load(), 14);
}

#[test]
fn test_rmw_integer_number_arithmetic_uses_view_ordering() {
    let atomic = Atomic::<i64>::new(10);

    assert_eq!(atomic.relaxed().fetch_add(5), 10);
    assert_eq!(atomic.relaxed().fetch_sub(3), 15);
    assert_eq!(atomic.relaxed().add_and_get(4), 16);
    assert_eq!(atomic.relaxed().sub_and_get(2), 14);
    assert_eq!(atomic.load(), 14);
}
