// =============================================================================
//    Copyright (c) 2025 - 2026 Haixing Hu.
//
//    SPDX-License-Identifier: Apache-2.0
//
//    Licensed under the Apache License, Version 2.0.
// =============================================================================

//! Numeric operations for [`super::Atomic<T>`].

use super::super::atomic_integer_value::AtomicIntegerValue;
use super::super::atomic_number_ops::{AtomicNumber, AtomicNumberOps};
use std::sync::atomic::Ordering;

use super::super::atomic_ops::AtomicOps;
use super::Atomic;

impl<T> Atomic<T>
where
    T: AtomicNumber,
    T::Primitive: AtomicNumberOps<Value = T>,
{
    /// Adds `delta` and returns the previous value.
    ///
    /// Integer arithmetic wraps on overflow. Uses the backend's default
    /// read-modify-write ordering.
    #[inline]
    pub fn fetch_add(&self, delta: T) -> T {
        AtomicNumberOps::fetch_add(&self.primitive, delta)
    }

    /// Subtracts `delta` and returns the previous value.
    ///
    /// Integer arithmetic wraps on underflow. Uses the backend's default
    /// read-modify-write ordering.
    #[inline]
    pub fn fetch_sub(&self, delta: T) -> T {
        AtomicNumberOps::fetch_sub(&self.primitive, delta)
    }
}

macro_rules! impl_integer_new_value_arithmetic {
    ($($value_type:ty),+ $(,)?) => {
        $(
            impl Atomic<$value_type> {
                /// Increments the value by one and returns the previous value.
                #[inline]
                pub fn fetch_inc(&self) -> $value_type {
                    <$value_type as AtomicIntegerValue>::fetch_inc(&self.primitive)
                }

                /// Decrements the value by one and returns the previous value.
                #[inline]
                pub fn fetch_dec(&self) -> $value_type {
                    <$value_type as AtomicIntegerValue>::fetch_dec(&self.primitive)
                }

                /// Adds `delta` and returns the value committed by the update.
                ///
                /// Integer arithmetic wraps on overflow.
                #[inline]
                pub fn add_and_get(&self, delta: $value_type) -> $value_type {
                    AtomicNumberOps::fetch_add(&self.primitive, delta).wrapping_add(delta)
                }

                /// Subtracts `delta` and returns the value committed by the update.
                ///
                /// Integer arithmetic wraps on underflow.
                #[inline]
                pub fn sub_and_get(&self, delta: $value_type) -> $value_type {
                    AtomicNumberOps::fetch_sub(&self.primitive, delta).wrapping_sub(delta)
                }

                /// Increments the value by one and returns the committed value.
                #[inline]
                pub fn inc_and_get(&self) -> $value_type {
                    self.add_and_get(1)
                }

                /// Decrements the value by one and returns the committed value.
                #[inline]
                pub fn dec_and_get(&self) -> $value_type {
                    self.sub_and_get(1)
                }
            }
        )+
    };
}

impl_integer_new_value_arithmetic!(i8, i16, i32, i64, i128, isize, u8, u16, u32, u64, u128, usize);

impl Atomic<f32> {
    /// Adds `delta` and returns the exact value committed by the update.
    #[inline]
    pub fn add_and_get(&self, delta: f32) -> f32 {
        update_float_and_get(&self.primitive, |current| current + delta)
    }

    /// Subtracts `delta` and returns the exact value committed by the update.
    #[inline]
    pub fn sub_and_get(&self, delta: f32) -> f32 {
        update_float_and_get(&self.primitive, |current| current - delta)
    }
}

impl Atomic<f64> {
    /// Adds `delta` and returns the exact value committed by the update.
    #[inline]
    pub fn add_and_get(&self, delta: f64) -> f64 {
        update_float_and_get(&self.primitive, |current| current + delta)
    }

    /// Subtracts `delta` and returns the exact value committed by the update.
    #[inline]
    pub fn sub_and_get(&self, delta: f64) -> f64 {
        update_float_and_get(&self.primitive, |current| current - delta)
    }
}

fn update_float_and_get<T, F>(primitive: &T::Primitive, mut update: F) -> T
where
    T: AtomicNumber,
    T::Primitive: AtomicNumberOps<Value = T>,
    F: FnMut(T) -> T,
{
    let mut current = AtomicOps::load(primitive);
    loop {
        let candidate = update(current);
        match AtomicOps::compare_exchange_with_ordering(
            primitive,
            current,
            candidate,
            Ordering::AcqRel,
            Ordering::Acquire,
        ) {
            Ok(_) => return candidate,
            Err(actual) => current = actual,
        }
    }
}
