// =============================================================================
//    Copyright (c) 2025 - 2026 Haixing Hu.
//
//    SPDX-License-Identifier: Apache-2.0
//
//    Licensed under the Apache License, Version 2.0.
// =============================================================================

use qubit_atomic::Atomic;

#[test]
fn test_numeric_and_bit_contracts() {
    let x = Atomic::new(u8::MAX);
    assert_eq!(x.fetch_add(1), u8::MAX);
    assert_eq!(x.sub_and_get(1), u8::MAX);

    let b = Atomic::new(false);
    assert!(!b.fetch_set());
    assert!(b.fetch_not());
}

#[test]
fn test_integer_wrapping_and_new_value_operations() {
    let value = Atomic::<i8>::new(i8::MAX);
    assert_eq!(value.fetch_add(1), i8::MAX);
    assert_eq!(value.load(), i8::MIN);
    assert_eq!(value.fetch_inc(), i8::MIN);
    assert_eq!(value.fetch_dec(), i8::MIN.wrapping_add(1));
    assert_eq!(value.add_and_get(-1), i8::MAX);
    assert_eq!(value.sub_and_get(1), i8::MAX - 1);
    assert_eq!(value.inc_and_get(), i8::MAX);
    assert_eq!(value.dec_and_get(), i8::MAX - 1);
}

#[test]
fn test_integer_bit_masks_and_extremes() {
    let value = Atomic::<u8>::new(0b1010_0101);
    assert_eq!(value.fetch_and(0b1111_0000), 0b1010_0101);
    assert_eq!(value.load(), 0b1010_0000);
    assert_eq!(value.fetch_or(0b0000_1111), 0b1010_0000);
    assert_eq!(value.fetch_xor(0b1111_0000), 0b1010_1111);
    assert_eq!(value.fetch_not(), 0b0101_1111);
    assert_eq!(value.fetch_min(0), 0b1010_0000);
    assert_eq!(value.fetch_max(u8::MAX), 0);
    assert_eq!(value.load(), u8::MAX);
}

#[test]
fn test_integer_rmw_view_matches_default_return_direction() {
    let value = Atomic::<u8>::new(u8::MAX);
    assert_eq!(value.fetch_add(1), u8::MAX);
    assert_eq!(value.relaxed().fetch_add(1), 0);
    assert_eq!(value.relaxed().sub_and_get(1), 0);

    let bits = Atomic::<u8>::new(0b1010);
    assert_eq!(bits.fetch_or(0b0101), 0b1010);
    assert_eq!(bits.relaxed().fetch_xor(0b0011), 0b1111);
    assert_eq!(bits.relaxed().fetch_min(8), 0b1100);
    assert_eq!(bits.relaxed().fetch_max(15), 8);
    assert_eq!(bits.load(), 15);
}

#[test]
fn test_integer_rmw_increment_and_decrement_return_committed_value() {
    let value = Atomic::<i32>::new(40);

    assert_eq!(value.relaxed().inc_and_get(), 41);
    assert_eq!(value.load(), 41);
    assert_eq!(value.relaxed().dec_and_get(), 40);
    assert_eq!(value.load(), 40);
}
