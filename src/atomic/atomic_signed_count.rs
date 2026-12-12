// =============================================================================
//    Copyright (c) 2025 - 2026 Haixing Hu.
//
//    SPDX-License-Identifier: Apache-2.0
// =============================================================================

//! Signed atomic state counter.

use std::fmt;

use super::atomic::Atomic;
use super::count_rmw::CountRmw;
use super::rmw_order::RmwOrder;

/// An atomic signed counter that can move across zero.
///
/// Batch bounded operations are available only on the unsigned counter view:
///
/// ```compile_fail
/// use qubit_atomic::AtomicSignedCount;
/// let count = AtomicSignedCount::zero();
/// count.relaxed().try_add_up_to(1, 10);
/// ```
#[repr(transparent)]
pub struct AtomicSignedCount {
    inner: Atomic<isize>,
}

impl AtomicSignedCount {
    /// Creates a counter initialized to `value`.
    #[must_use]
    pub const fn new(value: isize) -> Self {
        Self {
            inner: Atomic::<isize>::const_new(value),
        }
    }
    /// Creates a counter initialized to zero.
    #[must_use]
    pub const fn zero() -> Self {
        Self::new(0)
    }
    /// Loads the current value with Acquire ordering.
    #[must_use]
    pub fn load(&self) -> isize {
        self.inner.load()
    }
    /// Loads the current value with Relaxed ordering.
    #[must_use]
    pub fn load_relaxed(&self) -> isize {
        self.inner.load_relaxed()
    }
    /// Loads the current value with SeqCst ordering.
    #[must_use]
    pub fn load_seq_cst(&self) -> isize {
        self.inner.load_seq_cst()
    }
    /// Returns whether the observed value is zero.
    #[must_use]
    pub fn is_zero(&self) -> bool {
        self.load() == 0
    }
    /// Returns whether the observed value is positive.
    #[must_use]
    pub fn is_positive(&self) -> bool {
        self.load() > 0
    }
    /// Returns whether the observed value is negative.
    #[must_use]
    pub fn is_negative(&self) -> bool {
        self.load() < 0
    }
    /// Borrows the counter with the requested RMW ordering.
    #[must_use]
    pub fn rmw(&self, order: RmwOrder) -> CountRmw<'_, isize> {
        CountRmw::new(self.inner.rmw(order))
    }
    /// Borrows the counter with Relaxed RMW ordering.
    #[must_use]
    pub fn relaxed(&self) -> CountRmw<'_, isize> {
        self.rmw(RmwOrder::Relaxed)
    }
    /// Borrows the counter with SeqCst RMW ordering.
    #[must_use]
    pub fn seq_cst(&self) -> CountRmw<'_, isize> {
        self.rmw(RmwOrder::SeqCst)
    }
    /// Increments and returns the committed value, panicking on overflow.
    pub fn inc(&self) -> isize {
        self.try_inc()
            .unwrap_or_else(|v| panic!("atomic signed counter overflow at {v}"))
    }
    /// Decrements and returns the committed value, panicking on underflow.
    pub fn dec(&self) -> isize {
        self.try_dec()
            .unwrap_or_else(|v| panic!("atomic signed counter underflow at {v}"))
    }
    /// Adds `delta` and returns the committed value, panicking on overflow.
    pub fn add(&self, delta: isize) -> isize {
        self.try_add(delta)
            .unwrap_or_else(|v| panic!("atomic signed counter overflow at {v}"))
    }
    /// Subtracts `delta` and returns the committed value, panicking on overflow.
    pub fn sub(&self, delta: isize) -> isize {
        self.try_sub(delta)
            .unwrap_or_else(|v| panic!("atomic signed counter overflow at {v}"))
    }
    /// Tries to increment, returning the committed value or observed value.
    pub fn try_inc(&self) -> Result<isize, isize> {
        self.inner.try_inc_and_get()
    }
    /// Tries to decrement, returning the committed value or observed value.
    pub fn try_dec(&self) -> Result<isize, isize> {
        self.inner.try_dec_and_get()
    }
    /// Tries to add `delta`, returning the committed value or observed value.
    pub fn try_add(&self, delta: isize) -> Result<isize, isize> {
        self.inner.try_add_and_get(delta)
    }
    /// Tries to subtract `delta`, returning the committed value or observed value.
    pub fn try_sub(&self, delta: isize) -> Result<isize, isize> {
        self.inner.try_sub_and_get(delta)
    }
}

impl Default for AtomicSignedCount {
    fn default() -> Self {
        Self::zero()
    }
}
impl From<isize> for AtomicSignedCount {
    fn from(value: isize) -> Self {
        Self::new(value)
    }
}
impl fmt::Debug for AtomicSignedCount {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("AtomicSignedCount")
            .field("value", &self.load())
            .finish()
    }
}
impl fmt::Display for AtomicSignedCount {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.load())
    }
}
