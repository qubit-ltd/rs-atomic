// =============================================================================
//    Copyright (c) 2025 - 2026 Haixing Hu.
//
//    SPDX-License-Identifier: Apache-2.0
//
//    Licensed under the Apache License, Version 2.0.
// =============================================================================

//! Loom-backed boolean atomic container.

use super::LoomBoolRmw;
use crate::RmwOrder;

/// A boolean atomic modeled by Loom.
///
/// Construct this value inside `loom::model` and use its atomic operations to
/// explore interleavings. Its `unsync_load` follows Loom's backend contract: no
/// other thread may access the atomic during that read, and prior accesses must
/// be properly synchronized. Scheduling accesses at different times alone does
/// not establish safety; a prior unsynchronized access can invalidate a later
/// bare read.
///
/// # Examples
///
/// ```
/// use qubit_atomic_loom::LoomAtomicBool;
///
/// loom::model(|| {
///     let flag = LoomAtomicBool::new(false);
///     assert!(!flag.fetch_or(true));
///     assert!(flag.load());
/// });
/// ```
pub struct LoomAtomicBool {
    /// The underlying Loom atomic value.
    pub(super) inner: loom::sync::atomic::AtomicBool,
}

impl LoomAtomicBool {
    /// Creates a boolean atomic inside an active Loom model.
    ///
    /// # Parameters
    ///
    /// * `value` - Initial value.
    pub fn new(value: bool) -> Self {
        Self {
            inner: loom::sync::atomic::AtomicBool::new(value),
        }
    }

    /// Consumes the wrapper and returns its stored value.
    pub fn into_inner(self) -> bool {
        self.inner.into_inner()
    }

    /// Borrows the underlying Loom atomic for native operations.
    pub fn as_loom_atomic(&self) -> &loom::sync::atomic::AtomicBool {
        &self.inner
    }

    /// Reads without synchronization through Loom's backend.
    ///
    /// # Safety
    ///
    /// No other thread may access this atomic during the read, and all accesses
    /// must obey Rust's synchronization requirements. A prior unsynchronized
    /// access can invalidate this read even when scheduling separates them;
    /// separation alone does not establish a happens-before relationship.
    pub unsafe fn unsync_load(&self) -> bool {
        unsafe { self.inner.unsync_load() }
    }

    /// Loads the value using Acquire ordering.
    pub fn load(&self) -> bool {
        self.inner.load(crate::Ordering::Acquire)
    }

    /// Loads the value using Relaxed ordering.
    pub fn load_relaxed(&self) -> bool {
        self.inner.load(crate::Ordering::Relaxed)
    }

    /// Loads the value using SeqCst ordering.
    pub fn load_seq_cst(&self) -> bool {
        self.inner.load(crate::Ordering::SeqCst)
    }

    /// Stores `value` using Release ordering.
    ///
    /// # Parameters
    ///
    /// * `value` - Value to store.
    pub fn store(&self, value: bool) {
        self.inner.store(value, crate::Ordering::Release);
    }

    /// Stores `value` using Relaxed ordering.
    ///
    /// # Parameters
    ///
    /// * `value` - Value to store.
    pub fn store_relaxed(&self, value: bool) {
        self.inner.store(value, crate::Ordering::Relaxed);
    }

    /// Stores `value` using SeqCst ordering.
    ///
    /// # Parameters
    ///
    /// * `value` - Value to store.
    pub fn store_seq_cst(&self, value: bool) {
        self.inner.store(value, crate::Ordering::SeqCst);
    }

