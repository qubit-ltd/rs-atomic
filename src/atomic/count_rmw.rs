// =============================================================================
//    Copyright (c) 2025 - 2026 Haixing Hu.
//
//    SPDX-License-Identifier: Apache-2.0
//
//    Licensed under the Apache License, Version 2.0.
// =============================================================================

//! Restricted read-modify-write views for state counters.

use super::atomic_value::AtomicValue;
use super::rmw::Rmw;
use super::transition;

/// A borrowed counter view exposing only checked counter mutations.
///
/// The view carries the memory ordering selected by its counter's `rmw`,
/// `relaxed`, or `seq_cst` constructor. It is `Copy` and `Clone`, does not own
/// the storage, and intentionally has no load, store, reset, dereference, or
/// arbitrary closure entry point.
///
/// # Type Parameters
///
/// * `T` - The scalar integer value stored by the counter.
///
/// # Examples
///
/// ```
/// use qubit_atomic::AtomicCount;
/// let pending = AtomicCount::new(2);
/// assert_eq!(pending.relaxed().try_inc(), Ok(3));
/// assert_eq!(pending.rmw(qubit_atomic::RmwOrder::AcqRel).try_dec(), Ok(2));
/// ```
#[must_use]
#[derive(Clone, Copy)]
pub struct CountRmw<'a, T: AtomicValue> {
    /// Borrowed scalar RMW view; private to prevent bypassing counter rules.
    value: Rmw<'a, T>,
}

impl<'a, T: AtomicValue> CountRmw<'a, T> {
    /// Wraps a scalar RMW view while keeping its operations restricted.
    ///
    /// This constructor is visible only to the parent atomic module, which
    /// builds views from the counter's private storage.
    ///
    /// # Parameters
    ///
    /// * `value` - The candidate value supplied to the atomic operation.
    pub(super) const fn new(value: Rmw<'a, T>) -> Self {
        Self { value }
    }
}

