// =============================================================================
//    Copyright (c) 2025 - 2026 Haixing Hu.
//
//    SPDX-License-Identifier: Apache-2.0
//
//    Licensed under the Apache License, Version 2.0.
// =============================================================================

//! Numeric operations for [`super::Atomic<T>`].

use std::sync::atomic::Ordering;

use super::super::atomic_integer_value::AtomicIntegerValue;
use super::super::atomic_number::AtomicNumber;
use super::super::atomic_number_ops::AtomicNumberOps;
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
    /// Integer arithmetic wraps on overflow. This method is available when
    /// `T: AtomicNumber` and `T::Primitive: AtomicNumberOps<Value = T>`, for
    /// integer and floating-point values supported by that backend. It uses the
    /// default read-modify-write ordering. Explicitly ordered add operations
    /// are available on [`Rmw`](super::super::rmw::Rmw) views for concrete integer
    /// and floating-point implementations supported by their backends.
    ///
    /// # Parameters
    ///
    /// * `delta` - The increment to add.
    #[inline]
    pub fn fetch_add(&self, delta: T) -> T {
        AtomicNumberOps::fetch_add(&self.primitive, delta)
    }

    /// Subtracts `delta` and returns the previous value.
    ///
    /// Integer arithmetic wraps on underflow. This method is available when
    /// `T: AtomicNumber` and `T::Primitive: AtomicNumberOps<Value = T>`, for
    /// integer and floating-point values supported by that backend. It uses the
    /// default read-modify-write ordering. Explicitly ordered subtract
    /// operations are available on [`Rmw`](super::super::rmw::Rmw) views for
    /// concrete integer and floating-point implementations supported by their
    /// backends.
    /// # Parameters
    ///
    /// * `delta` - The decrement to subtract.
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
                ///
                /// Integer arithmetic wraps on overflow.
                /// # Parameters
                ///
                /// * `delta` - The increment to add.
                ///
                #[inline]
                pub fn add_and_get(&self, delta: $value_type) -> $value_type {
                    AtomicNumberOps::fetch_add(&self.primitive, delta).wrapping_add(delta)
                }

                /// Subtracts `delta` and returns the value committed by the update.
                ///
                ///
                /// Integer arithmetic wraps on underflow.
                /// # Parameters
                ///
                /// * `delta` - The decrement to subtract.
                ///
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
                ///
                /// # Parameters
                ///
                /// * `delta` - The increment to add.
                ///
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

                ///
                /// Subtracts `delta` and returns the previous value using this view's ordering.
                /// # Parameters
                ///
                /// * `delta` - The decrement to subtract.
                ///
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

                ///
                /// Adds `delta` and returns the committed value using this view's ordering.
                /// # Parameters
                ///
                /// * `delta` - The increment to add.
                ///
                #[inline]
                pub fn add_and_get(self, delta: $value_type) -> $value_type {
                    self.fetch_add(delta).wrapping_add(delta)
                }

                ///
                /// Subtracts `delta` and returns the committed value using this view's ordering.
                /// # Parameters
                ///
                /// * `delta` - The decrement to subtract.
                ///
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
    ///
    /// # Parameters
    ///
    /// * `delta` - The increment to add.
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

    ///
    /// Subtracts `delta` and returns the exact value committed by the update.
    /// # Parameters
    ///
    /// * `delta` - The decrement to subtract.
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
    ///
    /// # Parameters
    ///
    /// * `delta` - The increment to add.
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

    ///
    /// Subtracts `delta` and returns the exact value committed by the update.
    /// # Parameters
    ///
    /// * `delta` - The decrement to subtract.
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
    ///
    /// # Parameters
    ///
    /// * `delta` - The increment to add.
    #[inline]
    pub fn fetch_add(self, delta: f32) -> f32 {
        let (atomic, order) = self.parts();
        let (success, failure) = order.pair();
        update_float(&atomic.primitive, |current| current + delta, success, failure).0
    }

    /// Subtracts `delta` and returns the previous value using this view's
    /// ordering.
    /// # Parameters
    ///
    /// * `delta` - The decrement to subtract.
    #[inline]
    pub fn fetch_sub(self, delta: f32) -> f32 {
        let (atomic, order) = self.parts();
        let (success, failure) = order.pair();
        update_float(&atomic.primitive, |current| current - delta, success, failure).0
    }

    ///
    /// Adds `delta` and returns the committed value using this view's ordering.
    /// # Parameters
    ///
    /// * `delta` - The increment to add.
    #[inline]
    pub fn add_and_get(self, delta: f32) -> f32 {
        let (atomic, order) = self.parts();
        let (success, failure) = order.pair();
        update_float(&atomic.primitive, |current| current + delta, success, failure).1
    }

    /// Subtracts `delta` and returns the committed value using this view's
    /// ordering.
    /// # Parameters
    ///
    /// * `delta` - The decrement to subtract.
    #[inline]
    pub fn sub_and_get(self, delta: f32) -> f32 {
        let (atomic, order) = self.parts();
        let (success, failure) = order.pair();
        update_float(&atomic.primitive, |current| current - delta, success, failure).1
    }
}

