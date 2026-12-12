// =============================================================================
//    Copyright (c) 2025 - 2026 Haixing Hu.
//
//    SPDX-License-Identifier: Apache-2.0
//
//    Licensed under the Apache License, Version 2.0.
// =============================================================================

test_atomic_integer!(i8, atomic_i8_tests);

#[test]
fn test_signed_bounded_inc_dec_allow_reaching_limits() {
    use qubit_atomic::Atomic;

    let atomic = Atomic::<i8>::new(i8::MAX - 1);
    assert_eq!(atomic.try_fetch_inc_up_to(i8::MAX), Ok(i8::MAX - 1));
    assert_eq!(atomic.try_fetch_inc_up_to(i8::MAX), Err(i8::MAX));
    assert_eq!(atomic.load(), i8::MAX);

    let atomic = Atomic::<i8>::new(i8::MIN + 1);
    assert_eq!(atomic.try_fetch_dec_down_to(i8::MIN), Ok(i8::MIN + 1));
    assert_eq!(atomic.try_fetch_dec_down_to(i8::MIN), Err(i8::MIN));
    assert_eq!(atomic.load(), i8::MIN);

    let atomic = Atomic::<i8>::new(i8::MAX);
    assert_eq!(atomic.try_fetch_inc_up_to(i8::MAX), Err(i8::MAX));
    assert_eq!(atomic.try_fetch_dec_down_to(i8::MAX), Err(i8::MAX));
    assert_eq!(atomic.load(), i8::MAX);
}
