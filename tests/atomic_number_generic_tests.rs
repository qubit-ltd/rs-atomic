// =============================================================================
//    Copyright (c) 2025 - 2026 Haixing Hu.
//
//    SPDX-License-Identifier: Apache-2.0
//
//    Licensed under the Apache License, Version 2.0.
// =============================================================================

use qubit_atomic::atomic::Atomic;
use qubit_atomic::atomic::AtomicNumber;

fn add<T: AtomicNumber>(a: &Atomic<T>, delta: T) -> T {
    a.fetch_add(delta)
}

fn subtract<T: AtomicNumber>(a: &Atomic<T>, delta: T) -> T {
    a.fetch_sub(delta)
}

#[test]
fn test_generic_atomic_number_supports_add_and_subtract() {
    let value = Atomic::new(5_i32);

    assert_eq!(add(&value, 3), 5);
    assert_eq!(subtract(&value, 2), 8);
    assert_eq!(value.load(), 6);
}
