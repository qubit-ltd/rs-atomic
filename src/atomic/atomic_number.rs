// =============================================================================
//    Copyright (c) 2025 - 2026 Haixing Hu.
//
//    SPDX-License-Identifier: Apache-2.0
//
//    Licensed under the Apache License, Version 2.0.
// =============================================================================

//! Public capability marker for numeric scalar values.

use super::atomic_number_ops::AtomicNumberOps;
use super::atomic_value::AtomicValue;

/// Public capability shared by integer and floating point scalar values.
///
/// Generic code that calls numeric methods on [`crate::Atomic<T>`] must also
/// state the backend operation bound. The associated backend type is exposed
/// through [`AtomicValue`], and [`AtomicNumberOps`] is re-exported so this
/// constraint can be named outside the crate.
///
/// # Examples
///
/// ```
/// use qubit_atomic::{Atomic, AtomicNumber, AtomicNumberOps};
///
/// fn add<T: AtomicNumber>(atomic: &Atomic<T>, delta: T) -> T
/// where
///     T::Primitive: AtomicNumberOps<Value = T>,
/// {
///     atomic.fetch_add(delta)
/// }
///
/// let atomic = Atomic::new(10_u32);
/// assert_eq!(add(&atomic, 2), 10);
/// assert_eq!(atomic.load(), 12);
/// ```
pub trait AtomicNumber: AtomicValue
where
    Self::Primitive: AtomicNumberOps<Value = Self>,
{
    // empty
}

impl AtomicNumber for f32 {}
impl AtomicNumber for f64 {}
impl AtomicNumber for i8 {}
impl AtomicNumber for i16 {}
impl AtomicNumber for i32 {}
impl AtomicNumber for i64 {}
impl AtomicNumber for i128 {}
impl AtomicNumber for isize {}
impl AtomicNumber for u8 {}
impl AtomicNumber for u16 {}
impl AtomicNumber for u32 {}
impl AtomicNumber for u64 {}
impl AtomicNumber for u128 {}
impl AtomicNumber for usize {}
