// =============================================================================
//    Copyright (c) 2025 - 2026 Haixing Hu.
//
//    SPDX-License-Identifier: Apache-2.0
//
//    Licensed under the Apache License, Version 2.0.
// =============================================================================

//! Non-negative atomic state counter.

use std::fmt;

use super::atomic::Atomic;
use super::count_rmw::CountRmw;
use super::rmw_order::RmwOrder;

/// An atomic non-negative counter whose checked updates return their new value.
///
/// Updates use AcqRel ordering by default. A checked update may retry after any
/// weak compare-exchange failure, including a spurious failure; contention can
/// also cause retries. Each successful call returns its own committed value.
/// Rejected checked operations return the value observed by the rejecting
/// attempt and do not write. A concurrent update may change the current value
/// before the error is returned; for example, an underflow rejected after
/// observing zero still reports zero if another thread increments immediately
/// afterward. This counter has no reset or arbitrary update operation, so its
/// non-negative state cannot be bypassed through this
/// API.
///
/// # Examples
///
/// ```
/// use qubit_atomic::AtomicCount;
///
/// let active = AtomicCount::new(1);
/// if active.dec() == 0 {
///     // This operation performed the last active-to-zero transition.
/// }
/// assert_eq!(active.try_dec(), Err(0));
/// ```
///
/// A destructor should handle invariant failures without panicking during
/// unwinding:
///
/// ```
/// use qubit_atomic::AtomicCount;
///
/// struct Permit<'a>(&'a AtomicCount);
/// impl Drop for Permit<'_> {
///     fn drop(&mut self) {
///         if let Err(observed) = self.0.try_dec() {
///             eprintln!("counter invariant violated at {observed}");
///         }
///     }
/// }
/// let active = AtomicCount::new(1);
/// let _permit = Permit(&active);
/// ```
#[repr(transparent)]
pub struct AtomicCount {
    /// Atomic storage for the counter value.
    inner: Atomic<usize>,
}

impl AtomicCount {
    /// Creates a counter initialized to `value`.
    ///
    /// The value is stored directly in the `usize` atomic backend and can be
    /// used in a static initializer.
    ///
    /// # Parameters
    ///
    /// * `value` - The candidate value supplied to the atomic operation.
    ///
    /// # Returns
    ///
    /// A counter whose initial value is `value`.
    ///
    /// # Examples
    ///
    /// ```
    /// use qubit_atomic::AtomicCount;
    /// let count = AtomicCount::new(3);
    /// assert_eq!(count.load(), 3);
    /// ```
    #[must_use = "use the returned value"]
    pub const fn new(value: usize) -> Self {
        Self {
            inner: Atomic::<usize>::const_new(value),
        }
    }

    /// Creates a counter initialized to zero.
    ///
    /// This is equivalent to `AtomicCount::new(0)` and is also usable in a
    /// static initializer.
    ///
    /// # Returns
    ///
    /// A zero-valued counter.
    ///
    /// # Examples
    ///
    /// ```
    /// use qubit_atomic::AtomicCount;
    /// assert!(AtomicCount::zero().is_zero());
    /// ```
    #[must_use = "use the returned value"]
    pub const fn zero() -> Self {
        Self::new(0)
    }

    /// Loads one snapshot of the counter using Acquire ordering.
    ///
    /// This is an observation only; another thread may update the counter
    /// immediately after the load.
    ///
    /// # Returns
    ///
    /// The value observed by this load.
    #[must_use = "use the returned value"]
    pub fn load(&self) -> usize {
        self.inner.load()
    }

    /// Loads one snapshot using Relaxed ordering, without synchronization.
    ///
    /// Use this for sampling when the count does not publish other data.
    ///
    /// # Returns
    ///
    /// The value observed by this load.
    #[must_use = "use the returned value"]
    pub fn load_relaxed(&self) -> usize {
        self.inner.load_relaxed()
    }

    /// Loads one snapshot using SeqCst ordering.
    ///
    /// This participates in the sequentially consistent order for SeqCst
    /// operations; it does not make a multi-atomic protocol transactional.
    ///
    /// # Returns
    ///
    /// The value observed by this load.
    #[must_use = "use the returned value"]
    pub fn load_seq_cst(&self) -> usize {
        self.inner.load_seq_cst()
    }

