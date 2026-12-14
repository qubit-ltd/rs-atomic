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

fn multiply<T: AtomicNumber>(a: &Atomic<T>, factor: T) -> T {
    a.fetch_mul(factor)
}

fn divide<T: AtomicNumber>(a: &Atomic<T>, divisor: T) -> T {
    a.fetch_div(divisor)
}

#[test]
fn test_generic_atomic_number_supports_arithmetic_operations() {
    let value = Atomic::new(5_i32);

    assert_eq!(add(&value, 3), 5);
    assert_eq!(subtract(&value, 2), 8);
    assert_eq!(multiply(&value, 4), 6);
    assert_eq!(divide(&value, 3), 24);
    assert_eq!(value.load(), 8);
}
