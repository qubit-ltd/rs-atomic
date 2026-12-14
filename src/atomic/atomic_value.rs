// =============================================================================
//    Copyright (c) 2025 - 2026 Haixing Hu.
//
//    SPDX-License-Identifier: Apache-2.0
//
//    Licensed under the Apache License, Version 2.0.
// =============================================================================

//! # Atomic Value Marker
//!
//! Defines the hidden marker trait for values supported by
//! [`crate::Atomic<T>`].

use super::atomic_bool_backend;
use super::atomic_f32_backend;
use super::atomic_f64_backend;
use super::atomic_ops::AtomicOps;
use super::sealed;

/// Marker trait for values supported by [`crate::Atomic<T>`].
///
/// This trait is sealed and hidden from the public documentation. Users should
/// treat the supported primitive list in [`crate::Atomic`] as the stable API
/// surface.
#[doc(hidden)]
pub trait AtomicValue: sealed::Sealed + Copy + Send + Sync + 'static {
    /// Primitive wrapper that implements the atomic operations for this value
    /// type and exposes its corresponding backend storage.
    type Primitive: AtomicOps<Value = Self>;

    /// Creates the internal primitive wrapper.
    ///
    /// # Parameters
    ///
    /// * `value` - The candidate value supplied to the atomic operation.
    ///
    /// # Returns
    ///
    /// A primitive wrapper initialized to `value`.
    #[must_use]
    fn new_primitive(value: Self) -> Self::Primitive;
}

impl_atomic_value!(bool, atomic_bool_backend::AtomicBoolBackend);
impl_atomic_value!(f32, atomic_f32_backend::AtomicF32Backend);
impl_atomic_value!(f64, atomic_f64_backend::AtomicF64Backend);

#[cfg(test)]
mod tests {
    use super::AtomicValue;
    use super::sealed::Sealed;

    fn assert_sealed<T: Sealed>() {}

    fn assert_atomic_value_is_sealed<T: AtomicValue>() {
        assert_sealed::<T>();
    }

    #[test]
    fn test_atomic_value_requires_sealed_implementation() {
        assert_atomic_value_is_sealed::<u8>();
    }
}
