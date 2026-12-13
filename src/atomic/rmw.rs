// =============================================================================
//    Copyright (c) 2025 - 2026 Haixing Hu.
//
//    SPDX-License-Identifier: Apache-2.0
//
//    Licensed under the Apache License, Version 2.0.
// =============================================================================

//! Borrowed read-modify-write view for scalar atomics.

use super::atomic::Atomic;
use super::atomic_ops::AtomicOps;
use super::atomic_value::AtomicValue;
use super::rmw_order::RmwOrder;

/// A borrowed scalar atomic view with a selected RMW ordering.
///
/// The view intentionally has no load or store methods. Use the scalar's
/// `load_*` and `store_*` methods for those operations.
///
/// # Type Parameters
///
/// * `T` - The scalar value stored by the atomic.
///
/// ```compile_fail
/// use qubit_atomic::atomic::primitive::AtomicU64;
/// let atomic = AtomicU64::new(0);
/// let _ = atomic.relaxed().load();
/// ```
#[must_use]
#[derive(Clone, Copy)]
pub struct Rmw<'a, T: AtomicValue> {
    /// The scalar atomic borrowed by this view.
    atomic: &'a Atomic<T>,
    /// The closed ordering policy applied to its RMW operations.
    order: RmwOrder,
}

impl<'a, T: AtomicValue> Rmw<'a, T> {
    /// Creates a borrowed view with the selected RMW ordering.
    ///
    /// # Parameters
    ///
    /// * `atomic` - The scalar atomic borrowed by the view.
    /// * `order` - The selected RmwOrder, which determines success and failure
    ///   orderings.
    pub(crate) const fn new(atomic: &'a Atomic<T>, order: RmwOrder) -> Self {
        Self { atomic, order }
    }

    /// Returns the atomic and ordering carried by this view.
    pub(crate) const fn parts(&self) -> (&Atomic<T>, RmwOrder) {
        (self.atomic, self.order)
    }

    ///
    /// Exchanges a value using this view's ordering and returns the old value.
    /// # Parameters
    ///
    /// * `value` - The candidate value to install atomically.
    #[must_use]
    pub fn swap(self, value: T) -> T {
        let (atomic, order) = self.parts();
        let (success, _) = order.pair();
        AtomicOps::swap_with_ordering(&atomic.primitive, value, success)
    }

    ///
    /// Compares and exchanges using this view's ordering.
    /// # Parameters
    ///
    /// * `expected` - The value that must still be current for the exchange to
    ///   commit. point.
    /// * `new` - The candidate value to publish when the expected value
    ///   matches.
    pub fn compare_exchange(self, expected: T, new: T) -> Result<T, T> {
        let (atomic, order) = self.parts();
        let (success, failure) = order.pair();
        AtomicOps::compare_exchange_with_ordering(&atomic.primitive, expected, new, success, failure)
    }

    ///
    /// Weak compare-exchange using this view's ordering.
    /// # Parameters
    ///
    /// * `expected` - The value that must still be current for the exchange to
    ///   commit. point.
    /// * `new` - The candidate value to publish when the expected value
    ///   matches.
    pub fn compare_exchange_weak(self, expected: T, new: T) -> Result<T, T> {
        let (atomic, order) = self.parts();
        let (success, failure) = order.pair();
        AtomicOps::compare_exchange_weak_with_ordering(&atomic.primitive, expected, new, success, failure)
    }
}
