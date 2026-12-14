// =============================================================================
//    Copyright (c) 2025 - 2026 Haixing Hu.
//
//    SPDX-License-Identifier: Apache-2.0
//
//    Licensed under the Apache License, Version 2.0.
// =============================================================================

//! Public capability for numeric scalar values supported by [`Atomic<T>`](crate::Atomic).

use super::atomic_number_ops::AtomicNumberOps;
use super::atomic_value::AtomicValue;

/// Public capability shared by integer and floating-point scalar values.
///
/// Generic functions can use the arithmetic operations on [`Atomic<T>`](crate::Atomic)
/// with only this bound:
///
/// ```
/// use qubit_atomic::{Atomic, AtomicNumber};
///
/// fn add<T: AtomicNumber>(atomic: &Atomic<T>, delta: T) -> T {
///     atomic.fetch_add(delta)
/// }
///
/// let value = Atomic::new(5_i32);
/// assert_eq!(add(&value, 3), 5);
/// assert_eq!(value.load(), 8);
/// ```
pub trait AtomicNumber: AtomicValue {
    /// Dispatches addition to the numeric backend for this scalar type.
    ///
    /// # Parameters
    ///
    /// - `primitive`: The native atomic value used by the backend.
    /// - `delta`: The value to add.
    #[doc(hidden)]
    fn fetch_add(primitive: &Self::Primitive, delta: Self) -> Self;

    /// Dispatches subtraction to the numeric backend for this scalar type.
    ///
    /// # Parameters
    ///
    /// - `primitive`: The native atomic value used by the backend.
    /// - `delta`: The value to subtract.
    #[doc(hidden)]
    fn fetch_sub(primitive: &Self::Primitive, delta: Self) -> Self;

    /// Dispatches multiplication to the numeric backend for this scalar type.
    ///
    /// # Parameters
    ///
    /// - `primitive`: The native atomic value used by the backend.
    /// - `factor`: The value to multiply by.
    #[doc(hidden)]
    fn fetch_mul(primitive: &Self::Primitive, factor: Self) -> Self;

    /// Dispatches division to the numeric backend for this scalar type using
    /// [`AtomicNumberOps::fetch_div`]. Returns the old value before division.
    /// Integer division by zero panics before a new value is written. For the
    /// signed integer types supported by this trait, `MIN / -1` wraps to
    /// `MIN`; floating-point division follows IEEE-754 behavior.
    ///
    /// # Parameters
    ///
    /// - `primitive`: The native atomic value used by the backend.
    /// - `divisor`: The value to divide by.
    #[doc(hidden)]
    fn fetch_div(primitive: &Self::Primitive, divisor: Self) -> Self;
}

macro_rules! impl_atomic_number {
    ($($value_type:ty),+ $(,)?) => {
        $(
            impl AtomicNumber for $value_type {
                fn fetch_add(primitive: &Self::Primitive, delta: Self) -> Self {
                    AtomicNumberOps::fetch_add(primitive, delta)
                }

                fn fetch_sub(primitive: &Self::Primitive, delta: Self) -> Self {
                    AtomicNumberOps::fetch_sub(primitive, delta)
                }

                fn fetch_mul(primitive: &Self::Primitive, factor: Self) -> Self {
                    AtomicNumberOps::fetch_mul(primitive, factor)
                }

                fn fetch_div(primitive: &Self::Primitive, divisor: Self) -> Self {
                    AtomicNumberOps::fetch_div(primitive, divisor)
                }
            }
        )+
    };
}

impl_atomic_number!(f32, f64, i8, i16, i32, i64, i128, isize, u8, u16, u32, u64, u128, usize);
