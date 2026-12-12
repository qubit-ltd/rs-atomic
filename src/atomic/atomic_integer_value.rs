// =============================================================================
//    Copyright (c) 2025 - 2026 Haixing Hu.
//
//    SPDX-License-Identifier: Apache-2.0
//
//    Licensed under the Apache License, Version 2.0.
// =============================================================================

//! # Atomic Integer Value Marker
//!
//! Defines the hidden marker trait for integer values supported by
//! integer-only [`crate::Atomic<T>`] operations.

use std::sync::atomic::Ordering;

use super::atomic_i8;
use super::atomic_i16;
use super::atomic_i32;
use super::atomic_i64;
use super::atomic_i128;
use super::atomic_isize;
use super::atomic_u8;
use super::atomic_u16;
use super::atomic_u32;
use super::atomic_u64;
use super::atomic_u128;
use super::atomic_usize;
use super::atomic_value::AtomicValue;
use super::sealed;

/// Marker trait for integer values supported by integer-only operations.
///
/// This trait is sealed and hidden from the public documentation. It provides
/// the integer-only operations used by [`crate::Atomic<T>`] when `T` is one of
/// the supported signed or unsigned integer types.
#[doc(hidden)]
pub trait AtomicIntegerValue: AtomicValue {
    /// Increments the atomic integer and returns the previous value.
    ///
    /// # Parameters
    ///
    /// * `primitive` - The backend storage whose current value is read and
    ///   conditionally updated.
    ///
    /// # Returns
    ///
    /// The value before the increment.
    fn fetch_inc(primitive: &Self::Primitive) -> Self;

    /// Increments the atomic integer with an explicit memory ordering and
    /// returns the previous value.
    ///
    /// # Parameters
    ///
    /// * `primitive` - The backend storage whose current value is read and
    ///   conditionally updated.
    /// * `ordering` - The memory ordering applied to this backend operation.
    ///   operation.
    ///
    /// # Returns
    ///
    /// The value before the increment.
    fn fetch_inc_with_ordering(primitive: &Self::Primitive, ordering: Ordering) -> Self;

    /// Decrements the atomic integer and returns the previous value.
    ///
    /// # Parameters
    ///
    /// * `primitive` - The backend storage whose current value is read and
    ///   conditionally updated.
    ///
    /// # Returns
    ///
    /// The value before the decrement.
    fn fetch_dec(primitive: &Self::Primitive) -> Self;

    /// Decrements the atomic integer with an explicit memory ordering and
    /// returns the previous value.
    ///
    /// # Parameters
    ///
    /// * `primitive` - The backend storage whose current value is read and
    ///   conditionally updated.
    /// * `ordering` - The memory ordering applied to this backend operation.
    ///   operation.
    ///
    /// # Returns
    ///
    /// The value before the decrement.
    fn fetch_dec_with_ordering(primitive: &Self::Primitive, ordering: Ordering) -> Self;

    /// Adds a delta with an explicit memory ordering and returns the previous
    /// value.
    ///
    /// # Parameters
    ///
    /// * `primitive` - The backend storage whose current value is read and
    ///   conditionally updated.
    /// * `value` - The candidate value supplied to the atomic operation.
    /// * `ordering` - The memory ordering applied to this backend operation.
    ///   operation.
    ///
    /// # Returns
    ///
    /// The value before the addition.
    fn fetch_add_with_ordering(primitive: &Self::Primitive, value: Self, ordering: Ordering) -> Self;

    /// Subtracts a delta with an explicit memory ordering and returns the
    /// previous value.
    ///
    /// # Parameters
    ///
    /// * `primitive` - The backend storage whose current value is read and
    ///   conditionally updated.
    /// * `value` - The candidate value supplied to the atomic operation.
    /// * `ordering` - The memory ordering applied to this backend operation.
    ///   operation.
    ///
    /// # Returns
    ///
    /// The value before the subtraction.
    fn fetch_sub_with_ordering(primitive: &Self::Primitive, value: Self, ordering: Ordering) -> Self;

    /// Applies bitwise AND and returns the previous value.
    ///
    /// # Parameters
    ///
    /// * `primitive` - The backend storage whose current value is read and
    ///   conditionally updated.
    /// * `value` - The boolean operand combined with the observed value using
    ///   AND.
    ///
    /// # Returns
    ///
    /// The value before the operation.
    fn fetch_and(primitive: &Self::Primitive, value: Self) -> Self;

