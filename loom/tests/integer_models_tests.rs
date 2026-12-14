// =============================================================================
//    Copyright (c) 2025 - 2026 Haixing Hu.
//
//    SPDX-License-Identifier: Apache-2.0
//
//    Licensed under the Apache License, Version 2.0.
// =============================================================================

use qubit_atomic_loom::LoomAtomicI8;
use qubit_atomic_loom::LoomAtomicI16;
use qubit_atomic_loom::LoomAtomicI32;
use qubit_atomic_loom::LoomAtomicIsize;
use qubit_atomic_loom::LoomAtomicU8;
use qubit_atomic_loom::LoomAtomicU16;
use qubit_atomic_loom::LoomAtomicU32;
use qubit_atomic_loom::LoomAtomicUsize;

macro_rules! integer_contract_tests {
    ($test:ident, $atomic:ident, $ty:ty) => {
        #[test]
        fn $test() {
            loom::model(|| {
                let value = $atomic::new(<$ty>::MAX);
                assert_eq!(value.fetch_add(1), <$ty>::MAX);
                assert_eq!(value.load(), <$ty>::MIN);
                assert_eq!(value.fetch_sub(1), <$ty>::MIN);
                assert_eq!(value.load(), <$ty>::MAX);

                let overflow = $atomic::new(<$ty>::MAX);
                assert_eq!(overflow.try_fetch_add(1), Err(<$ty>::MAX));
                assert_eq!(overflow.load(), <$ty>::MAX);
                assert_eq!(overflow.try_add_and_get(1), Err(<$ty>::MAX));
                assert_eq!(overflow.load(), <$ty>::MAX);
                assert_eq!(overflow.try_fetch_inc(), Err(<$ty>::MAX));
                assert_eq!(overflow.try_inc_and_get(), Err(<$ty>::MAX));

                let underflow = $atomic::new(<$ty>::MIN);
                assert_eq!(underflow.try_fetch_sub(1), Err(<$ty>::MIN));
                assert_eq!(underflow.load(), <$ty>::MIN);
                assert_eq!(underflow.try_sub_and_get(1), Err(<$ty>::MIN));
                assert_eq!(underflow.load(), <$ty>::MIN);
                assert_eq!(underflow.try_fetch_dec(), Err(<$ty>::MIN));
                assert_eq!(underflow.try_dec_and_get(), Err(<$ty>::MIN));

                let checked = $atomic::new(4 as $ty);
                assert_eq!(checked.try_fetch_add(3), Ok(4));
                assert_eq!(checked.load(), 7);
                assert_eq!(checked.try_add_and_get(2), Ok(9));
                assert_eq!(checked.try_inc_and_get(), Ok(10));
                assert_eq!(checked.try_fetch_dec(), Ok(10));
                assert_eq!(checked.try_dec_and_get(), Ok(8));
                assert_eq!(checked.try_fetch_sub(2), Ok(8));
                assert_eq!(checked.load(), 6);

                let saturated_high = $atomic::new(<$ty>::MAX);
                assert_eq!(saturated_high.fetch_saturating_add(1), <$ty>::MAX);
                assert_eq!(saturated_high.load(), <$ty>::MAX);
                let saturated_low = $atomic::new(<$ty>::MIN);
                assert_eq!(saturated_low.fetch_saturating_sub(1), <$ty>::MIN);
                assert_eq!(saturated_low.load(), <$ty>::MIN);
                let saturated_value = $atomic::new(<$ty>::MAX - 1);
                assert_eq!(saturated_value.fetch_saturating_add(1), <$ty>::MAX - 1);
                assert_eq!(saturated_value.load(), <$ty>::MAX);
                assert_eq!(saturated_value.fetch_saturating_add(1), <$ty>::MAX);
                let saturated_value = $atomic::new(<$ty>::MIN + 1);
                assert_eq!(saturated_value.fetch_saturating_sub(1), <$ty>::MIN + 1);
                assert_eq!(saturated_value.load(), <$ty>::MIN);
                assert_eq!(saturated_value.fetch_saturating_sub(1), <$ty>::MIN);
                assert_eq!(saturated_value.load(), <$ty>::MIN);

                let bits = $atomic::new(0b1010 as $ty);
                assert_eq!(bits.fetch_and(0b1100), 0b1010);
                assert_eq!(bits.fetch_or(0b0001), 0b1000);
                assert_eq!(bits.fetch_xor(0b0011), 0b1001);
                assert_eq!(bits.fetch_nand(0), 0b1010);
                assert_eq!(bits.fetch_not(), !0 as $ty);
                assert_eq!(bits.fetch_min(<$ty>::MIN), 0);
                assert_eq!(bits.fetch_max(3), <$ty>::MIN);

                let minimum = $atomic::new(4 as $ty);
                assert_eq!(minimum.fetch_min(2), 4);
                assert_eq!(minimum.load(), 2);
                assert_eq!(minimum.fetch_min(3), 2);
                assert_eq!(minimum.load(), 2);

                let maximum = $atomic::new(4 as $ty);
                assert_eq!(maximum.fetch_max(6), 4);
                assert_eq!(maximum.load(), 6);
                assert_eq!(maximum.fetch_max(5), 6);
                assert_eq!(maximum.load(), 6);

                let value = $atomic::new(5 as $ty);
                assert_eq!(value.add_and_get(0), 5);
                assert_eq!(value.sub_and_get(0), 5);
                assert_eq!(value.inc_and_get(), 6);
                assert_eq!(value.dec_and_get(), 5);
                assert_eq!(value.fetch_inc(), 5);
                assert_eq!(value.fetch_dec(), 6);
                assert_eq!(value.load(), 5);

                let mut value = $atomic::new(5 as $ty);
                let result = value.with_mut(|stored| {
                    *stored += 2;
                    *stored * 3
                });
                assert_eq!(result, 21);
                assert_eq!(value.load(), 7);
                assert_eq!(value.into_inner(), 7);
            });
        }
    };
}

