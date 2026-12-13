// =============================================================================
//    Copyright (c) 2025 - 2026 Haixing Hu.
//
//    SPDX-License-Identifier: Apache-2.0
//
//    Licensed under the Apache License, Version 2.0.
// =============================================================================

use qubit_atomic::Atomic;

macro_rules! test_signed_integer_wraps_at_edges {
    ($value_type:ty, $test_name:ident) => {
        #[test]
        fn $test_name() {
            let atomic = Atomic::<$value_type>::new(<$value_type>::MAX);
            assert_eq!(atomic.fetch_add(1), <$value_type>::MAX);
            assert_eq!(atomic.load(), <$value_type>::MIN);

            assert_eq!(atomic.fetch_sub(1), <$value_type>::MIN);
            assert_eq!(atomic.load(), <$value_type>::MAX);
        }
    };
}

test_signed_integer_wraps_at_edges!(i8, test_i8_fetch_add_and_sub_wrap_at_edges);
test_signed_integer_wraps_at_edges!(i16, test_i16_fetch_add_and_sub_wrap_at_edges);
test_signed_integer_wraps_at_edges!(i32, test_i32_fetch_add_and_sub_wrap_at_edges);
test_signed_integer_wraps_at_edges!(i64, test_i64_fetch_add_and_sub_wrap_at_edges);
test_signed_integer_wraps_at_edges!(i128, test_i128_fetch_add_and_sub_wrap_at_edges);
test_signed_integer_wraps_at_edges!(isize, test_isize_fetch_add_and_sub_wrap_at_edges);

#[test]
fn test_i8_checked_add_and_sub_match_i16_reference_for_every_input_and_delta() {
    for input in i8::MIN..=i8::MAX {
        for delta in i8::MIN..=i8::MAX {
            let atomic = Atomic::<i8>::new(input);
            let sum = i16::from(input) + i16::from(delta);
            let add_result = atomic.try_fetch_add(delta);
            if (i16::from(i8::MIN)..=i16::from(i8::MAX)).contains(&sum) {
                assert_eq!(add_result, Ok(input));
                assert_eq!(atomic.load(), sum as i8);
            } else {
                assert_eq!(add_result, Err(input));
                assert_eq!(atomic.load(), input);
            }

            atomic.store(input);
            let difference = i16::from(input) - i16::from(delta);
            let sub_result = atomic.try_fetch_sub(delta);
            if (i16::from(i8::MIN)..=i16::from(i8::MAX)).contains(&difference) {
                assert_eq!(sub_result, Ok(input));
                assert_eq!(atomic.load(), difference as i8);
            } else {
                assert_eq!(sub_result, Err(input));
                assert_eq!(atomic.load(), input);
            }
        }
    }
}

#[test]
fn test_u8_checked_add_and_sub_match_i16_reference_for_every_input_and_delta() {
    for input in u8::MIN..=u8::MAX {
        for delta in u8::MIN..=u8::MAX {
            let atomic = Atomic::<u8>::new(input);
            let sum = i16::from(input) + i16::from(delta);
            let add_result = atomic.try_fetch_add(delta);
            if sum <= i16::from(u8::MAX) {
                assert_eq!(add_result, Ok(input));
                assert_eq!(atomic.load(), sum as u8);
            } else {
                assert_eq!(add_result, Err(input));
                assert_eq!(atomic.load(), input);
            }

            atomic.store(input);
            let difference = i16::from(input) - i16::from(delta);
            let sub_result = atomic.try_fetch_sub(delta);
            if difference >= 0 {
                assert_eq!(sub_result, Ok(input));
                assert_eq!(atomic.load(), difference as u8);
            } else {
                assert_eq!(sub_result, Err(input));
                assert_eq!(atomic.load(), input);
            }
        }
    }
}

#[test]
fn test_signed_minimum_minus_minimum_is_zero() {
    let atomic = Atomic::<i8>::new(i8::MIN);
    assert_eq!(atomic.try_fetch_sub(i8::MIN), Ok(i8::MIN));
    assert_eq!(atomic.load(), 0);
}