macro_rules! impl_count_rmw {
    ($ty:ty) => {
        impl CountRmw<'_, $ty> {
            /// Increments by one and returns the committed new value.
            ///
            /// Checked arithmetic is performed before commit; an overflow
            /// rejection means this call does not commit a write. Its reported observation may
            /// be stale by return. The underlying weak-CAS
            /// update may retry after any weak-CAS failure, including spurious failure;
            /// contention can also cause retries, using the selected ordering.
            ///
            /// # Returns
            ///
            /// The new value committed by this operation.
            ///
            /// # Panics
            ///
            /// Panics if increment is outside the type's range; no update is
            /// committed by this call.
            pub fn inc(self) -> $ty {
                self.try_inc()
                    .unwrap_or_else(|v| panic!("counter overflow at {v}"))
            }

            /// Decrements by one and returns the committed new value.
            ///
            /// For `usize`, decrementing zero is rejected; signed values may
            /// cross zero. A weak-CAS failure, including a spurious failure, may retry
            /// the update; contention can also cause retries.
            ///
            /// # Returns
            ///
            /// The new value committed by this operation.
            ///
            /// # Panics
            ///
            /// Panics if this call observes a value at the type's lower bound
            /// and rejects the decrement. This call does not commit a write;
            /// another operation may change the counter before or after the
            /// panic.
            pub fn dec(self) -> $ty {
                self.try_dec()
                    .unwrap_or_else(|v| panic!("counter underflow at {v}"))
            }

            /// Adds `delta` and returns the committed new value.
            ///
            /// # Parameters
            ///
            /// * `delta` - The increment to add.
            ///
            /// # Returns
            ///
            /// The new value committed by this operation.
            ///
            /// # Panics
            ///
            /// Panics if checked addition is out of range. Rejection happens
            /// before write. Any weak-CAS failure, including a spurious failure, may
            /// retry the update; contention can also cause retries.
            #[allow(clippy::should_implement_trait)]
            pub fn add(self, delta: $ty) -> $ty {
                self.try_add(delta)
                    .unwrap_or_else(|v| panic!("counter addition out of range at {v}"))
            }

            /// Subtracts `delta` and returns the committed new value.
            ///
            /// # Parameters
            ///
            /// * `delta` - The decrement to subtract.
            ///
            /// # Returns
            ///
            /// The new value committed by this operation.
            ///
            /// # Panics
            ///
            /// Panics if checked subtraction is out of range. Rejection happens
            /// before write. Any weak-CAS failure, including a spurious failure, may
            /// retry the update; contention can also cause retries.
            #[allow(clippy::should_implement_trait)]
            pub fn sub(self, delta: $ty) -> $ty {
                self.try_sub(delta)
                    .unwrap_or_else(|v| panic!("counter subtraction out of range at {v}"))
            }

            /// Tries to increment by one with the selected RMW ordering.
            ///
            /// # Returns
            ///
            /// `Ok(new)` after commit or `Err(observed)` if increment is out of
            /// range. This call does not commit a write on rejection; its
            /// reported observation may be stale by return; contention can cause
            /// retries.
            ///
            /// # Errors
            ///
            /// Returns the observed value in `Err` when the checked update is
            /// rejected. This call does not commit a write on rejection; its
            /// reported observation may be stale by return. The update may be retried
            /// after any weak-CAS failure, including a spurious failure;
            /// contention can also cause retries.
            pub fn try_inc(self) -> Result<$ty, $ty> {
                self.value.try_inc_and_get()
            }

            /// Tries to decrement by one with the selected RMW ordering.
            ///
            /// # Returns
            ///
            /// `Ok(new)` after commit or `Err(observed)` if decrement is out of
            /// range. Rejection means this call does not commit a write, and
            /// the reported observation may be stale by return; contention can
            /// cause retries.
            ///
            /// # Errors
            ///
            /// Returns the observed value in `Err` when the checked update is
            /// rejected. This call does not commit a write on rejection; its
            /// reported observation may be stale by return. The update may be retried
            /// after any weak-CAS failure, including a spurious failure;
            /// contention can also cause retries.
            pub fn try_dec(self) -> Result<$ty, $ty> {
                self.value.try_dec_and_get()
            }

            /// Tries to add `delta` using checked arithmetic.
            ///
            /// # Parameters
            ///
            /// * `delta` - The increment to add.
            ///
            /// # Returns
            ///
            /// `Ok(new)` after commit or `Err(observed)` if arithmetic is out
            /// of range. Rejection means this call does not commit a write, and
            /// the reported observation may be stale by return. Any weak-CAS
            /// failure, including spurious failure, may retry; contention can
            /// also cause retries.
            ///
            /// # Errors
            ///
            /// Returns the observed value in `Err` when the checked update is
            /// rejected. This call does not commit a write on rejection; its
            /// reported observation may be stale by return. The update may be retried
            /// after any weak-CAS failure, including a spurious failure;
            /// contention can also cause retries.
            pub fn try_add(self, delta: $ty) -> Result<$ty, $ty> {
                self.value.try_add_and_get(delta)
            }

            /// Tries to subtract `delta` using checked arithmetic.
            ///
            /// # Parameters
            ///
            /// * `delta` - The decrement to subtract.
            ///
            /// # Returns
            ///
            /// `Ok(new)` after commit or `Err(observed)` if arithmetic is out
            /// of range. Rejection means this call does not commit a write, and
            /// the reported observation may be stale by return. Any weak-CAS
            /// failure, including spurious failure, may retry; contention can
            /// also cause retries.
            ///
            /// # Errors
            ///
            /// Returns the observed value in `Err` when the checked update is
            /// rejected. This call does not commit a write on rejection; its
            /// reported observation may be stale by return. The update may be retried
            /// after any weak-CAS failure, including a spurious failure;
            /// contention can also cause retries.
            pub fn try_sub(self, delta: $ty) -> Result<$ty, $ty> {
                self.value.try_sub_and_get(delta)
            }
        }
    };
}

