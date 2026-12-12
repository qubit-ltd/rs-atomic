// =============================================================================
//    Copyright (c) 2025 - 2026 Haixing Hu.
//
//    SPDX-License-Identifier: Apache-2.0
//
//    Licensed under the Apache License, Version 2.0.
// =============================================================================

use qubit_atomic::Atomic;

#[test]
fn test_f64_fetch_and_new_value_arithmetic() {
    let value = Atomic::new(1.5_f64);
    assert_eq!(value.fetch_add(2.0), 1.5);
    assert_eq!(value.sub_and_get(1.0), 2.5);
    assert_eq!(value.add_and_get(0.25), 2.75);
    assert_eq!(value.fetch_sub(0.75), 2.75);
    assert_eq!(value.load().to_bits(), 2.0_f64.to_bits());
}

#[test]
fn test_f64_rmw_view_matches_default_return_direction() {
    let value = Atomic::new(1.0_f64);
    assert_eq!(value.fetch_add(2.0), 1.0);
    assert_eq!(value.relaxed().fetch_sub(0.5), 3.0);
    assert_eq!(value.relaxed().add_and_get(1.0), 3.5);
    assert_eq!(value.load().to_bits(), 3.5_f64.to_bits());
}

#[test]
fn test_f64_compare_exchange_uses_exact_bits() {
    let negative_zero = -0.0_f64;
    let value = Atomic::new(negative_zero);
    assert_eq!(
        value.compare_exchange(0.0, 1.0).unwrap_err().to_bits(),
        negative_zero.to_bits(),
    );
    assert_eq!(
        value.compare_exchange(negative_zero, 1.0),
        Ok(negative_zero)
    );

    let nan_a = f64::from_bits(0x7ff8_0000_0000_0001);
    let nan_b = f64::from_bits(0x7ff8_0000_0000_0002);
    value.store(nan_a);
    assert_eq!(
        value.compare_exchange(nan_b, 3.0).unwrap_err().to_bits(),
        nan_a.to_bits()
    );
    assert_eq!(
        value.compare_exchange(nan_a, 3.0).unwrap().to_bits(),
        nan_a.to_bits()
    );
}

#[test]
fn test_f64_arithmetic_handles_infinity_and_unchanged_rounding() {
    let value = Atomic::new(f64::INFINITY);
    assert_eq!(value.add_and_get(1.0), f64::INFINITY);
    assert!(value.sub_and_get(f64::INFINITY).is_nan());

    value.store(1.0);
    assert_eq!(
        value.add_and_get(f64::EPSILON / 4.0).to_bits(),
        1.0_f64.to_bits()
    );
}
