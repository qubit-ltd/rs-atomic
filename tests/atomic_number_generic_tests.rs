// =============================================================================
//    Copyright (c) 2025 - 2026 Haixing Hu.
//
//    SPDX-License-Identifier: Apache-2.0
//
//    Licensed under the Apache License, Version 2.0.
// =============================================================================

use qubit_atomic::atomic::Atomic;
use qubit_atomic::atomic::AtomicNumber;
use qubit_atomic::atomic::AtomicValue;

fn add<T: AtomicNumber>(a: &Atomic<T>, delta: T) -> T {
    a.fetch_add(delta)
}

fn subtract<T: AtomicNumber>(a: &Atomic<T>, delta: T) -> T {
    a.fetch_sub(delta)
}

fn multiply<T: AtomicNumber>(primitive: &T::Primitive, factor: T) -> T {
    T::fetch_mul(primitive, factor)
}

fn divide<T: AtomicNumber>(primitive: &T::Primitive, divisor: T) -> T {
    T::fetch_div(primitive, divisor)
}

#[test]
fn test_generic_atomic_number_supports_arithmetic_operations() {
    let value = Atomic::new(5_i32);
    let primitive = i32::new_primitive(6);

    assert_eq!(add(&value, 3), 5);
    assert_eq!(subtract(&value, 2), 8);
    assert_eq!(multiply(&primitive, 4), 6);
    assert_eq!(divide(&primitive, 3), 24);
    assert_eq!(primitive.load(), 8);
    assert_eq!(value.load(), 8);
}
