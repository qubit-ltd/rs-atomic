// =============================================================================
//    Copyright (c) 2025 - 2026 Haixing Hu.
//
//    SPDX-License-Identifier: Apache-2.0
//
//    Licensed under the Apache License, Version 2.0.
// =============================================================================

/// Macro to generate comprehensive tests for atomic integer types.
#[macro_export]
macro_rules! test_atomic_integer {
    ($value_type:ty, $test_mod:ident) => {
        mod $test_mod {
            use std::sync::Arc;
            use std::thread;

            use qubit_atomic::Atomic;

            #[test]
            fn test_checked_integer_updates_return_old_or_new_and_reject_overflow() {
                let atomic = Atomic::<$value_type>::new(10);
                assert_eq!(atomic.try_fetch_inc(), Ok(10));
                assert_eq!(atomic.load(), 11);
                assert_eq!(atomic.try_fetch_add(4), Ok(11));
                assert_eq!(atomic.load(), 15);
                assert_eq!(atomic.try_fetch_sub(3), Ok(15));
                assert_eq!(atomic.load(), 12);
                assert_eq!(atomic.try_fetch_dec(), Ok(12));
                assert_eq!(atomic.load(), 11);

                assert_eq!(atomic.try_add_and_get(4), Ok(15));
                assert_eq!(atomic.try_sub_and_get(3), Ok(12));
                assert_eq!(atomic.try_inc_and_get(), Ok(13));
                assert_eq!(atomic.try_dec_and_get(), Ok(12));
                assert_eq!(atomic.load(), 12);

                let maxed = Atomic::<$value_type>::new(<$value_type>::MAX);
                assert_eq!(maxed.try_fetch_inc(), Err(<$value_type>::MAX));
                assert_eq!(maxed.try_fetch_add(1), Err(<$value_type>::MAX));
                assert_eq!(maxed.try_add_and_get(1), Err(<$value_type>::MAX));
                assert_eq!(maxed.try_inc_and_get(), Err(<$value_type>::MAX));
                assert_eq!(maxed.load(), <$value_type>::MAX);

                let mined = Atomic::<$value_type>::new(<$value_type>::MIN);
                assert_eq!(mined.try_fetch_dec(), Err(<$value_type>::MIN));
                assert_eq!(mined.try_fetch_sub(1), Err(<$value_type>::MIN));
                assert_eq!(mined.try_sub_and_get(1), Err(<$value_type>::MIN));
                assert_eq!(mined.try_dec_and_get(), Err(<$value_type>::MIN));
                assert_eq!(mined.load(), <$value_type>::MIN);
            }

            #[test]
            fn test_rmw_checked_and_saturating_sub_updates() {
                let atomic = Atomic::<$value_type>::new(10);
                assert_eq!(atomic.relaxed().try_fetch_inc(), Ok(10));
                assert_eq!(atomic.load(), 11);
                assert_eq!(atomic.relaxed().try_sub_and_get(3), Ok(8));
                assert_eq!(atomic.load(), 8);
                assert_eq!(atomic.relaxed().try_inc_and_get(), Ok(9));
                assert_eq!(atomic.relaxed().try_dec_and_get(), Ok(8));
                assert_eq!(atomic.relaxed().fetch_saturating_sub(1), 8);
                assert_eq!(atomic.load(), 7);

                let atomic = Atomic::<$value_type>::new(<$value_type>::MIN);
                assert_eq!(atomic.relaxed().fetch_saturating_sub(1), <$value_type>::MIN);
                assert_eq!(atomic.load(), <$value_type>::MIN);
                assert_eq!(atomic.relaxed().try_fetch_dec(), Err(<$value_type>::MIN));
                assert_eq!(atomic.relaxed().try_sub_and_get(1), Err(<$value_type>::MIN));
                assert_eq!(atomic.load(), <$value_type>::MIN);
            }

            #[test]
            fn test_bounded_increment_and_decrement_default_and_rmw_paths() {
                let atomic = Atomic::<$value_type>::new(10);
                assert_eq!(atomic.try_fetch_inc_up_to(11), Ok(10));
                assert_eq!(atomic.load(), 11);
                assert_eq!(atomic.try_fetch_inc_up_to(11), Err(11));
                assert_eq!(atomic.load(), 11);
                assert_eq!(atomic.try_fetch_dec_down_to(10), Ok(11));
                assert_eq!(atomic.load(), 10);
                assert_eq!(atomic.try_fetch_dec_down_to(10), Err(10));
                assert_eq!(atomic.load(), 10);

                assert_eq!(atomic.relaxed().try_fetch_inc_up_to(11), Ok(10));
                assert_eq!(atomic.load(), 11);
                assert_eq!(atomic.relaxed().try_fetch_inc_up_to(11), Err(11));
                assert_eq!(atomic.load(), 11);
                assert_eq!(atomic.relaxed().try_fetch_dec_down_to(10), Ok(11));
                assert_eq!(atomic.load(), 10);
                assert_eq!(atomic.relaxed().try_fetch_dec_down_to(10), Err(10));
                assert_eq!(atomic.load(), 10);
            }

            #[test]
            fn test_rmw_wrapping_and_new_value_integer_operations() {
                let atomic = Atomic::<$value_type>::new(<$value_type>::MAX);
                assert_eq!(atomic.relaxed().fetch_inc(), <$value_type>::MAX);
                assert_eq!(atomic.load(), <$value_type>::MIN);
                assert_eq!(atomic.relaxed().fetch_add(2), <$value_type>::MIN);
                assert_eq!(atomic.load(), <$value_type>::MIN.wrapping_add(2));
                assert_eq!(atomic.relaxed().inc_and_get(), <$value_type>::MIN.wrapping_add(3));
                assert_eq!(atomic.load(), <$value_type>::MIN.wrapping_add(3));
                assert_eq!(atomic.relaxed().fetch_sub(5), <$value_type>::MIN.wrapping_add(3));
                assert_eq!(atomic.load(), <$value_type>::MIN.wrapping_sub(2));
                assert_eq!(atomic.relaxed().dec_and_get(), <$value_type>::MIN.wrapping_sub(3));
                assert_eq!(atomic.load(), <$value_type>::MIN.wrapping_sub(3));
            }

            #[test]
            fn test_rmw_bitwise_and_or_not_return_old_and_commit_new_bits() {
                let atomic = Atomic::<$value_type>::new(0b1100);
                assert_eq!(atomic.relaxed().fetch_and(0b1010), 0b1100);
                assert_eq!(atomic.load(), 0b1000);
                assert_eq!(atomic.relaxed().fetch_or(0b0011), 0b1000);
                assert_eq!(atomic.load(), 0b1011);
                assert_eq!(atomic.relaxed().fetch_not(), 0b1011);
                assert_eq!(atomic.load(), !0b1011);
            }

            /// Retries weak compare-and-set after spurious failures, up to a fixed
            /// limit.
            fn compare_set_weak_until_success(atomic: &Atomic<$value_type>, current: $value_type, new: $value_type) {
                for _ in 0..128 {
                    match atomic.compare_set_weak(current, new) {
                        Ok(()) => return,
                        Err(actual) if actual == current => continue,
                        Err(actual) => panic!("unexpected current value: {actual}"),
                    }
                }
                panic!("weak compare_set did not succeed after bounded retries");
            }

            /// Retries weak compare-and-exchange after spurious failures, up to a fixed
            /// limit.
            fn compare_exchange_weak_until_success(
                atomic: &Atomic<$value_type>,
                current: $value_type,
                new: $value_type,
            ) -> $value_type {
                for _ in 0..128 {
                    match atomic.compare_and_exchange_weak(current, new) {
                        Ok(previous) => return previous,
                        Err(actual) if actual == current => continue,
                        Err(actual) => panic!("unexpected current value: {actual}"),
                    }
                }
                panic!("weak compare_and_exchange did not succeed after bounded retries");
            }

            #[test]
            fn test_new() {
                let atomic = Atomic::<$value_type>::new(42);
                assert_eq!(atomic.load(), 42);
            }

            #[test]
            fn test_default() {
                let atomic = Atomic::<$value_type>::default();
                assert_eq!(atomic.load(), 0);
            }

            #[test]
            fn test_from() {
                let atomic = Atomic::<$value_type>::from(100);
                assert_eq!(atomic.load(), 100);
            }

            #[test]
            fn test_get_set() {
                let atomic = Atomic::<$value_type>::new(0);
                atomic.store(42);
                assert_eq!(atomic.load(), 42);
                atomic.store(10);
                assert_eq!(atomic.load(), 10);
            }

            #[test]
            fn test_swap() {
                let atomic = Atomic::<$value_type>::new(10);
                let old = atomic.swap(20);
                assert_eq!(old, 10);
                assert_eq!(atomic.load(), 20);
            }

            #[test]
            fn test_compare_and_set_success() {
                let atomic = Atomic::<$value_type>::new(10);
                assert!(atomic.compare_set(10, 20).is_ok());
                assert_eq!(atomic.load(), 20);
            }

            #[test]
            fn test_compare_and_set_failure() {
                let atomic = Atomic::<$value_type>::new(10);
                match atomic.compare_set(15, 20) {
                    Ok(_) => panic!("Should fail"),
                    Err(actual) => assert_eq!(actual, 10),
                }
                assert_eq!(atomic.load(), 10);
            }

            #[test]
            fn test_compare_and_exchange() {
                let atomic = Atomic::<$value_type>::new(10);
                let prev = atomic.compare_and_exchange(10, 20);
                assert_eq!(prev, 10);
                assert_eq!(atomic.load(), 20);

                let prev = atomic.compare_and_exchange(10, 30);
                assert_eq!(prev, 20);
                assert_eq!(atomic.load(), 20);
            }

            #[test]
            fn test_get_and_increment() {
                let atomic = Atomic::<$value_type>::new(10);
                let old = atomic.fetch_inc();
                assert_eq!(old, 10);
                assert_eq!(atomic.load(), 11);
            }

            #[test]
            fn test_fetch_inc_with_ordering() {
                let atomic = Atomic::<$value_type>::new(10);
                let old = atomic.relaxed().fetch_inc();
                assert_eq!(old, 10);
                assert_eq!(atomic.load(), 11);
            }

            #[test]
            fn test_get_and_decrement() {
                let atomic = Atomic::<$value_type>::new(10);
                let old = atomic.fetch_dec();
                assert_eq!(old, 10);
                assert_eq!(atomic.load(), 9);
            }

            #[test]
            fn test_fetch_dec_with_ordering() {
                let atomic = Atomic::<$value_type>::new(10);
                let old = atomic.relaxed().fetch_dec();
                assert_eq!(old, 10);
                assert_eq!(atomic.load(), 9);
            }

            #[test]
            fn test_get_and_add() {
                let atomic = Atomic::<$value_type>::new(10);
                let old = atomic.fetch_add(5);
                assert_eq!(old, 10);
                assert_eq!(atomic.load(), 15);
            }

            #[test]
            fn test_fetch_add_with_ordering() {
                let atomic = Atomic::<$value_type>::new(10);
                let old = atomic.relaxed().fetch_add(5);
                assert_eq!(old, 10);
                assert_eq!(atomic.load(), 15);
            }

            #[test]
            fn test_fetch_inc_wraps_at_max() {
                let atomic = Atomic::<$value_type>::new(<$value_type>::MAX);
                let old = atomic.fetch_inc();
                assert_eq!(old, <$value_type>::MAX);
                assert_eq!(atomic.load(), <$value_type>::MAX.wrapping_add(1));
            }

            #[test]
            fn test_fetch_add_wraps_at_max() {
                let atomic = Atomic::<$value_type>::new(<$value_type>::MAX);
                let old = atomic.fetch_add(1);
                assert_eq!(old, <$value_type>::MAX);
                assert_eq!(atomic.load(), <$value_type>::MAX.wrapping_add(1));
            }

            #[test]
            fn test_get_and_sub() {
                let atomic = Atomic::<$value_type>::new(10);
                let old = atomic.fetch_sub(3);
                assert_eq!(old, 10);
                assert_eq!(atomic.load(), 7);
            }

            #[test]
            fn test_fetch_sub_with_ordering() {
                let atomic = Atomic::<$value_type>::new(10);
                let old = atomic.relaxed().fetch_sub(3);
                assert_eq!(old, 10);
                assert_eq!(atomic.load(), 7);
            }

            #[test]
            fn test_fetch_dec_wraps_at_min() {
                let atomic = Atomic::<$value_type>::new(<$value_type>::MIN);
                let old = atomic.fetch_dec();
                assert_eq!(old, <$value_type>::MIN);
                assert_eq!(atomic.load(), <$value_type>::MIN.wrapping_sub(1));
            }

            #[test]
            fn test_fetch_sub_wraps_at_min() {
                let atomic = Atomic::<$value_type>::new(<$value_type>::MIN);
                let old = atomic.fetch_sub(1);
                assert_eq!(old, <$value_type>::MIN);
                assert_eq!(atomic.load(), <$value_type>::MIN.wrapping_sub(1));
            }

            #[test]
            fn test_fetch_mul() {
                let atomic = Atomic::<$value_type>::new(10);
                let old = atomic.fetch_update(|x| x.wrapping_mul(3));
                assert_eq!(old, 10);
                assert_eq!(atomic.load(), 30);
            }

            #[test]
            fn test_fetch_mul_zero() {
                let atomic = Atomic::<$value_type>::new(10);
                let old = atomic.fetch_update(|x| x.wrapping_mul(0));
                assert_eq!(old, 10);
                assert_eq!(atomic.load(), 0);
            }

            #[test]
            fn test_fetch_mul_one() {
                let atomic = Atomic::<$value_type>::new(10);
                let old = atomic.fetch_update(|x| x.wrapping_mul(1));
                assert_eq!(old, 10);
                assert_eq!(atomic.load(), 10);
            }

            #[test]
            fn test_fetch_mul_wraps() {
                let factor = 2 as $value_type;
                let atomic = Atomic::<$value_type>::new(<$value_type>::MAX);
                let old = atomic.fetch_update(|x| x.wrapping_mul(factor));
                assert_eq!(old, <$value_type>::MAX);
                assert_eq!(atomic.load(), <$value_type>::MAX.wrapping_mul(factor));
            }

            #[test]
            fn test_fetch_div() {
                let atomic = Atomic::<$value_type>::new(30);
                let old = atomic.fetch_update(|x| x.wrapping_div(3));
                assert_eq!(old, 30);
                assert_eq!(atomic.load(), 10);
            }

            #[test]
            fn test_fetch_div_one() {
                let atomic = Atomic::<$value_type>::new(10);
                let old = atomic.fetch_update(|x| x.wrapping_div(1));
                assert_eq!(old, 10);
                assert_eq!(atomic.load(), 10);
            }

            #[test]
            fn test_checked_division_by_zero_is_rejected() {
                let atomic = Atomic::<$value_type>::new(10);
                assert_eq!(atomic.try_fetch_update(|x| x.checked_div(0)), Err(10));
                assert_eq!(atomic.load(), 10);
            }

            #[test]
            fn test_get_and_bit_and() {
                let atomic = Atomic::<$value_type>::new(0b1111);
                let old = atomic.fetch_and(0b1100);
                assert_eq!(old, 0b1111);
                assert_eq!(atomic.load(), 0b1100);
            }

            #[test]
            fn test_get_and_bit_or() {
                let atomic = Atomic::<$value_type>::new(0b1100);
                let old = atomic.fetch_or(0b0011);
                assert_eq!(old, 0b1100);
                assert_eq!(atomic.load(), 0b1111);
            }

            #[test]
            fn test_get_and_bit_xor() {
                let atomic = Atomic::<$value_type>::new(0b1100);
                let old = atomic.fetch_xor(0b0110);
                assert_eq!(old, 0b1100);
                assert_eq!(atomic.load(), 0b1010);
            }

            #[test]
            fn test_get_and_bit_not() {
                let value: $value_type = 42;
                let atomic = Atomic::<$value_type>::new(value);
                let old = atomic.fetch_not();
                assert_eq!(old, value);
                assert_eq!(atomic.load(), !value);
            }

            #[test]
            fn test_bit_not_twice() {
                let value: $value_type = 42;
                let atomic = Atomic::<$value_type>::new(value);
                atomic.fetch_not();
                atomic.fetch_not();
                assert_eq!(atomic.load(), value);
            }

            #[test]
            fn test_get_and_update() {
                let atomic = Atomic::<$value_type>::new(10);
                let old = atomic.fetch_update(|x| x * 2);
                assert_eq!(old, 10);
                assert_eq!(atomic.load(), 20);
            }

            #[test]
            fn test_update_and_get() {
                let atomic = Atomic::<$value_type>::new(10);
                let new = atomic.update_and_get(|x| x * 2);
                assert_eq!(new, 20);
                assert_eq!(atomic.load(), 20);
            }

            #[test]
            fn test_try_update_success_and_reject() {
                let atomic = Atomic::<$value_type>::new(3);
                let old = atomic.try_fetch_update(|x| (x % 2 == 1).then_some(x + 1));
                assert_eq!(old, Ok(3));
                assert_eq!(atomic.load(), 4);

                let rejected = atomic.try_fetch_update(|x| (x % 2 == 1).then_some(x + 1));
                assert_eq!(rejected, Err(4));
                assert_eq!(atomic.load(), 4);
            }

            #[test]
            fn test_try_update_and_get_success_and_reject() {
                let atomic = Atomic::<$value_type>::new(3);
                let new = atomic.try_update_and_get(|x| (x % 2 == 1).then_some(x + 1));
                assert_eq!(new, Ok(4));
                assert_eq!(atomic.load(), 4);

                let rejected = atomic.try_update_and_get(|x| (x % 2 == 1).then_some(x + 1));
                assert_eq!(rejected, Err(4));
                assert_eq!(atomic.load(), 4);
            }

            #[test]
            fn test_get_and_accumulate() {
                let atomic = Atomic::<$value_type>::new(10);
                let old = atomic.fetch_update(|a| a + 5);
                assert_eq!(old, 10);
                assert_eq!(atomic.load(), 15);
            }

            #[test]
            fn test_accumulate_and_get() {
                let atomic = Atomic::<$value_type>::new(10);
                let new = atomic.update_and_get(|a| a + 5);
                assert_eq!(new, 15);
                assert_eq!(atomic.load(), 15);
            }

            #[test]
            fn test_get_and_max() {
                let atomic = Atomic::<$value_type>::new(10);
                atomic.fetch_max(20);
                assert_eq!(atomic.load(), 20);
                atomic.fetch_max(15);
                assert_eq!(atomic.load(), 20);
            }

            #[test]
            fn test_get_and_min() {
                let atomic = Atomic::<$value_type>::new(10);
                atomic.fetch_min(5);
                assert_eq!(atomic.load(), 5);
                atomic.fetch_min(8);
                assert_eq!(atomic.load(), 5);
            }

            #[test]
            fn test_concurrent_increment() {
                let counter = Arc::new(Atomic::<$value_type>::new(0));
                let mut handles = vec![];

                for _ in 0..10 {
                    let counter = counter.clone();
                    let handle = thread::spawn(move || {
                        for _ in 0..10 {
                            counter.fetch_inc();
                        }
                    });
                    handles.push(handle);
                }

                for handle in handles {
                    handle.join().unwrap();
                }

                assert_eq!(counter.load(), 100 as $value_type);
            }

            #[test]
            fn test_concurrent_get_and_decrement() {
                let counter = Arc::new(Atomic::<$value_type>::new(100 as $value_type));
                let mut handles = vec![];

                for _ in 0..10 {
                    let counter = counter.clone();
                    let handle = thread::spawn(move || {
                        for _ in 0..10 {
                            counter.fetch_dec();
                        }
                    });
                    handles.push(handle);
                }

                for handle in handles {
                    handle.join().unwrap();
                }

                assert_eq!(counter.load(), 0);
            }

            #[test]
            fn test_concurrent_get_and_add() {
                let counter = Arc::new(Atomic::<$value_type>::new(0));
                let mut handles = vec![];

                for _ in 0..10 {
                    let counter = counter.clone();
                    let handle = thread::spawn(move || {
                        for _ in 0..10 {
                            counter.fetch_add(1);
                        }
                    });
                    handles.push(handle);
                }

                for handle in handles {
                    handle.join().unwrap();
                }

                assert_eq!(counter.load(), 100 as $value_type);
            }

            #[test]
            fn test_concurrent_get_and_accumulate_high_contention() {
                let counter = Arc::new(Atomic::<$value_type>::new(0));
                let mut handles = vec![];

                // High contention: 10 threads, each doing 10 accumulations
                for _ in 0..10 {
                    let counter = counter.clone();
                    let handle = thread::spawn(move || {
                        for _ in 0..10 {
                            counter.fetch_update(|a| a.wrapping_add(1));
                        }
                    });
                    handles.push(handle);
                }

                for handle in handles {
                    handle.join().unwrap();
                }

                assert_eq!(counter.load(), 100 as $value_type);
            }

            #[test]
            fn test_concurrent_get_and_update_high_contention() {
                let counter = Arc::new(Atomic::<$value_type>::new(0));
                let mut handles = vec![];

                // Very high contention: 20 threads, each doing 5 updates
                for _ in 0..20 {
                    let counter = counter.clone();
                    let handle = thread::spawn(move || {
                        for _ in 0..5 {
                            counter.fetch_update(|x| x.wrapping_add(1));
                        }
                    });
                    handles.push(handle);
                }

                for handle in handles {
                    handle.join().unwrap();
                }

                assert_eq!(counter.load(), 100 as $value_type);
            }

            #[test]
            fn test_concurrent_cas() {
                let atomic = Arc::new(Atomic::<$value_type>::new(0));
                let mut handles = vec![];

                for i in 0..10 {
                    let atomic = atomic.clone();
                    let handle = thread::spawn(move || {
                        let mut current = atomic.load();
                        loop {
                            match atomic.compare_set_weak(current, current + 1) {
                                Ok(_) => return i,
                                Err(actual) => current = actual,
                            }
                        }
                    });
                    handles.push(handle);
                }

                for handle in handles {
                    handle.join().unwrap();
                }

                assert_eq!(atomic.load(), 10);
            }

            #[test]
            fn test_concurrent_fetch_mul() {
                let atomic = Arc::new(Atomic::<$value_type>::new(1));
                let mut handles = vec![];

                for _ in 0..5 {
                    let atomic = atomic.clone();
                    let handle = thread::spawn(move || {
                        atomic.fetch_update(|x| x.wrapping_mul(2));
                    });
                    handles.push(handle);
                }

                for handle in handles {
                    handle.join().unwrap();
                }

                // Result should be 2^5 = 32
                assert_eq!(atomic.load(), 32);
            }

            #[test]
            fn test_concurrent_fetch_div() {
                // Use 32 as starting value to avoid overflow on i8/u8
                // 32 / 2 / 2 / 2 / 2 / 2 = 1
                let atomic = Arc::new(Atomic::<$value_type>::new(32));
                let mut handles = vec![];

                for _ in 0..5 {
                    let atomic = atomic.clone();
                    let handle = thread::spawn(move || {
                        atomic.fetch_update(|x| x.wrapping_div(2));
                    });
                    handles.push(handle);
                }

                for handle in handles {
                    handle.join().unwrap();
                }

                // Result should be 32 / 2^5 = 1
                assert_eq!(atomic.load(), 1);
            }

            #[test]
            fn test_concurrent_compare_exchange_weak() {
                let atomic = Arc::new(Atomic::<$value_type>::new(0));
                let mut handles = vec![];

                for _ in 0..10 {
                    let atomic = atomic.clone();
                    let handle = thread::spawn(move || {
                        let mut current = atomic.load();
                        loop {
                            match atomic.compare_and_exchange_weak(current, current + 1) {
                                Ok(prev) => {
                                    assert_eq!(prev, current);
                                    break;
                                }
                                Err(actual) => current = actual,
                            }
                        }
                    });
                    handles.push(handle);
                }

                for handle in handles {
                    handle.join().unwrap();
                }

                assert_eq!(atomic.load(), 10);
            }

            #[test]
            fn test_trait_atomic() {
                fn test_atomic(atomic: &Atomic<$value_type>) {
                    atomic.store(42);
                    assert_eq!(atomic.load(), 42);
                    let old = atomic.swap(100);
                    assert_eq!(old, 42);
                }

                let atomic = Atomic::<$value_type>::new(0);
                test_atomic(&atomic);
            }

            #[test]
            fn test_trait_fetch_update() {
                let atomic = Atomic::<$value_type>::new(0);
                let old = atomic.fetch_update(|x| x + 10);
                assert_eq!(old, 0);
                assert_eq!(atomic.load(), 10);
            }

            #[test]
            fn test_numeric_operations() {
                fn test_number(atomic: &Atomic<$value_type>) {
                    atomic.fetch_add(1);
                    atomic.fetch_add(5);
                    assert_eq!(atomic.load(), 6);
                }

                let atomic = Atomic::<$value_type>::new(0);
                test_number(&atomic);
            }

            #[test]
            fn test_trait_atomic_compare_set_weak() {
                fn test_atomic(atomic: &Atomic<$value_type>) {
                    atomic.store(10);
                    compare_set_weak_until_success(atomic, 10, 20);
                    assert_eq!(atomic.load(), 20);
                }

                let atomic = Atomic::<$value_type>::new(0);
                test_atomic(&atomic);
            }

            #[test]
            fn test_trait_atomic_compare_exchange_weak() {
                fn test_atomic(atomic: &Atomic<$value_type>) {
                    atomic.store(10);
                    let prev = compare_exchange_weak_until_success(atomic, 10, 20);
                    assert_eq!(prev, 10);
                    assert_eq!(atomic.load(), 20);
                }

                let atomic = Atomic::<$value_type>::new(0);
                test_atomic(&atomic);
            }

            #[test]
            fn test_trait_atomic_integer_fetch_sub() {
                fn test_integer(atomic: &Atomic<$value_type>) {
                    atomic.store(100);
                    let old = atomic.fetch_sub(30);
                    assert_eq!(old, 100);
                    assert_eq!(atomic.load(), 70);
                }

                let atomic = Atomic::<$value_type>::new(0);
                test_integer(&atomic);
            }

            #[test]
            fn test_trait_atomic_integer_fetch_mul() {
                fn test_integer(atomic: &Atomic<$value_type>) {
                    atomic.store(5);
                    let old = atomic.fetch_update(|x| x.wrapping_mul(3));
                    assert_eq!(old, 5);
                    assert_eq!(atomic.load(), 15);
                }

                let atomic = Atomic::<$value_type>::new(0);
                test_integer(&atomic);
            }

            #[test]
            fn test_trait_atomic_integer_fetch_div() {
                fn test_integer(atomic: &Atomic<$value_type>) {
                    atomic.store(20);
                    let old = atomic.fetch_update(|x| x.wrapping_div(4));
                    assert_eq!(old, 20);
                    assert_eq!(atomic.load(), 5);
                }

                let atomic = Atomic::<$value_type>::new(0);
                test_integer(&atomic);
            }

            #[test]
            fn test_debug_display() {
                let atomic = Atomic::<$value_type>::new(42);
                let debug_str = format!("{:?}", atomic);
                assert!(debug_str.contains("42"));
                let display_str = format!("{}", atomic);
                assert_eq!(display_str, "42");
            }

            #[test]
            fn test_inner_operations() {
                let atomic = Atomic::<$value_type>::new(10);
                atomic.store(100);
                assert_eq!(atomic.load(), 100);

                let old = atomic.fetch_add(5);
                assert_eq!(old, 100);
                assert_eq!(atomic.load(), 105);
            }

            #[test]
            fn test_compare_and_set_weak_success() {
                let atomic = Atomic::<$value_type>::new(10);
                compare_set_weak_until_success(&atomic, 10, 20);
                assert_eq!(atomic.load(), 20);
            }

            #[test]
            fn test_compare_and_exchange_weak_success() {
                let atomic = Atomic::<$value_type>::new(10);
                let prev = compare_exchange_weak_until_success(&atomic, 10, 20);
                assert_eq!(prev, 10);
                assert_eq!(atomic.load(), 20);
            }

            #[test]
            fn test_get_and_accumulate_multiply() {
                let atomic = Atomic::<$value_type>::new(2);
                let old = atomic.fetch_update(|a| a.wrapping_mul(3));
                assert_eq!(old, 2);
                assert_eq!(atomic.load(), 6);
            }

            #[test]
            fn test_max_with_smaller_value() {
                let atomic = Atomic::<$value_type>::new(50);
                atomic.fetch_max(30);
                assert_eq!(atomic.load(), 50);
            }

            #[test]
            fn test_min_with_larger_value() {
                let atomic = Atomic::<$value_type>::new(50);
                atomic.fetch_min(80);
                assert_eq!(atomic.load(), 50);
            }

            #[test]
            fn test_bitwise_combinations() {
                let atomic = Atomic::<$value_type>::new(0b1111);
                atomic.fetch_and(0b1100);
                assert_eq!(atomic.load(), 0b1100);

                atomic.fetch_or(0b0011);
                assert_eq!(atomic.load(), 0b1111);

                atomic.fetch_xor(0b0101);
                assert_eq!(atomic.load(), 0b1010);
            }

            #[test]
            fn test_wrapping_decrement_from_one() {
                let atomic = Atomic::<$value_type>::new(1);
                atomic.fetch_dec();
                assert_eq!(atomic.load(), 0);

                // Test wrapping add
                atomic.fetch_add(1);
                assert_eq!(atomic.load(), 1);
            }

            #[test]
            fn test_get_and_update_complex() {
                let atomic = Atomic::<$value_type>::new(10);
                let old = atomic.fetch_update(|x| x.wrapping_mul(2).wrapping_add(5));
                assert_eq!(old, 10);
                assert_eq!(atomic.load(), 25);
            }

            #[test]
            fn test_compare_and_set_failure_path() {
                let atomic = Atomic::<$value_type>::new(10);
                match atomic.compare_set(5, 15) {
                    Ok(_) => panic!("Should have failed"),
                    Err(actual) => assert_eq!(actual, 10),
                }
                assert_eq!(atomic.load(), 10);
            }

            #[test]
            fn test_compare_and_exchange_failure_path() {
                let atomic = Atomic::<$value_type>::new(10);
                let prev = atomic.compare_and_exchange(5, 15);
                assert_eq!(prev, 10);
                assert_eq!(atomic.load(), 10);
            }

            #[test]
            fn test_compare_and_set_weak_failure_path() {
                let atomic = Atomic::<$value_type>::new(10);
                match atomic.compare_set_weak(5, 15) {
                    Ok(_) => panic!("Should have failed"),
                    Err(actual) => assert_eq!(actual, 10),
                }
                assert_eq!(atomic.load(), 10);
            }

            #[test]
            fn test_compare_and_exchange_weak_failure_path() {
                let atomic = Atomic::<$value_type>::new(10);
                let prev = atomic.compare_and_exchange_weak(5, 15);
                assert_eq!(prev, Err(10));
                assert_eq!(atomic.load(), 10);
            }

            #[test]
            fn test_compare_set_weak_multiple_attempts() {
                let atomic = Atomic::<$value_type>::new(0);
                for i in 0..100 {
                    let mut current = atomic.load();
                    loop {
                        match atomic.compare_set_weak(current, i) {
                            Ok(_) => break,
                            Err(actual) => current = actual,
                        }
                    }
                }
                assert_eq!(atomic.load(), 99);
            }

            #[test]
            fn test_compare_exchange_weak_multiple_attempts() {
                let atomic = Atomic::<$value_type>::new(0);
                for i in 0..100 {
                    let mut current = atomic.load();
                    loop {
                        match atomic.compare_and_exchange_weak(current, i) {
                            Ok(prev) => {
                                assert_eq!(prev, current);
                                break;
                            }
                            Err(actual) => current = actual,
                        }
                    }
                }
                assert_eq!(atomic.load(), 99);
            }

            #[test]
            fn test_compare_set_weak_with_zero() {
                let atomic = Atomic::<$value_type>::new(0);
                compare_set_weak_until_success(&atomic, 0, 42);
                assert_eq!(atomic.load(), 42);
            }

            #[test]
            fn test_compare_exchange_weak_with_zero() {
                let atomic = Atomic::<$value_type>::new(0);
                let prev = compare_exchange_weak_until_success(&atomic, 0, 42);
                assert_eq!(prev, 0);
                assert_eq!(atomic.load(), 42);
            }

            #[test]
            fn test_inner_compare_exchange_failure() {
                let atomic = Atomic::<$value_type>::new(10);
                let result = atomic.compare_exchange(5, 15);
                assert!(result.is_err());
                assert_eq!(result.unwrap_err(), 10);
                assert_eq!(atomic.load(), 10);
            }

            #[test]
            fn test_inner_compare_exchange_weak_failure() {
                let atomic = Atomic::<$value_type>::new(10);
                let result = atomic.compare_exchange_weak(5, 15);
                assert!(result.is_err());
                assert_eq!(result.unwrap_err(), 10);
                assert_eq!(atomic.load(), 10);
            }

            #[test]
            fn test_inner_fetch_operations_all() {
                let atomic = Atomic::<$value_type>::new(10);

                // Test fetch_sub
                let old = atomic.fetch_sub(3);
                assert_eq!(old, 10);
                assert_eq!(atomic.load(), 7);

                // Test fetch_and
                atomic.store(0b1111);
                let old = atomic.fetch_and(0b1100);
                assert_eq!(old, 0b1111);
                assert_eq!(atomic.load(), 0b1100);

                // Test fetch_or
                let old = atomic.fetch_or(0b0011);
                assert_eq!(old, 0b1100);
                assert_eq!(atomic.load(), 0b1111);

                // Test fetch_xor
                let old = atomic.fetch_xor(0b0101);
                assert_eq!(old, 0b1111);
                assert_eq!(atomic.load(), 0b1010);
            }

            #[test]
            fn test_inner_fetch_max_min() {
                let atomic = Atomic::<$value_type>::new(10);

                // Test fetch_max with larger value
                let old = atomic.fetch_max(20);
                assert_eq!(old, 10);
                assert_eq!(atomic.load(), 20);

                // Test fetch_max with smaller value
                let old = atomic.fetch_max(15);
                assert_eq!(old, 20);
                assert_eq!(atomic.load(), 20);

                // Test fetch_min with smaller value
                let old = atomic.fetch_min(5);
                assert_eq!(old, 20);
                assert_eq!(atomic.load(), 5);

                // Test fetch_min with larger value
                let old = atomic.fetch_min(10);
                assert_eq!(old, 5);
                assert_eq!(atomic.load(), 5);
            }

            #[test]
            fn test_get_and_accumulate_divide() {
                let atomic = Atomic::<$value_type>::new(20);
                let old = atomic.fetch_update(|a| a.wrapping_div(4));
                assert_eq!(old, 20);
                assert_eq!(atomic.load(), 5);
            }

            #[test]
            fn test_compare_and_exchange_success_path() {
                let atomic = Atomic::<$value_type>::new(10);
                let prev = atomic.compare_and_exchange(10, 15);
                assert_eq!(prev, 10);
                assert_eq!(atomic.load(), 15);
            }

            #[test]
            fn test_compare_and_exchange_weak_success_path() {
                let atomic = Atomic::<$value_type>::new(10);
                let prev = compare_exchange_weak_until_success(&atomic, 10, 15);
                assert_eq!(prev, 10);
                assert_eq!(atomic.load(), 15);
            }

            #[test]
            fn test_checked_arithmetic_returns_old_and_new_values() {
                let atomic = Atomic::<$value_type>::new(10);
                assert_eq!(atomic.try_fetch_add(3), Ok(10));
                assert_eq!(atomic.try_fetch_sub(2), Ok(13));
                assert_eq!(atomic.try_fetch_inc(), Ok(11));
                assert_eq!(atomic.try_fetch_dec(), Ok(12));
                assert_eq!(atomic.try_add_and_get(4), Ok(15));
                assert_eq!(atomic.try_sub_and_get(2), Ok(13));
                assert_eq!(atomic.try_inc_and_get(), Ok(14));
                assert_eq!(atomic.try_dec_and_get(), Ok(13));
                assert_eq!(atomic.load(), 13);
            }

            #[test]
            fn test_checked_and_saturating_arithmetic_at_limits() {
                let atomic = Atomic::<$value_type>::new(<$value_type>::MAX);
                assert_eq!(atomic.try_fetch_inc(), Err(<$value_type>::MAX));
                assert_eq!(atomic.try_inc_and_get(), Err(<$value_type>::MAX));
                assert_eq!(atomic.fetch_saturating_add(1), <$value_type>::MAX);
                assert_eq!(atomic.load(), <$value_type>::MAX);

                let atomic = Atomic::<$value_type>::new(<$value_type>::MIN);
                assert_eq!(atomic.try_fetch_dec(), Err(<$value_type>::MIN));
                assert_eq!(atomic.try_dec_and_get(), Err(<$value_type>::MIN));
                assert_eq!(atomic.fetch_saturating_sub(1), <$value_type>::MIN);
                assert_eq!(atomic.load(), <$value_type>::MIN);
            }

            #[test]
            fn test_rmw_checked_arithmetic_matches_default_view() {
                let atomic = Atomic::<$value_type>::new(10);
                assert_eq!(atomic.relaxed().try_fetch_add(2), Ok(10));
                assert_eq!(atomic.relaxed().try_add_and_get(3), Ok(15));
                assert_eq!(atomic.relaxed().try_fetch_dec(), Ok(15));
                assert_eq!(atomic.relaxed().fetch_saturating_add(1), 14);
                assert_eq!(atomic.load(), 15);
            }

            #[test]
            fn test_inner_compare_exchange_success() {
                let atomic = Atomic::<$value_type>::new(10);
                let result = atomic.compare_exchange(10, 15);
                assert!(result.is_ok());
                assert_eq!(result.unwrap(), 10);
                assert_eq!(atomic.load(), 15);
            }

            #[test]
            fn test_inner_compare_exchange_weak_success() {
                let atomic = Atomic::<$value_type>::new(10);
                for _ in 0..128 {
                    match atomic.compare_exchange_weak(10, 15) {
                        Ok(old) => {
                            assert_eq!(old, 10);
                            assert_eq!(atomic.load(), 15);
                            return;
                        }
                        Err(actual) => {
                            assert_eq!(actual, 10);
                            assert_eq!(atomic.load(), 10);
                        }
                    }
                }

                panic!("weak compare-exchange did not succeed after 128 attempts");
            }
        }
    };
}