impl<'a> Rmw<'a, f64> {
    /// Adds `delta` and returns the previous value using this view's ordering.
    ///
    /// # Parameters
    ///
    /// * `delta` - The increment to add.
    #[inline]
    pub fn fetch_add(self, delta: f64) -> f64 {
        let (atomic, order) = self.parts();
        let (success, failure) = order.pair();
        update_float(&atomic.primitive, |current| current + delta, success, failure).0
    }

    /// Subtracts `delta` and returns the previous value using this view's
    /// ordering.
    /// # Parameters
    ///
    /// * `delta` - The decrement to subtract.
    #[inline]
    pub fn fetch_sub(self, delta: f64) -> f64 {
        let (atomic, order) = self.parts();
        let (success, failure) = order.pair();
        update_float(&atomic.primitive, |current| current - delta, success, failure).0
    }

    ///
    /// Adds `delta` and returns the committed value using this view's ordering.
    /// # Parameters
    ///
    /// * `delta` - The increment to add.
    #[inline]
    pub fn add_and_get(self, delta: f64) -> f64 {
        let (atomic, order) = self.parts();
        let (success, failure) = order.pair();
        update_float(&atomic.primitive, |current| current + delta, success, failure).1
    }

    /// Subtracts `delta` and returns the committed value using this view's
    /// ordering.
    /// # Parameters
    ///
    /// * `delta` - The decrement to subtract.
    #[inline]
    pub fn sub_and_get(self, delta: f64) -> f64 {
        let (atomic, order) = self.parts();
        let (success, failure) = order.pair();
        update_float(&atomic.primitive, |current| current - delta, success, failure).1
    }
}

/// Repeats a floating-point update until its bitwise compare-exchange commits.
/// The callback may run again after contention; callers must not put external
/// side effects in it. The result carries both values from the successful CAS.
///
/// # Type Parameters
///
/// * `T` - The floating-point value represented by the backend.
/// * `F` - The callback used to calculate each candidate.
///
/// # Parameters
///
/// * `primitive` - The backend storage updated by the CAS loop.
/// * `update` - Computes a candidate from the current floating-point value.
/// * `success` - Ordering used when the candidate commits.
/// * `failure` - Load ordering used after a failed compare-exchange.
///
/// # Returns
///
/// The observed value and committed candidate from the successful update.
fn update_float<T, F>(primitive: &T::Primitive, mut update: F, success: Ordering, failure: Ordering) -> (T, T)
where
    T: AtomicNumber,
    T::Primitive: AtomicNumberOps<Value = T>,
    F: FnMut(T) -> T,
{
    let mut current = AtomicOps::load_with_ordering(primitive, failure);
    loop {
        let candidate = update(current);
        match AtomicOps::compare_exchange_with_ordering(primitive, current, candidate, success, failure) {
            Ok(previous) => return (previous, candidate),
            Err(actual) => current = actual,
        }
    }
}