macro_rules! unsigned_integer_contract_tests {
    ($test:ident, $bounded_test:ident, $atomic:ident, $ty:ty) => {
        integer_contract_tests!($test, $atomic, $ty);

        #[test]
        fn $bounded_test() {
            loom::model(|| {
                use qubit_atomic_loom::RmwOrder;

                let value = $atomic::new(2);
                assert_eq!(value.try_fetch_inc_up_to(3), Ok(2));
                assert_eq!(value.load(), 3);
                assert_eq!(value.try_fetch_inc_up_to(3), Err(3));
                assert_eq!(value.try_fetch_add_up_to(2, 5), Ok(3));
                assert_eq!(value.load(), 5);
                assert_eq!(value.try_fetch_add_up_to(1, 5), Err(5));
                assert_eq!(value.try_fetch_dec_down_to(4), Ok(5));
                assert_eq!(value.load(), 4);
                assert_eq!(value.try_fetch_sub_down_to(1, 3), Ok(4));
                assert_eq!(value.load(), 3);
                assert_eq!(value.try_fetch_sub_down_to(1, 3), Err(3));
                assert_eq!(value.load(), 3);

                let overflow = $atomic::new(<$ty>::MAX);
                assert_eq!(overflow.try_fetch_add_up_to(1, <$ty>::MAX), Err(<$ty>::MAX));
                assert_eq!(overflow.load(), <$ty>::MAX);
                let batch_overflow = $atomic::new(<$ty>::MAX);
                assert_eq!(
                    batch_overflow
                        .rmw(RmwOrder::AcqRel)
                        .try_fetch_add_up_to(1, <$ty>::MAX),
                    Err(<$ty>::MAX)
                );
                assert_eq!(batch_overflow.load(), <$ty>::MAX);

                let underflow = $atomic::new(0 as $ty);
                assert_eq!(underflow.try_fetch_sub_down_to(1, 0), Err(0));
                assert_eq!(underflow.load(), 0);
            });
        }
    };
}

macro_rules! signed_bounded_contract_tests {
    ($test:ident, $atomic:ident, $ty:ty) => {
        #[test]
        fn $test() {
            loom::model(|| {
                let increment = $atomic::new(1 as $ty);
                assert_eq!(increment.try_fetch_inc_up_to(2), Ok(1));
                assert_eq!(increment.load(), 2);
                assert_eq!(increment.try_fetch_inc_up_to(2), Err(2));
                assert_eq!(increment.load(), 2);

                let decrement = $atomic::new(-1 as $ty);
                assert_eq!(decrement.try_fetch_dec_down_to(-2), Ok(-1));
                assert_eq!(decrement.load(), -2);
                assert_eq!(decrement.try_fetch_dec_down_to(-2), Err(-2));
                assert_eq!(decrement.load(), -2);

                let across_zero = $atomic::new(-2 as $ty);
                assert_eq!(across_zero.fetch_max(3), -2);
                assert_eq!(across_zero.load(), 3);
                assert_eq!(across_zero.fetch_max(-1), 3);
                assert_eq!(across_zero.load(), 3);

                let overflow = $atomic::new(<$ty>::MAX);
                assert_eq!(overflow.try_fetch_inc_up_to(<$ty>::MAX), Err(<$ty>::MAX));
                assert_eq!(overflow.load(), <$ty>::MAX);
                let underflow = $atomic::new(<$ty>::MIN);
                assert_eq!(underflow.try_fetch_dec_down_to(<$ty>::MIN), Err(<$ty>::MIN));
                assert_eq!(underflow.load(), <$ty>::MIN);
            });
        }
    };
}