    /// Reports whether one Acquire snapshot equals zero.
    ///
    /// The result is observational and may be stale immediately after return.
    ///
    /// # Returns
    ///
    /// `true` if the observed value is zero; otherwise `false`.
    #[must_use = "use the returned value"]
    pub fn is_zero(&self) -> bool {
        self.load() == 0
    }

    /// Reports whether one Acquire snapshot is greater than zero.
    ///
    /// The result is observational and does not reserve or own any counted
    /// resource.
    ///
    /// # Returns
    ///
    /// `true` if the observed value is positive; otherwise `false`.
    #[must_use = "use the returned value"]
    pub fn is_positive(&self) -> bool {
        self.load() > 0
    }

    /// Creates a borrowed mutation view using `order` for its RMW operations.
    ///
    /// The view does not own the counter and cannot load, store, reset, or
    /// expose its backend. Checked updates use a weak-CAS retry loop. Any
    /// failed weak CAS, including a spurious failure, may cause another
    /// attempt; contention can also cause retries.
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
    pub fn rmw(&self, order: RmwOrder) -> CountRmw<'_, usize> {
        CountRmw::new(self.inner.rmw(order))
    }

    /// Creates a borrowed mutation view using Relaxed RMW ordering.
    ///
    /// Successful operations provide atomicity but no acquire/release
    /// synchronization.
    ///
    /// # Returns
    ///
    /// A view borrowing this counter with Relaxed ordering.
    #[must_use = "use the returned value"]
    pub fn relaxed(&self) -> CountRmw<'_, usize> {
        self.rmw(RmwOrder::Relaxed)
    }

    /// Creates a borrowed mutation view using SeqCst RMW ordering.
    ///
    /// Successful operations participate in the sequentially consistent
    /// order for SeqCst operations.
    ///
    /// # Returns
    ///
    /// A view borrowing this counter with SeqCst ordering.
    #[must_use = "use the returned value"]
    pub fn seq_cst(&self) -> CountRmw<'_, usize> {
        self.rmw(RmwOrder::SeqCst)
    }

    /// Increments by one and returns the value committed by this operation.
    ///
    /// The checked update uses weak compare-exchange; any failure, including a
    /// spurious failure, may restart the attempt, and contention can also cause
    /// retries. The arithmetic is checked before commit, so overflow does not
    /// modify the counter.
    ///
    /// # Returns
    ///
    /// The new count after the successful increment.
    ///
    /// # Panics
    ///
    /// Panics if the count is `usize::MAX`; the counter remains unchanged by
    /// this operation.
    pub fn inc(&self) -> usize {
        self.try_inc()
            .unwrap_or_else(|v| panic!("atomic counter overflow at {v}"))
    }

    /// Decrements by one and returns the value committed by this operation.
    ///
    /// The returned zero identifies the unique operation that changed one to
    /// zero for that transition. A failed weak CAS, including a spurious
    /// failure, retries against the latest observed state; contention can also
    /// cause retries.
    ///
    /// # Returns
    ///
    /// The new count after the successful decrement.
    ///
    /// # Panics
    ///
    /// Panics if this call observes zero and rejects the decrement. This call
    /// does not commit a write; another operation may change the counter before
    /// or after the panic.
    pub fn dec(&self) -> usize {
        self.try_dec()
            .unwrap_or_else(|v| panic!("atomic counter underflow at {v}"))
    }

    /// Adds `delta` and returns the value committed by this operation.
    ///
    /// # Parameters
    ///
    /// * `delta` - The increment to add.
    ///
    /// # Returns
    ///
    /// The committed new count.
    ///
    /// # Panics
    ///
    /// Panics if addition exceeds `usize::MAX`; no update is committed by this
    /// call. The checked weak-CAS loop may retry after a spurious failure or
    /// contention.
    pub fn add(&self, delta: usize) -> usize {
        self.try_add(delta)
            .unwrap_or_else(|v| panic!("atomic counter overflow at {v}"))
    }

    /// Subtracts `delta` and returns the value committed by this operation.
    ///
    /// # Parameters
    ///
    /// * `delta` - The decrement to subtract.
    ///
    /// # Returns
    ///
    /// The committed new count.
    ///
    /// # Panics
    ///
    /// Panics if subtraction would make the count negative; no update is
    /// committed by this call. Concurrent updates are handled by retrying the
    /// checked CAS loop.
    pub fn sub(&self, delta: usize) -> usize {
        self.try_sub(delta)
            .unwrap_or_else(|v| panic!("atomic counter underflow at {v}"))
    }

    /// Tries to increment by one and return the committed count.
    ///
    /// # Returns
    ///
    /// `Ok(new)` after commit, or `Err(observed)` if the count is already
    /// `usize::MAX`. This call does not commit a write on rejection, and the
    /// reported observation may be stale by the time this method returns.
    /// After any weak-CAS failure, including a spurious failure, the update may
    /// retry; contention can also cause retries.
    ///
    /// # Errors
    ///
    /// Returns the observed value in `Err` when the checked update is
    /// rejected. This call does not commit a write on rejection; its reported
    /// observation may be stale by return. The update may be retried after
    /// any weak-CAS failure, including a spurious failure; contention can also
    /// cause retries.
    pub fn try_inc(&self) -> Result<usize, usize> {
        self.rmw(RmwOrder::AcqRel).try_inc()
    }

    /// Tries to decrement by one and return the committed count.
    ///
    /// # Returns
    ///
    /// `Ok(new)` after commit, or `Err(0)` when this call observes zero and
    /// rejects the decrement. Rejection means this call does not commit a
    /// write; the reported observation may be stale by return. Weak-CAS
    /// failure, including spurious failure, or contention can cause another
    /// attempt.
    ///
    /// # Errors
    ///
    /// Returns the observed value in `Err` when the checked update is
    /// rejected. This call does not commit a write on rejection; its reported
    /// observation may be stale by return. The update may be retried after
    /// any weak-CAS failure, including a spurious failure; contention can also
    /// cause retries.
    pub fn try_dec(&self) -> Result<usize, usize> {
        self.rmw(RmwOrder::AcqRel).try_dec()
    }

    /// Tries to add `delta` without overflowing.
    ///
    /// # Parameters
    ///
    /// * `delta` - The increment to add. when accepted.
    ///
    /// # Returns
    ///
    /// `Ok(new)` after commit or `Err(observed)` if checked addition overflows.
    /// Rejection means this call does not commit a write; the reported
    /// observation may be stale by return. The update may retry after any
    /// weak-CAS failure, including spurious failure; contention can also cause
    /// retries.
    ///
    /// # Errors
    ///
    /// Returns the observed value in `Err` when the checked update is
    /// rejected. This call does not commit a write on rejection; its reported
    /// observation may be stale by return. The update may be retried after
    /// any weak-CAS failure, including a spurious failure; contention can also
    /// cause retries.
    pub fn try_add(&self, delta: usize) -> Result<usize, usize> {
        self.rmw(RmwOrder::AcqRel).try_add(delta)
    }

    /// Tries to subtract `delta` without underflowing.
    ///
    /// # Parameters
    ///
    /// * `delta` - The decrement to subtract. RMW when accepted.
    ///
    /// # Returns
    ///
    /// `Ok(new)` after commit or `Err(observed)` if subtraction underflows.
    /// Rejection means this call does not commit a write; the reported
    /// observation may be stale by return. The update may retry after any
    /// weak-CAS failure, including spurious failure; contention can also cause
    /// retries.
    ///
    /// # Errors
    ///
    /// Returns the observed value in `Err` when the checked update is
    /// rejected. This call does not commit a write on rejection; its reported
    /// observation may be stale by return. The update may be retried after
    /// any weak-CAS failure, including a spurious failure; contention can also
    /// cause retries.
    pub fn try_sub(&self, delta: usize) -> Result<usize, usize> {
        self.rmw(RmwOrder::AcqRel).try_sub(delta)
    }

    /// Increments only if the new value is at most `limit`.
    ///
    /// The bound is inclusive. The limit is supplied for this operation only;
    /// it is not atomically coupled to a separate capacity value.
    ///
    /// # Parameters
    ///
    /// * `limit` - The inclusive maximum value allowed after the update.
    ///
    /// # Returns
    ///
    /// `Ok(new)` if committed, or `Err(observed)` if the increment overflows
    /// or exceeds the limit. This call does not commit a write on rejection.
    /// Its reported observation may be stale by return. Weak-CAS failure,
    /// including spurious failure, may cause another attempt; contention can
    /// also cause retries.
    ///
    /// # Errors
    ///
    /// Returns the observed value in `Err` when the checked update is
    /// rejected. This call does not commit a write on rejection; its reported
    /// observation may be stale by return. The update may be retried after
    /// any weak-CAS failure, including a spurious failure; contention can also
    /// cause retries.
    pub fn try_inc_up_to(&self, limit: usize) -> Result<usize, usize> {
        self.try_add_up_to(1, limit)
    }

    /// Decrements only if the new value is at least `floor`.
    ///
    /// The floor is inclusive and checked against the result of this decrement.
    ///
    /// # Parameters
    ///
    /// * `floor` - The inclusive minimum value allowed after the update.
    ///
    /// # Returns
    ///
    /// `Ok(new)` if committed, or `Err(observed)` if subtraction underflows or
    /// would cross below the floor. This call does not commit a write on
    /// rejection. Its reported observation may be stale by return. Weak-CAS
    /// failure, including spurious failure, may cause another attempt;
    /// contention can also cause retries.
    ///
    /// # Errors
    ///
    /// Returns the observed value in `Err` when the checked update is
    /// rejected. This call does not commit a write on rejection; its reported
    /// observation may be stale by return. The update may be retried after
    /// any weak-CAS failure, including a spurious failure; contention can also
    /// cause retries.
    pub fn try_dec_down_to(&self, floor: usize) -> Result<usize, usize> {
        self.try_sub_down_to(1, floor)
    }

    /// Adds `delta` only if the checked new value is at most `limit`.
    ///
    /// Both the arithmetic range and inclusive bound are checked on each CAS
    /// attempt. Zero delta is accepted when the current value is within limit.
    ///
    /// # Parameters
    ///
    /// * `delta` - The increment to add.
    /// * `limit` - The inclusive maximum value allowed after the update.
    ///
    /// # Returns
    ///
    /// `Ok(new)` if committed, or `Err(observed)` if it overflows or exceeds
    /// the limit. Failure performs no write. The successful result is derived
    /// from the scalar operation's committed old value without reloading.
    ///
    /// # Errors
    ///
    /// Returns the observed value in `Err` when the checked update is
    /// rejected. This call does not commit a write on rejection; its reported
    /// observation may be stale by return. The update may be retried after
    /// any weak-CAS failure, including a spurious failure; contention can also
    /// cause retries.
    pub fn try_add_up_to(&self, delta: usize, limit: usize) -> Result<usize, usize> {
        self.rmw(RmwOrder::AcqRel).try_add_up_to(delta, limit)
    }

    /// Subtracts `delta` only if the checked new value is at least `floor`.
    ///
    /// The inclusive lower bound is evaluated against the candidate new value.
    /// Zero delta is accepted when the current value is at least the floor.
    ///
    /// # Parameters
    ///
    /// * `delta` - The decrement to subtract.
    /// * `floor` - The inclusive minimum value allowed after the update.
    ///
    /// # Returns
    ///
    /// `Ok(new)` if committed, or `Err(observed)` if it underflows or falls
    /// below the floor. Failure performs no write. Weak-CAS failure, including
    /// spurious failure, may cause another attempt; contention can also cause
    /// retries. The successful result is derived from the committed old value
    /// without reload.
    ///
    /// # Errors
    ///
    /// Returns the observed value in `Err` when the checked update is
    /// rejected. This call does not commit a write on rejection; its reported
    /// observation may be stale by return. The update may be retried after
    /// any weak-CAS failure, including a spurious failure; contention can also
    /// cause retries.
    pub fn try_sub_down_to(&self, delta: usize, floor: usize) -> Result<usize, usize> {
        self.rmw(RmwOrder::AcqRel).try_sub_down_to(delta, floor)
    }
}

impl Default for AtomicCount {
    /// Constructs a zero-valued counter.
    fn default() -> Self {
        Self::zero()
    }
}

impl From<usize> for AtomicCount {
    /// Constructs a counter from an initial non-negative value.
    ///
    /// # Parameters
    ///
    /// * `value` - The candidate value supplied to the atomic operation.
    ///
    /// # Returns
    ///
    /// A counter initialized to `value`.
    fn from(value: usize) -> Self {
        Self::new(value)
    }
}

impl fmt::Debug for AtomicCount {
    /// Formats one Acquire snapshot with the counter type name.
    ///
    /// # Parameters
    ///
    /// * `f` - The formatter that receives this value’s representation.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("AtomicCount").field("value", &self.load()).finish()
    }
}

impl fmt::Display for AtomicCount {
    /// Formats one Acquire snapshot as a decimal integer.
    ///
    /// # Parameters
    ///
    /// * `f` - The formatter that receives this value’s representation.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.load())
    }
}
