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
/// ```compile_fail
/// use qubit_atomic::atomic::primitive::AtomicU64;
/// let atomic = AtomicU64::new(0);
/// let _ = atomic.relaxed().load();
/// ```
#[must_use]
#[derive(Clone, Copy)]
pub struct Rmw<'a, T: AtomicValue> {
    atomic: &'a Atomic<T>,
    order: RmwOrder,
}

impl<'a, T: AtomicValue> Rmw<'a, T> {
    pub(crate) const fn new(atomic: &'a Atomic<T>, order: RmwOrder) -> Self {
        Self { atomic, order }
    }

    pub(crate) const fn parts(&self) -> (&Atomic<T>, RmwOrder) {
        (self.atomic, self.order)
    }

    /// Exchanges a value using this view's ordering and returns the old value.
    #[must_use]
    pub fn swap(self, value: T) -> T {
        let (atomic, order) = self.parts();
        let (success, _) = order.pair();
        AtomicOps::swap_with_ordering(&atomic.primitive, value, success)
    }

    /// Compares and exchanges using this view's ordering.
    pub fn compare_exchange(self, expected: T, new: T) -> Result<T, T> {
        let (atomic, order) = self.parts();
        let (success, failure) = order.pair();
        AtomicOps::compare_exchange_with_ordering(
            &atomic.primitive,
            expected,
            new,
            success,
            failure,
        )
    }

    /// Weak compare-exchange using this view's ordering.
    pub fn compare_exchange_weak(self, expected: T, new: T) -> Result<T, T> {
        self.compare_exchange(expected, new)
    }
}