integer_contract_tests!(i8_contract, LoomAtomicI8, i8);
integer_contract_tests!(i16_contract, LoomAtomicI16, i16);
integer_contract_tests!(i32_contract, LoomAtomicI32, i32);
integer_contract_tests!(isize_contract, LoomAtomicIsize, isize);
unsigned_integer_contract_tests!(u8_contract, u8_bounded_updates, LoomAtomicU8, u8);
unsigned_integer_contract_tests!(u16_contract, u16_bounded_updates, LoomAtomicU16, u16);
unsigned_integer_contract_tests!(u32_contract, u32_bounded_updates, LoomAtomicU32, u32);
unsigned_integer_contract_tests!(usize_contract, usize_bounded_updates, LoomAtomicUsize, usize);

#[cfg(target_has_atomic = "64")]
use qubit_atomic_loom::LoomAtomicI64;
#[cfg(target_has_atomic = "64")]
use qubit_atomic_loom::LoomAtomicU64;

#[cfg(target_has_atomic = "64")]
integer_contract_tests!(i64_contract, LoomAtomicI64, i64);
#[cfg(target_has_atomic = "64")]
unsigned_integer_contract_tests!(u64_contract, u64_bounded_updates, LoomAtomicU64, u64);

signed_bounded_contract_tests!(i8_bounded_updates, LoomAtomicI8, i8);
signed_bounded_contract_tests!(i16_bounded_updates, LoomAtomicI16, i16);
signed_bounded_contract_tests!(i32_bounded_updates, LoomAtomicI32, i32);
signed_bounded_contract_tests!(isize_bounded_updates, LoomAtomicIsize, isize);
#[cfg(target_has_atomic = "64")]
signed_bounded_contract_tests!(i64_bounded_updates, LoomAtomicI64, i64);

#[test]
fn test_two_threads_increment_and_return_associated_results() {
    loom::model(|| {
        use loom::sync::Arc;
        use loom::thread;

        let value = Arc::new(LoomAtomicUsize::new(0));
        let first = {
            let value = Arc::clone(&value);
            thread::spawn(move || value.fetch_add(1))
        };
        let second = {
            let value = Arc::clone(&value);
            thread::spawn(move || value.fetch_add(1))
        };
        let mut previous = [first.join().unwrap(), second.join().unwrap()];
        previous.sort_unstable();
        assert_eq!(previous, [0, 1]);
        assert_eq!(value.load(), 2);

        let associated_value = Arc::new(LoomAtomicUsize::new(0));
        let first = {
            let value = Arc::clone(&associated_value);
            thread::spawn(move || value.try_update_with(|old| Ok::<_, ()>((old + 1, (old, old + 1)))))
        };
        let second = {
            let value = Arc::clone(&associated_value);
            thread::spawn(move || value.try_update_with(|old| Ok::<_, ()>((old + 1, (old, old + 1)))))
        };
        let mut updates = [first.join().unwrap().unwrap(), second.join().unwrap().unwrap()];
        updates.sort_unstable();
        assert_eq!(updates, [(0, 1), (1, 2)]);
        assert_eq!(associated_value.load(), 2);
    });
}

#[test]
fn test_integer_dispatch_preserves_same_value_native_and_derived_updates() {
    loom::model(|| {
        use qubit_atomic_loom::RmwOrder;

        let value = LoomAtomicUsize::new(7);
        for order in [
            RmwOrder::Relaxed,
            RmwOrder::Acquire,
            RmwOrder::Release,
            RmwOrder::AcqRel,
            RmwOrder::SeqCst,
        ] {
            assert_eq!(value.rmw(order).fetch_add(0), 7);
            assert_eq!(value.load(), 7);
            assert_eq!(value.rmw(order).add_and_get(0), 7);
            assert_eq!(value.load(), 7);
        }
    });
}
