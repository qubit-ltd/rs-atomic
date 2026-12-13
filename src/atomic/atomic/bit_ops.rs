// =============================================================================
//    Copyright (c) 2025 - 2026 Haixing Hu.
//
//    SPDX-License-Identifier: Apache-2.0
//
//    Licensed under the Apache License, Version 2.0.
// =============================================================================

//! Integer bitwise and min/max operations for [`super::Atomic<T>`].

use super::super::atomic_integer_value::AtomicIntegerValue;
use super::super::atomic_ops::AtomicOps;
use super::super::rmw::Rmw;
use super::Atomic;

impl<T> Atomic<T>
where
    T: AtomicIntegerValue,
{
    /// Applies bitwise AND and returns the previous value.
    ///
    /// # Parameters
    ///
    /// * `mask` - The bit mask combined with the observed value.
    #[inline]
    pub fn fetch_and(&self, mask: T) -> T {
        T::fetch_and(&self.primitive, mask)
    }

    ///
    /// Applies bitwise OR and returns the previous value.
    /// # Parameters
    ///
    /// * `mask` - The bit mask combined with the observed value.
    #[inline]
    pub fn fetch_or(&self, mask: T) -> T {
        T::fetch_or(&self.primitive, mask)
    }

    ///
    /// Applies bitwise XOR and returns the previous value.
    /// # Parameters
    ///
    /// * `mask` - The bit mask combined with the observed value.
    #[inline]
    pub fn fetch_xor(&self, mask: T) -> T {
        T::fetch_xor(&self.primitive, mask)
    }

    /// Flips every bit and returns the previous value.
    #[inline]
    pub fn fetch_not(&self) -> T {
        T::fetch_not(&self.primitive)
    }

    /// Replaces the value with its maximum against `value`, returning the old
    /// value.
    /// # Parameters
    ///
    /// * `value` - The comparison operand; the greater of it and the observed
    ///   value is committed.
    #[inline]
    pub fn fetch_max(&self, value: T) -> T {
        T::fetch_max(&self.primitive, value)
    }

    /// Replaces the value with its minimum against `value`, returning the old
    /// value.
    /// # Parameters
    ///
    /// * `value` - The comparison operand; the lesser of it and the observed
    ///   value is committed.
    #[inline]
    pub fn fetch_min(&self, value: T) -> T {
        T::fetch_min(&self.primitive, value)
    }
}

macro_rules! impl_rmw_integer_bit_ops {
    ($($value_type:ty),+ $(,)?) => {
        $(
            impl<'a> Rmw<'a, $value_type> {
    /// Applies bitwise AND and returns the previous value.
    ///
    /// # Parameters
    ///
    /// * `mask` - The bit mask combined with the observed value.
    ///
                #[inline]
                pub fn fetch_and(self, mask: $value_type) -> $value_type {
                    update_with_ordering(self, |current| current & mask)
                }

    ///
    /// Applies bitwise OR and returns the previous value.
    /// # Parameters
    ///
    /// * `mask` - The bit mask combined with the observed value.
    ///
                #[inline]
                pub fn fetch_or(self, mask: $value_type) -> $value_type {
                    update_with_ordering(self, |current| current | mask)
                }

    ///
    /// Applies bitwise XOR and returns the previous value.
    /// # Parameters
    ///
    /// * `mask` - The bit mask combined with the observed value.
    ///
                #[inline]
                pub fn fetch_xor(self, mask: $value_type) -> $value_type {
                    update_with_ordering(self, |current| current ^ mask)
                }

    /// Flips every bit and returns the previous value.
                #[inline]
                pub fn fetch_not(self) -> $value_type {
                    update_with_ordering(self, |current| !current)
                }

    ///
    /// Replaces the value with its maximum against `value`.
    /// # Parameters
    ///
    /// * `value` - The comparison operand; the greater of it and the observed value is committed.
    ///
                #[inline]
                pub fn fetch_max(self, value: $value_type) -> $value_type {
                    update_with_ordering(self, |current| current.max(value))
                }

    ///
    /// Replaces the value with its minimum against `value`.
    /// # Parameters
    ///
    /// * `value` - The comparison operand; the lesser of it and the observed value is committed.
    ///
                #[inline]
                pub fn fetch_min(self, value: $value_type) -> $value_type {
                    update_with_ordering(self, |current| current.min(value))
                }
            }
        )+
    };
}

impl_rmw_integer_bit_ops!(i8, i16, i32, i64, i128, isize, u8, u16, u32, u64, u128, usize);

/// Repeats a bitwise or min/max transition until a CAS commits it.
///
/// # Type Parameters
///
/// * `T` - The integer value stored by the atomic.
/// * `F` - The closure computing each bitwise or min/max candidate.
///
/// # Parameters
///
/// * `rmw` - The borrowed atomic view carrying the selected memory ordering.
/// * `update` - The retryable callback that computes a candidate from each
///   observed value.
///
/// # Returns
///
/// The value observed by the successful compare-exchange.
fn update_with_ordering<T, F>(rmw: Rmw<'_, T>, mut update: F) -> T
where
    T: super::super::atomic_value::AtomicValue,
    T::Primitive: AtomicOps<Value = T>,
    F: FnMut(T) -> T,
{
    let (atomic, order) = rmw.parts();
    let (success, failure) = order.pair();
    let mut current = AtomicOps::load_with_ordering(&atomic.primitive, failure);
    loop {
        let candidate = update(current);
        match AtomicOps::compare_exchange_with_ordering(&atomic.primitive, current, candidate, success, failure) {
            Ok(previous) => return previous,
            Err(actual) => current = actual,
        }
    }
}