    /// Creates a read-modify-write view with `order`.
    ///
    /// # Parameters
    ///
    /// * `order` - Ordering policy for the operation.
    pub fn rmw(&self, order: RmwOrder) -> LoomBoolRmw<'_> {
        LoomBoolRmw { atomic: self, order }
    }

    /// Creates a Relaxed read-modify-write view.
    pub fn relaxed(&self) -> LoomBoolRmw<'_> {
        self.rmw(RmwOrder::Relaxed)
    }

    /// Creates a SeqCst read-modify-write view.
    pub fn seq_cst(&self) -> LoomBoolRmw<'_> {
        self.rmw(RmwOrder::SeqCst)
    }

    /// Atomically exchanges the value using AcqRel ordering.
    ///
    /// # Parameters
    ///
    /// * `value` - New value.
    pub fn swap(&self, value: bool) -> bool {
        self.rmw(RmwOrder::AcqRel).swap(value)
    }

    /// Atomically compares and exchanges the value using AcqRel ordering.
    ///
    /// # Parameters
    ///
    /// * `expected` - Value to compare against.
    /// * `new` - Value to store when the comparison succeeds.
    pub fn compare_exchange(&self, expected: bool, new: bool) -> Result<bool, bool> {
        self.rmw(RmwOrder::AcqRel).compare_exchange(expected, new)
    }

    /// Atomically performs a weak compare-exchange using AcqRel ordering.
    ///
    /// # Parameters
    ///
    /// * `expected` - Value to compare against.
    /// * `new` - Value to store when the comparison succeeds.
    pub fn compare_exchange_weak(&self, expected: bool, new: bool) -> Result<bool, bool> {
        self.rmw(RmwOrder::AcqRel).compare_exchange_weak(expected, new)
    }

    /// Applies a total update using AcqRel ordering and returns the old value.
    ///
    /// # Parameters
    ///
    /// * `f` - Function that computes a new value from the current value.
    pub fn fetch_update(&self, f: impl FnMut(bool) -> bool) -> bool {
        self.rmw(RmwOrder::AcqRel).fetch_update(f)
    }

    /// Applies a total update using AcqRel ordering and returns the new value.
    ///
    /// # Parameters
    ///
    /// * `f` - Function that computes a new value from the current value.
    pub fn update_and_get(&self, f: impl FnMut(bool) -> bool) -> bool {
        self.rmw(RmwOrder::AcqRel).update_and_get(f)
    }

    /// Attempts an update using AcqRel ordering.
    ///
    /// # Parameters
    ///
    /// * `f` - Function returning a replacement value, or `None` to reject it.
    pub fn try_fetch_update(&self, f: impl FnMut(bool) -> Option<bool>) -> Result<bool, bool> {
        self.rmw(RmwOrder::AcqRel).try_fetch_update(f)
    }

    /// Attempts an update using AcqRel ordering and returns the committed
    /// value.
    ///
    /// # Parameters
    ///
    /// * `f` - Function returning a replacement value, or `None` to reject it.
    pub fn try_update_and_get(&self, f: impl FnMut(bool) -> Option<bool>) -> Result<bool, bool> {
        self.rmw(RmwOrder::AcqRel).try_update_and_get(f)
    }

    /// Attempts an update using AcqRel ordering and returns its associated
    /// result.
    ///
    /// # Type Parameters
    ///
    /// * `R` - Type of the result associated with the committed update.
    /// * `E` - Error returned when the update is rejected.
    /// * `F` - Callback type used to propose an update.
    ///
    /// # Parameters
    ///
    /// * `f` - Function returning a replacement and result, or an error to
    ///   reject it.
    pub fn try_update_with<R, E, F>(&self, f: F) -> Result<R, E>
    where
        F: FnMut(bool) -> Result<(bool, R), E>,
    {
        self.rmw(RmwOrder::AcqRel).try_update_with(f)
    }

    /// Atomically ANDs using AcqRel ordering and returns the previous value.
    ///
    /// # Parameters
    ///
    /// * `value` - Operand for the AND operation.
    pub fn fetch_and(&self, value: bool) -> bool {
        self.rmw(RmwOrder::AcqRel).fetch_and(value)
    }

    /// Atomically NANDs using AcqRel ordering and returns the previous value.
    ///
    /// # Parameters
    ///
    /// * `value` - Operand for the NAND operation.
    pub fn fetch_nand(&self, value: bool) -> bool {
        self.rmw(RmwOrder::AcqRel).fetch_nand(value)
    }

    /// Atomically ORs using AcqRel ordering and returns the previous value.
    ///
    /// # Parameters
    ///
    /// * `value` - Operand for the OR operation.
    pub fn fetch_or(&self, value: bool) -> bool {
        self.rmw(RmwOrder::AcqRel).fetch_or(value)
    }

    /// Atomically XORs using AcqRel ordering and returns the previous value.
    ///
    /// # Parameters
    ///
    /// * `value` - Operand for the XOR operation.
    pub fn fetch_xor(&self, value: bool) -> bool {
        self.rmw(RmwOrder::AcqRel).fetch_xor(value)
    }

    /// Atomically complements using AcqRel ordering and returns the previous
    /// value.
    pub fn fetch_not(&self) -> bool {
        self.rmw(RmwOrder::AcqRel).fetch_not()
    }

    /// Atomically sets to true using AcqRel ordering and returns the previous
    /// value.
    pub fn fetch_set(&self) -> bool {
        self.rmw(RmwOrder::AcqRel).fetch_set()
    }

    /// Atomically clears to false using AcqRel ordering and returns the
    /// previous value.
    pub fn fetch_clear(&self) -> bool {
        self.rmw(RmwOrder::AcqRel).fetch_clear()
    }

    /// Sets to `new` only when the current value is false.
    ///
    /// # Parameters
    ///
    /// * `new` - Value to store when the current value is false.
    pub fn set_if_false(&self, new: bool) -> Result<(), bool> {
        self.rmw(RmwOrder::AcqRel).set_if_false(new)
    }

    /// Sets to `new` only when the current value is true.
    ///
    /// # Parameters
    ///
    /// * `new` - Value to store when the current value is true.
    pub fn set_if_true(&self, new: bool) -> Result<(), bool> {
        self.rmw(RmwOrder::AcqRel).set_if_true(new)
    }
}
