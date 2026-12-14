// =============================================================================
//    Copyright (c) 2025 - 2026 Haixing Hu.
//
//    SPDX-License-Identifier: Apache-2.0
//
//    Licensed under the Apache License, Version 2.0.
// =============================================================================

//! Signed atomic state counter.

use std::fmt;

use super::atomic::Atomic;
use super::count_rmw::CountRmw;
use super::rmw_order::RmwOrder;

/// An atomic signed counter for values that may cross zero.
///
/// Checked updates use AcqRel ordering by default. A failed weak
/// compare-exchange, including a spurious failure, may retry the update;
/// contention can also cause retries. Each success returns the value committed
/// by that operation; a rejected update returns its observed value without
/// writing. A concurrent update may change the current value before an error is
/// returned. For example, if `try_dec()` observes `isize::MIN`, it rejects
/// the decrement without writing and returns `Err(isize::MIN)`, even if
/// another thread increments the counter before the error is returned.
/// Ordinary decrements can cross zero. Batch bounds are intentionally
/// unavailable because signed deltas could reverse direction and defeat a
/// one-sided limit.
///
/// # Examples
///
/// ```
/// use qubit_atomic::AtomicSignedCount;
/// let backlog = AtomicSignedCount::zero();
/// assert_eq!(backlog.add(4), 4);
/// assert_eq!(backlog.add(-7), -3);
/// assert!(backlog.is_negative());
/// assert_eq!(backlog.relaxed().try_inc(), Ok(-2));
/// ```
///
/// Batch bounded methods are available only on the unsigned counter view:
///
/// ```compile_fail
/// use qubit_atomic::AtomicSignedCount;
/// let count = AtomicSignedCount::zero();
/// count.relaxed().try_add_up_to(1, 10);
/// ```
#[repr(transparent)]
pub struct AtomicSignedCount {
    /// Atomic storage for the signed counter value.
    inner: Atomic<isize>,
}

impl AtomicSignedCount {
    /// Creates a counter initialized to `value`.
    ///
    /// The value is stored directly in the `isize` atomic backend and can be
    /// used in a static initializer.
    ///
    /// # Parameters
    ///
    /// * `value` - The candidate value supplied to the atomic operation.
    ///
    /// # Returns
    ///
    /// A counter initialized to `value`.
    ///
    /// # Examples
    ///
    /// ```
    /// use qubit_atomic::AtomicSignedCount;
    /// assert_eq!(AtomicSignedCount::new(-3).load(), -3);
    /// ```
    #[must_use = "use the returned value"]
    pub const fn new(value: isize) -> Self {
        Self {
            inner: Atomic::<isize>::const_new(value),
        }
    }

    /// Creates a counter initialized to zero.
    ///
    /// # Returns
    ///
    /// A zero-valued signed counter.
    #[must_use = "use the returned value"]
    pub const fn zero() -> Self {
        Self::new(0)
    }

    /// Loads one snapshot using Acquire ordering.
    ///
    /// Another thread may update the counter immediately after this
    /// observation.
    ///
    /// # Returns
    ///
    /// The value observed by the load.
    #[must_use = "use the returned value"]
    pub fn load(&self) -> isize {
        self.inner.load()
    }

    /// Loads one snapshot using Relaxed ordering without synchronization.
    ///
    /// # Returns
    ///
    /// The value observed by the load.
    #[must_use = "use the returned value"]
    pub fn load_relaxed(&self) -> isize {
        self.inner.load_relaxed()
    }

    /// Loads one snapshot using SeqCst ordering.
    ///
    /// SeqCst ordering does not make operations on multiple atomics
    /// transactional.
    ///
    /// # Returns
    ///
    /// The value observed by the load.
    #[must_use = "use the returned value"]
    pub fn load_seq_cst(&self) -> isize {
        self.inner.load_seq_cst()
    }

    /// Reports whether one Acquire snapshot equals zero.
    ///
    /// # Returns
    ///
    /// `true` if the observed value is zero; otherwise `false`.
    #[must_use = "use the returned value"]
    pub fn is_zero(&self) -> bool {
        self.load() == 0
    }

    /// Reports whether one Acquire snapshot is positive.
    ///
    /// # Returns
    ///
    /// `true` if the observed value is greater than zero; otherwise `false`.
    #[must_use = "use the returned value"]
    pub fn is_positive(&self) -> bool {
        self.load() > 0
    }