    /// Applies bitwise OR and returns the previous value.
    ///
    /// # Parameters
    ///
    /// * `primitive` - The backend storage whose current value is read and
    ///   conditionally updated.
    /// * `value` - The boolean operand combined with the observed value using
    ///   OR.
    ///
    /// # Returns
    ///
    /// The value before the operation.
    fn fetch_or(primitive: &Self::Primitive, value: Self) -> Self;

    /// Applies bitwise XOR and returns the previous value.
    ///
    /// # Parameters
    ///
    /// * `primitive` - The backend storage whose current value is read and
    ///   conditionally updated.
    /// * `value` - The boolean operand combined with the observed value using
    ///   XOR.
    ///
    /// # Returns
    ///
    /// The value before the operation.
    fn fetch_xor(primitive: &Self::Primitive, value: Self) -> Self;

    /// Flips all bits and returns the previous value.
    ///
    /// # Parameters
    ///
    /// * `primitive` - The backend storage whose current value is read and
    ///   conditionally updated.
    ///
    /// # Returns
    ///
    /// The value before the operation.
    fn fetch_not(primitive: &Self::Primitive) -> Self;

    /// Accumulates a value and returns the previous value.
    ///
    /// # Type Parameters
    ///
    /// * `F` - An accumulator closure that combines the current value with
    ///   `value`.
    ///
    /// # Parameters
    ///
    /// * `primitive` - The backend storage whose current value is read and
    ///   conditionally updated.
    /// * `value` - The candidate value supplied to the atomic operation.
    /// * `f` - The callback applied to each observed value; contention may
    ///   invoke it again after a failed compare-exchange.
    ///
    /// # Returns
    ///
    /// The value before the successful update.
    ///
    /// The closure may be called more than once when concurrent updates cause
    /// CAS retries.
    fn fetch_accumulate<F>(primitive: &Self::Primitive, value: Self, f: F) -> Self
    where
        F: FnMut(Self, Self) -> Self;

    /// Accumulates a value and returns the committed new value.
    ///
    /// # Type Parameters
    ///
    /// * `F` - An accumulator closure that combines the current value with
    ///   `value`.
    ///
    /// # Parameters
    ///
    /// * `primitive` - The backend storage whose current value is read and
    ///   conditionally updated.
    /// * `value` - The candidate value supplied to the atomic operation.
    /// * `f` - The callback applied to each observed value; contention may
    ///   invoke it again after a failed compare-exchange.
    ///
    /// # Returns
    ///
    /// The value committed by the successful update.
    ///
    /// The closure may be called more than once when concurrent updates cause
    /// CAS retries.
    fn accumulate_and_get<F>(primitive: &Self::Primitive, value: Self, f: F) -> Self
    where
        F: FnMut(Self, Self) -> Self;

    /// Replaces with the maximum value and returns the previous value.
    ///
    /// # Parameters
    ///
    /// * `primitive` - The backend storage whose current value is read and
    ///   conditionally updated.
    /// * `value` - The comparison operand; the greater of it and the observed
    ///   value is committed.
    ///
    /// # Returns
    ///
    /// The value before the operation.
    fn fetch_max(primitive: &Self::Primitive, value: Self) -> Self;

    /// Replaces with the minimum value and returns the previous value.
    ///
    /// # Parameters
    ///
    /// * `primitive` - The backend storage whose current value is read and
    ///   conditionally updated.
    /// * `value` - The comparison operand; the lesser of it and the observed
    ///   value is committed.
    ///
    /// # Returns
    ///
    /// The value before the operation.
    fn fetch_min(primitive: &Self::Primitive, value: Self) -> Self;
}

impl_atomic_integer_value!(u8, atomic_u8::AtomicU8Backend);
impl_atomic_integer_value!(i8, atomic_i8::AtomicI8Backend);
impl_atomic_integer_value!(u16, atomic_u16::AtomicU16Backend);
impl_atomic_integer_value!(i16, atomic_i16::AtomicI16Backend);
impl_atomic_integer_value!(u32, atomic_u32::AtomicU32Backend);
impl_atomic_integer_value!(i32, atomic_i32::AtomicI32Backend);
impl_atomic_integer_value!(u64, atomic_u64::AtomicU64Backend);
impl_atomic_integer_value!(i64, atomic_i64::AtomicI64Backend);
impl_atomic_integer_value!(u128, atomic_u128::AtomicU128Backend);
impl_atomic_integer_value!(i128, atomic_i128::AtomicI128Backend);
impl_atomic_integer_value!(usize, atomic_usize::AtomicUsizeBackend);
impl_atomic_integer_value!(isize, atomic_isize::AtomicIsizeBackend);
