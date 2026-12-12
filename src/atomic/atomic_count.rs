// =============================================================================
//    Copyright (c) 2025 - 2026 Haixing Hu.
//
//    SPDX-License-Identifier: Apache-2.0
// =============================================================================

//! Non-negative atomic state counter.

use std::fmt;

use super::atomic::Atomic;
use super::count_rmw::CountRmw;
use super::rmw_order::RmwOrder;

/// An atomic non-negative counter whose checked updates return their new value.
#[repr(transparent)]
pub struct AtomicCount {
    inner: Atomic<usize>,
}

impl AtomicCount {
    /// Creates a counter initialized to `value`.
    #[must_use]
    pub const fn new(value: usize) -> Self {
        Self {
            inner: Atomic::<usize>::const_new(value),
        }
    }

    /// Creates a counter initialized to zero.
    #[must_use]
    pub const fn zero() -> Self {
        Self::new(0)
    }

    /// Loads the current value with Acquire ordering.
    #[must_use]
    pub fn load(&self) -> usize {
        self.inner.load()
    }

    /// Loads the current value with Relaxed ordering.
    #[must_use]
    pub fn load_relaxed(&self) -> usize {
        self.inner.load_relaxed()
    }

    /// Loads the current value with SeqCst ordering.
    #[must_use]
    pub fn load_seq_cst(&self) -> usize {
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

    /// Borrows the counter with the requested RMW ordering.
    #[must_use]
    pub fn rmw(&self, order: RmwOrder) -> CountRmw<'_, usize> {
        CountRmw::new(self.inner.rmw(order))
    }

    /// Borrows the counter with Relaxed RMW ordering.
    #[must_use]
    pub fn relaxed(&self) -> CountRmw<'_, usize> {
        self.rmw(RmwOrder::Relaxed)
    }

    /// Borrows the counter with SeqCst RMW ordering.
    #[must_use]
    pub fn seq_cst(&self) -> CountRmw<'_, usize> {
        self.rmw(RmwOrder::SeqCst)
    }

    /// Increments and returns the committed value, panicking on overflow.
    pub fn inc(&self) -> usize {
        self.try_inc()
            .unwrap_or_else(|v| panic!("atomic counter overflow at {v}"))
    }
    /// Decrements and returns the committed value, panicking on underflow.
    pub fn dec(&self) -> usize {
        self.try_dec()
            .unwrap_or_else(|v| panic!("atomic counter underflow at {v}"))
    }
    /// Adds `delta` and returns the committed value, panicking on overflow.
    pub fn add(&self, delta: usize) -> usize {
        self.try_add(delta)
            .unwrap_or_else(|v| panic!("atomic counter overflow at {v}"))
    }
    /// Subtracts `delta` and returns the committed value, panicking on underflow.
    pub fn sub(&self, delta: usize) -> usize {
        self.try_sub(delta)
            .unwrap_or_else(|v| panic!("atomic counter underflow at {v}"))
    }
    /// Tries to increment, returning the committed value or observed value.
    pub fn try_inc(&self) -> Result<usize, usize> {
        self.inner.try_inc_and_get()
    }
    /// Tries to decrement, returning the committed value or observed value.
    pub fn try_dec(&self) -> Result<usize, usize> {
        self.inner.try_dec_and_get()
    }
    /// Tries to add `delta`, returning the committed value or observed value.
    pub fn try_add(&self, delta: usize) -> Result<usize, usize> {
        self.inner.try_add_and_get(delta)
    }
    /// Tries to subtract `delta`, returning the committed value or observed value.
    pub fn try_sub(&self, delta: usize) -> Result<usize, usize> {
        self.inner.try_sub_and_get(delta)
    }
    /// Increments if the new value is at most `limit`.
    pub fn try_inc_up_to(&self, limit: usize) -> Result<usize, usize> {
        self.try_add_up_to(1, limit)
    }
    /// Decrements if the new value is at least `floor`.
    pub fn try_dec_down_to(&self, floor: usize) -> Result<usize, usize> {
        self.try_sub_down_to(1, floor)
    }
    /// Adds `delta` if the new value is at most `limit`.
    pub fn try_add_up_to(&self, delta: usize, limit: usize) -> Result<usize, usize> {
        self.inner
            .try_fetch_add_up_to(delta, limit)
            .map(|old| old + delta)
    }
    /// Subtracts `delta` if the new value is at least `floor`.
    pub fn try_sub_down_to(&self, delta: usize, floor: usize) -> Result<usize, usize> {
        self.inner
            .try_fetch_sub_down_to(delta, floor)
            .map(|old| old - delta)
    }
}

impl Default for AtomicCount {
    fn default() -> Self {
        Self::zero()
    }
}
impl From<usize> for AtomicCount {
    fn from(value: usize) -> Self {
        Self::new(value)
    }
}
impl fmt::Debug for AtomicCount {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("AtomicCount")
            .field("value", &self.load())
            .finish()
    }
}
impl fmt::Display for AtomicCount {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.load())
    }
}
