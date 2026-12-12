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
use super::super::rmw::Rmw;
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

            impl<'a> Rmw<'a, $value_type> {
                /// Adds `delta` and returns the previous value using this view's ordering.
                #[inline]
                pub fn fetch_add(self, delta: $value_type) -> $value_type {
                    let (atomic, order) = self.parts();
                    let (success, _) = order.pair();
                    <$value_type as AtomicIntegerValue>::fetch_add_with_ordering(
                        &atomic.primitive,
                        delta,
                        success,
                    )
                }

                /// Subtracts `delta` and returns the previous value using this view's ordering.
                #[inline]
                pub fn fetch_sub(self, delta: $value_type) -> $value_type {
                    let (atomic, order) = self.parts();
                    let (success, _) = order.pair();
                    <$value_type as AtomicIntegerValue>::fetch_sub_with_ordering(
                        &atomic.primitive,
                        delta,
                        success,
                    )
                }

                /// Adds `delta` and returns the committed value using this view's ordering.
                #[inline]
                pub fn add_and_get(self, delta: $value_type) -> $value_type {
                    self.fetch_add(delta).wrapping_add(delta)
                }

                /// Subtracts `delta` and returns the committed value using this view's ordering.
                #[inline]
                pub fn sub_and_get(self, delta: $value_type) -> $value_type {
                    self.fetch_sub(delta).wrapping_sub(delta)
                }

                /// Increments the value and returns the previous value.
                #[inline]
                pub fn fetch_inc(self) -> $value_type {
                    let (atomic, order) = self.parts();
                    let (success, _) = order.pair();
                    <$value_type as AtomicIntegerValue>::fetch_inc_with_ordering(
                        &atomic.primitive,
                        success,
                    )
                }

                /// Decrements the value and returns the previous value.
                #[inline]
                pub fn fetch_dec(self) -> $value_type {
                    let (atomic, order) = self.parts();
                    let (success, _) = order.pair();
                    <$value_type as AtomicIntegerValue>::fetch_dec_with_ordering(
                        &atomic.primitive,
                        success,
                    )
                }

                /// Increments the value and returns the committed value.
                #[inline]
                pub fn inc_and_get(self) -> $value_type {
                    self.add_and_get(1)
                }

                /// Decrements the value and returns the committed value.
                #[inline]
                pub fn dec_and_get(self) -> $value_type {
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
        update_float(
            &self.primitive,
            |current| current + delta,
            Ordering::AcqRel,
            Ordering::Acquire,
        )
        .1
    }

    /// Subtracts `delta` and returns the exact value committed by the update.
    #[inline]
    pub fn sub_and_get(&self, delta: f32) -> f32 {
        update_float(
            &self.primitive,
            |current| current - delta,
            Ordering::AcqRel,
            Ordering::Acquire,
        )
        .1
    }
}

impl Atomic<f64> {
    /// Adds `delta` and returns the exact value committed by the update.
    #[inline]
    pub fn add_and_get(&self, delta: f64) -> f64 {
        update_float(
            &self.primitive,
            |current| current + delta,
            Ordering::AcqRel,
            Ordering::Acquire,
        )
        .1
    }

    /// Subtracts `delta` and returns the exact value committed by the update.
    #[inline]
    pub fn sub_and_get(&self, delta: f64) -> f64 {
        update_float(
            &self.primitive,
            |current| current - delta,
            Ordering::AcqRel,
            Ordering::Acquire,
        )
        .1
    }
}

impl<'a> Rmw<'a, f32> {
    /// Adds `delta` and returns the previous value using this view's ordering.
    #[inline]
    pub fn fetch_add(self, delta: f32) -> f32 {
        let (atomic, order) = self.parts();
        let (success, failure) = order.pair();
        update_float(
            &atomic.primitive,
            |current| current + delta,
            success,
            failure,
        )
        .0
    }

    /// Subtracts `delta` and returns the previous value using this view's ordering.
    #[inline]
    pub fn fetch_sub(self, delta: f32) -> f32 {
        let (atomic, order) = self.parts();
        let (success, failure) = order.pair();
        update_float(
            &atomic.primitive,
            |current| current - delta,
            success,
            failure,
        )
        .0
    }

    /// Adds `delta` and returns the committed value using this view's ordering.
    #[inline]
    pub fn add_and_get(self, delta: f32) -> f32 {
        let (atomic, order) = self.parts();
        let (success, failure) = order.pair();
        update_float(
            &atomic.primitive,
            |current| current + delta,
            success,
            failure,
        )
        .1
    }

    /// Subtracts `delta` and returns the committed value using this view's ordering.
    #[inline]
    pub fn sub_and_get(self, delta: f32) -> f32 {
        let (atomic, order) = self.parts();
        let (success, failure) = order.pair();
        update_float(
            &atomic.primitive,
            |current| current - delta,
            success,
            failure,
        )
        .1
    }
}

impl<'a> Rmw<'a, f64> {
    /// Adds `delta` and returns the previous value using this view's ordering.
    #[inline]
    pub fn fetch_add(self, delta: f64) -> f64 {
        let (atomic, order) = self.parts();
        let (success, failure) = order.pair();
        update_float(
            &atomic.primitive,
            |current| current + delta,
            success,
            failure,
        )
        .0
    }

    /// Subtracts `delta` and returns the previous value using this view's ordering.
    #[inline]
    pub fn fetch_sub(self, delta: f64) -> f64 {
        let (atomic, order) = self.parts();
        let (success, failure) = order.pair();
        update_float(
            &atomic.primitive,
            |current| current - delta,
            success,
            failure,
        )
        .0
    }

    /// Adds `delta` and returns the committed value using this view's ordering.
    #[inline]
    pub fn add_and_get(self, delta: f64) -> f64 {
        let (atomic, order) = self.parts();
        let (success, failure) = order.pair();
        update_float(
            &atomic.primitive,
            |current| current + delta,
            success,
            failure,
        )
        .1
    }

    /// Subtracts `delta` and returns the committed value using this view's ordering.
    #[inline]
    pub fn sub_and_get(self, delta: f64) -> f64 {
        let (atomic, order) = self.parts();
        let (success, failure) = order.pair();
        update_float(
            &atomic.primitive,
            |current| current - delta,
            success,
            failure,
        )
        .1
    }
}

fn update_float<T, F>(
    primitive: &T::Primitive,
    mut update: F,
    success: Ordering,
    failure: Ordering,
) -> (T, T)
where
    T: AtomicNumber,
    T::Primitive: AtomicNumberOps<Value = T>,
    F: FnMut(T) -> T,
{
    let mut current = AtomicOps::load_with_ordering(primitive, failure);
    loop {
        let candidate = update(current);
        match AtomicOps::compare_exchange_with_ordering(
            primitive, current, candidate, success, failure,
        ) {
            Ok(previous) => return (previous, candidate),
            Err(actual) => current = actual,
        }
    }
}