    /// Reports whether one Acquire snapshot is negative.
    ///
    /// # Returns
    ///
    /// `true` if the observed value is less than zero; otherwise `false`.
    #[must_use = "use the returned value"]
    pub fn is_negative(&self) -> bool {
        self.load() < 0
    }

    /// Creates a borrowed mutation view using `order` for its RMW operations.
    ///
    /// The view cannot load, store, reset, or expose this counter's backend.
    /// A weak-CAS failure, including a spurious failure, may retry the update;
    /// contention can also cause retries.
    ///
    /// # Parameters
    ///
    /// * `order` - The selected RmwOrder, which determines success and failure
    ///   orderings.
    ///
    /// # Returns
    ///
    /// A copyable view borrowing this counter.
    #[must_use = "use the returned value"]
    pub fn rmw(&self, order: RmwOrder) -> CountRmw<'_, isize> {
        CountRmw::new(self.inner.rmw(order))
    }

    /// Creates a borrowed mutation view using Relaxed RMW ordering.
    ///
    /// This provides atomic updates without acquire/release synchronization.
    ///
    /// # Returns
    ///
    /// A Relaxed view borrowing this counter.
    #[must_use = "use the returned value"]
    pub fn relaxed(&self) -> CountRmw<'_, isize> {
        self.rmw(RmwOrder::Relaxed)
    }

    /// Creates a borrowed mutation view using SeqCst RMW ordering.
    ///
    /// Successful operations participate in the SeqCst order.
    ///
    /// # Returns
    ///
    /// A SeqCst view borrowing this counter.
    #[must_use = "use the returned value"]
    pub fn seq_cst(&self) -> CountRmw<'_, isize> {
        self.rmw(RmwOrder::SeqCst)
    }

    /// Increments by one and returns the committed value.
    ///
    /// Checked addition occurs before commit. Any failed weak CAS, including a
    /// spurious failure, may retry the update; contention can also cause
    /// retries. Overflow causes a panic without writing.
    ///
    /// # Returns
    ///
    /// The signed count after this increment.
    ///
    /// # Panics
    ///
    /// Panics if the value is `isize::MAX`; this operation does not modify it.
    pub fn inc(&self) -> isize {
        self.try_inc()
            .unwrap_or_else(|v| panic!("atomic signed counter overflow at {v}"))
    }

    /// Decrements by one and returns the committed value.
    ///
    /// Signed counters may pass through zero into negative values. The update
    /// may retry after any weak-CAS failure, including a spurious failure;
    /// contention can also cause retries. Underflow does not write.
    ///
    /// # Returns
    ///
    /// The signed count after this decrement.
    ///
    /// # Panics
    ///
    /// Panics if this call observes `isize::MIN` and rejects the decrement.
    /// This call does not commit a write; another operation may change the
    /// counter before or after the panic.
    pub fn dec(&self) -> isize {
        self.try_dec()
            .unwrap_or_else(|v| panic!("atomic signed counter underflow at {v}"))
    }

    /// Adds a signed delta and returns the committed value.
    ///
    /// # Parameters
    ///
    /// * `delta` - The increment to add.
    ///
    /// # Returns
    ///
    /// The new signed count after commit.
    ///
    /// # Panics
    ///
    /// Panics if the result is outside the `isize` range. The failed operation
    /// performs no write. Any failed weak CAS, including a spurious failure,
    /// may retry the update; contention can also cause retries.
    pub fn add(&self, delta: isize) -> isize {
        self.try_add(delta)
            .unwrap_or_else(|v| panic!("atomic signed counter addition out of range at {v}"))
    }

    /// Subtracts a signed delta and returns the committed value.
    ///
    /// Subtracting a negative delta increases the count.
    ///
    /// # Parameters
    ///
    /// * `delta` - The decrement to subtract.
    ///
    /// # Returns
    ///
    /// The new signed count after commit.
    ///
    /// # Panics
    ///
    /// Panics if the result is outside the `isize` range. The failed operation
    /// performs no write. Any failed weak CAS, including a spurious failure,
    /// may retry the update; contention can also cause retries.
    pub fn sub(&self, delta: isize) -> isize {
        self.try_sub(delta)
            .unwrap_or_else(|v| panic!("atomic signed counter subtraction out of range at {v}"))
    }

    /// Tries to increment by one.
    ///
    /// # Returns
    ///
    /// `Ok(new)` after commit or `Err(observed)` if increment would overflow.
    /// This call does not commit a write on rejection; its reported
    /// observation may be stale by return. Any failed weak CAS, including a
    /// spurious failure, may retry using the observed value; contention can
    /// also cause retries.
    ///
    /// # Errors
    ///
    /// Returns the observed value in `Err` when the checked update is
    /// rejected. This call does not commit a write on rejection; its reported
    /// observation may be stale by return. The update may be retried after
    /// any weak-CAS failure, including a spurious failure; contention can also
    /// cause retries.
    pub fn try_inc(&self) -> Result<isize, isize> {
        self.rmw(RmwOrder::AcqRel).try_inc()
    }

    /// Tries to decrement by one, including transitions below zero.
    ///
    /// # Returns
    ///
    /// `Ok(new)` after commit or `Err(observed)` if this call observes
    /// `isize::MIN` and rejects the decrement. Rejection means this call does
    /// not commit a write; the reported observation may be stale by return.
    ///
    /// # Errors
    ///
    /// Returns the observed value in `Err` when the checked update is
    /// rejected. This call does not commit a write on rejection; its reported
    /// observation may be stale by return. The update may be retried after
    /// any weak-CAS failure, including a spurious failure; contention can also
    /// cause retries.
    pub fn try_dec(&self) -> Result<isize, isize> {
        self.rmw(RmwOrder::AcqRel).try_dec()
    }

    /// Tries to add a signed delta.
    ///
    /// # Parameters
    ///
    /// * `delta` - The increment to add.
    ///
    /// # Returns
    ///
    /// `Ok(new)` if checked addition commits, or `Err(observed)` if it would
    /// overflow or underflow. This call does not commit a write on rejection;
    /// the reported observation may be stale by return. Any weak-CAS failure,
    /// including spurious failure, may retry; contention can also cause
    /// retries.
    ///
    /// # Errors
    ///
    /// Returns the observed value in `Err` when the checked update is
    /// rejected. This call does not commit a write on rejection; its reported
    /// observation may be stale by return. The update may be retried after
    /// any weak-CAS failure, including a spurious failure; contention can also
    /// cause retries.
    pub fn try_add(&self, delta: isize) -> Result<isize, isize> {
        self.rmw(RmwOrder::AcqRel).try_add(delta)
    }

    /// Tries to subtract a signed delta.
    ///
    /// # Parameters
    ///
    /// * `delta` - The decrement to subtract.
    ///
    /// # Returns
    ///
    /// `Ok(new)` if checked subtraction commits, or `Err(observed)` if it would
    /// overflow or underflow. This call does not commit a write on rejection;
    /// the reported observation may be stale by return. Any weak-CAS failure,
    /// including spurious failure, may retry; contention can also cause
    /// retries.
    ///
    /// # Errors
    ///
    /// Returns the observed value in `Err` when the checked update is
    /// rejected. This call does not commit a write on rejection; its reported
    /// observation may be stale by return. The update may be retried after
    /// any weak-CAS failure, including a spurious failure; contention can also
    /// cause retries.
    pub fn try_sub(&self, delta: isize) -> Result<isize, isize> {
        self.rmw(RmwOrder::AcqRel).try_sub(delta)
    }
}

impl Default for AtomicSignedCount {
    /// Constructs a zero-valued signed counter.
    fn default() -> Self {
        Self::zero()
    }
}

impl From<isize> for AtomicSignedCount {
    /// Constructs a counter from an initial signed value.
    ///
    /// # Parameters
    ///
    /// * `value` - The candidate value supplied to the atomic operation.
    ///
    /// # Returns
    ///
    /// A counter initialized to `value`.
    fn from(value: isize) -> Self {
        Self::new(value)
    }
}

impl fmt::Debug for AtomicSignedCount {
    /// Formats one Acquire snapshot with the counter type name.
    ///
    /// # Parameters
    ///
    /// * `f` - The formatter that receives this value’s representation.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("AtomicSignedCount")
            .field("value", &self.load())
            .finish()
    }
}

impl fmt::Display for AtomicSignedCount {
    /// Formats one Acquire snapshot as a decimal integer.
    ///
    /// # Parameters
    ///
    /// * `f` - The formatter that receives this value’s representation.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.load())
    }
}
