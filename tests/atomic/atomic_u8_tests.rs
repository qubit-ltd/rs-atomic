// =============================================================================
//    Copyright (c) 2025 - 2026 Haixing Hu.
//
//    SPDX-License-Identifier: Apache-2.0
//
//    Licensed under the Apache License, Version 2.0.
// =============================================================================

test_atomic_integer!(u8, atomic_u8_tests);

#[test]
fn test_bounded_unsigned_updates_are_all_or_nothing() {
    use qubit_atomic::Atomic;

    let atomic = Atomic::<u8>::new(8);
    assert_eq!(atomic.try_fetch_add_up_to(3, 10), Err(8));
    assert_eq!(atomic.load(), 8);
    assert_eq!(atomic.try_fetch_add_up_to(2, 10), Ok(8));
    assert_eq!(atomic.load(), 10);
    assert_eq!(atomic.try_fetch_add_up_to(0, 9), Err(10));
    assert_eq!(atomic.try_fetch_inc_up_to(10), Err(10));
    assert_eq!(atomic.try_fetch_sub_down_to(2, 8), Ok(10));
    assert_eq!(atomic.load(), 8);
    assert_eq!(atomic.try_fetch_sub_down_to(0, 9), Err(8));
    assert_eq!(atomic.fetch_saturating_add(u8::MAX), 8);
    assert_eq!(atomic.load(), u8::MAX);
    assert_eq!(atomic.try_fetch_inc(), Err(u8::MAX));

    let atomic = Atomic::<u8>::new(8);
    assert_eq!(atomic.relaxed().try_fetch_add_up_to(2, 10), Ok(8));
    assert_eq!(atomic.relaxed().try_fetch_sub_down_to(2, 8), Ok(10));
    assert_eq!(atomic.load(), 8);

    let atomic = Atomic::<u8>::new(0);
    assert_eq!(atomic.try_fetch_sub_down_to(1, 0), Err(0));
    assert_eq!(atomic.try_fetch_add_up_to(0, 0), Ok(0));
}