impl_count_rmw!(usize);
impl_count_rmw!(isize);

impl CountRmw<'_, usize> {
    /// Increments only if the new value is at most `limit`.
    ///
    /// This is a one-item inclusive upper-bound operation; rejection performs
    /// no write. Any weak-CAS failure, including a spurious failure, may retry
    /// the update against the observed value; contention can also cause
    /// retries.
    ///
    /// # Parameters
    ///
    /// * `limit` - The inclusive maximum value allowed after the update.
    ///
    /// # Returns
    ///
    /// `Ok(new)` if committed, otherwise `Err(observed)`.
    ///
    /// # Errors
    ///
    /// Returns the observed value in `Err` when the checked update is
    /// rejected. This call does not commit a write on rejection; its reported
            /// observation may be stale by return. The update may be retried after
    /// any weak-CAS failure, including a spurious failure; contention can also
    /// cause retries.
    pub fn try_inc_up_to(self, limit: usize) -> Result<usize, usize> {
        self.try_add_up_to(1, limit)
    }

    /// Decrements only if the new value is at least `floor`.
    ///
    /// This is a one-item inclusive lower-bound operation.
    ///
    /// # Parameters
    ///
    /// * `floor` - The inclusive minimum value allowed after the update.
    ///
    /// # Returns
    ///
    /// `Ok(new)` if committed, otherwise `Err(observed)`; rejection does not
    /// write.
    ///
    /// # Errors
    ///
    /// Returns the observed value in `Err` when the checked update is
    /// rejected. This call does not commit a write on rejection; its reported
            /// observation may be stale by return. The update may be retried after
    /// any weak-CAS failure, including a spurious failure; contention can also
    /// cause retries.
    pub fn try_dec_down_to(self, floor: usize) -> Result<usize, usize> {
        self.try_sub_down_to(1, floor)
    }

    /// Adds `delta` only if the checked new value is at most `limit`.
    ///
    /// The bound includes its endpoint. A zero delta still performs an RMW
    /// when the current value is within the bound. The successful value is
    /// derived from the committed scalar old value without another load.
    ///
    /// # Parameters
    ///
    /// * `delta` - The increment to add.
    /// * `limit` - The inclusive maximum value allowed after the update.
    ///
    /// # Returns
    ///
    /// `Ok(new)` if committed, or `Err(observed)` on overflow or bound
    /// rejection.
    ///
    /// # Errors
    ///
    /// Returns the observed value in `Err` when the checked update is
    /// rejected. This call does not commit a write on rejection; its reported
            /// observation may be stale by return. The update may be retried after
    /// any weak-CAS failure, including a spurious failure; contention can also
    /// cause retries.
    pub fn try_add_up_to(self, delta: usize, limit: usize) -> Result<usize, usize> {
        self.value
            .try_fetch_update(|old| transition::add_up_to(old, delta, limit))
            .map(|old| old + delta)
    }

    /// Subtracts `delta` only if the checked new value is at least `floor`.
    ///
    /// The bound includes its endpoint. A zero delta still performs an RMW
    /// when the current value is at least the floor. Success is derived from
    /// the committed old value without another load.
    ///
    /// # Parameters
    ///
    /// * `delta` - The decrement to subtract.
    /// * `floor` - The inclusive minimum value allowed after the update.
    ///
    /// # Returns
    ///
    /// `Ok(new)` if committed, or `Err(observed)` on underflow or bound
    /// rejection.
    ///
    /// # Errors
    ///
    /// Returns the observed value in `Err` when the checked update is
    /// rejected. This call does not commit a write on rejection; its reported
            /// observation may be stale by return. The update may be retried after
    /// any weak-CAS failure, including a spurious failure; contention can also
    /// cause retries.
    pub fn try_sub_down_to(self, delta: usize, floor: usize) -> Result<usize, usize> {
        self.value
            .try_fetch_update(|old| transition::sub_down_to(old, delta, floor))
            .map(|old| old - delta)
    }
}
