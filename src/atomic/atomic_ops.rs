// =============================================================================
//    Copyright (c) 2025 - 2026 Haixing Hu.
//
//    SPDX-License-Identifier: Apache-2.0
//
//    Licensed under the Apache License, Version 2.0.
// =============================================================================

//! # Internal Atomic Operations Trait
//!
//! Defines the internal trait used by [`crate::Atomic<T>`] to delegate common
//! operations to concrete backend implementations.

pub(crate) use super::atomic_try_update::AtomicTryUpdate;

/// Internal common trait for all backend atomic types.
///
/// Provides basic atomic operations including load, store, swap,
/// compare-and-set, and functional updates.
pub trait AtomicOps {
    /// The value type stored in the atomic.
    type Value;

    ///
    /// Loads using an explicit ordering.
    /// # Parameters
    ///
    /// * `ordering` - The memory ordering applied to this backend operation.
    fn load_with_ordering(&self, ordering: std::sync::atomic::Ordering) -> Self::Value;

    ///
    /// Stores using an explicit ordering.
    /// # Parameters
    ///
    /// * `value` - The value to publish into the atomic.
    /// * `ordering` - The memory ordering applied to this backend operation.
    fn store_with_ordering(&self, value: Self::Value, ordering: std::sync::atomic::Ordering);

    ///
    /// Swaps using an explicit ordering.
    /// # Parameters
    ///
    /// * `value` - The candidate value supplied to the atomic operation.
    /// * `ordering` - The memory ordering applied to this backend operation.
    fn swap_with_ordering(&self, value: Self::Value, ordering: std::sync::atomic::Ordering) -> Self::Value;

    /// Performs a strong compare exchange using explicit orderings.
    ///
    /// The operation installs `new` only when the observed value equals
    /// `current`. It returns the previous value on success and the observed
    /// value on failure; unlike a weak compare exchange, it does not fail
    /// spuriously. `failure` must be valid for a load and no stronger than
    /// `success`.
    ///
    /// # Parameters
    ///
    /// * `current` - The value that must be observed for the exchange to
    ///   succeed.
    /// * `new` - The value to install when `current` matches.
    /// * `success` - The ordering used when the exchange succeeds.
    /// * `failure` - The ordering used when the exchange fails.
    ///
    /// # Returns
    ///
    /// `Ok(previous)` on success or `Err(observed)` when the value did not
    /// match.
    fn compare_exchange_with_ordering(
        &self,
        current: Self::Value,
        new: Self::Value,
        success: std::sync::atomic::Ordering,
        failure: std::sync::atomic::Ordering,
    ) -> Result<Self::Value, Self::Value>;

    /// Performs a weak compare-exchange using explicit success and failure
    /// orderings. It installs `new` when the observed value equals `current`,
    /// but may also fail spuriously. `failure` must be a valid load ordering
    /// no stronger than `success`.
    ///
    /// # Parameters
    ///
    /// * `current` - The value that must be observed for the exchange to
    ///   succeed.
    /// * `new` - The value to install when `current` matches.
    /// * `success` - The ordering used when the exchange succeeds.
    /// * `failure` - The ordering used when the exchange fails.
    ///
    /// # Returns
    ///
    /// `Ok(previous)` on success or `Err(observed)` on mismatch or spurious
    /// failure.
    fn compare_exchange_weak_with_ordering(
        &self,
        current: Self::Value,
        new: Self::Value,
        success: std::sync::atomic::Ordering,
        failure: std::sync::atomic::Ordering,
    ) -> Result<Self::Value, Self::Value>;

    /// Runs the backend conditional update with explicit success and failure
    /// orderings. Returning `Some(candidate)` from `f` attempts to commit the
    /// candidate; `None` rejects the observed value. Failed weak
    /// compare-exchanges retry with a newly observed value. `failure` must be
    /// a valid load ordering no stronger than `success`.
    ///
    /// # Type Parameters
    ///
    /// * `F` - A closure that computes a candidate value or rejects an update.
    ///
    /// # Parameters
    ///
    /// * `success` - The ordering used when a candidate is committed.
    /// * `failure` - The ordering used when observing a value without a commit.
    /// * `f` - The retryable closure applied to each observed value.
    ///
    /// # Returns
    ///
    /// `Ok(old_value)` when a candidate is committed, or `Err(value)` when
    /// the closure rejects the observed value.
    fn try_update_with_ordering<F>(
        &self,
        success: std::sync::atomic::Ordering,
        failure: std::sync::atomic::Ordering,
        f: F,
    ) -> Result<Self::Value, Self::Value>
    where
        F: FnMut(Self::Value) -> Option<Self::Value>;

    /// Loads the current value.
    ///
    /// Uses `Acquire` ordering by default.
    ///
    /// # Returns
    ///
    /// The current value.
    #[must_use]
    fn load(&self) -> Self::Value;

    /// Stores a new value.
    ///
    /// Uses `Release` ordering by default.
    ///
    /// # Parameters
    ///
    /// * `value` - The value to publish into the atomic.
    fn store(&self, value: Self::Value);

    /// Swaps the current value with a new value, returning the old
    /// value.
    ///
    /// Uses `AcqRel` ordering by default.
    ///
    /// # Parameters
    ///
    /// * `value` - The candidate value to install atomically.
    ///
    /// # Returns
    ///
    /// The old value.
    #[must_use]
    fn swap(&self, value: Self::Value) -> Self::Value;

    /// Compares and sets the value atomically.
    ///
    /// If the current value equals `current`, sets it to `new` and
    /// returns `Ok(())`. Otherwise, returns `Err(actual)` where
    /// `actual` is the current value.
    ///
    /// Uses `AcqRel` ordering on success and `Acquire` ordering on
    /// failure.
    ///
    /// # Parameters
    ///
    /// * `current` - The expected current value compared with the stored value.
    /// * `new` - The candidate value to publish when the expected value
    ///   matches.
    ///
    /// # Returns
    ///
    /// `Ok(())` when the value was replaced.
    ///
    /// # Errors
    ///
    /// Returns `Err(actual)` with the observed value when the comparison
    /// fails. In that case, `new` is not stored.
    fn compare_set(&self, current: Self::Value, new: Self::Value) -> Result<(), Self::Value>;

    /// Weak version of compare-and-set.
    ///
    /// May spuriously fail even when the comparison succeeds. Should
    /// be used in a loop.
    ///
    /// Uses `AcqRel` ordering on success and `Acquire` ordering on
    /// failure.
    ///
    /// # Parameters
    ///
    /// * `current` - The expected current value compared with the stored value.
    /// * `new` - The candidate value to publish when the expected value
    ///   matches.
    ///
    /// # Returns
    ///
    /// `Ok(())` when the value was replaced.
    ///
    /// # Errors
    ///
    /// Returns `Err(actual)` with the observed value when the comparison
    /// fails, including possible spurious failures. In that case, `new` is not
    /// stored.
    fn compare_set_weak(&self, current: Self::Value, new: Self::Value) -> Result<(), Self::Value>;

    /// Compares and exchanges the value atomically, returning the
    /// previous value.
    ///
    /// If the current value equals `current`, sets it to `new` and
    /// returns the old value. Otherwise, returns the actual current
    /// value.
    ///
    /// This is similar to `compare_set` but always returns the actual
    /// value instead of a Result, which can be more convenient in CAS
    /// loops.
    ///
    /// Uses `AcqRel` ordering on success and `Acquire` ordering on
    /// failure.
    ///
    /// # Parameters
    ///
    /// * `current` - The expected current value compared with the stored value.
    /// * `new` - The candidate value to publish when the expected value
    ///   matches.
    ///
    /// # Returns
    ///
    /// The value before the operation. If it equals `current`, the
    /// operation succeeded for non-floating-point backends. Floating-point
    /// backends compare raw bit patterns, so callers must compare raw bits or
    /// use `compare_set` when they need an explicit success indicator.
    #[must_use]
    fn compare_exchange(&self, current: Self::Value, new: Self::Value) -> Self::Value;

    /// Weak version of compare-and-exchange.
    ///
    /// May spuriously fail even when the comparison succeeds. Should
    /// be used in a loop.
    ///
    /// Uses `AcqRel` ordering on success and `Acquire` ordering on
    /// failure.
    ///
    /// # Parameters
    ///
    /// * `current` - The expected current value compared with the stored value.
    /// * `new` - The candidate value to publish when the expected value
    ///   matches.
    ///
    /// # Returns
    ///
    /// `Ok(previous)` when the value was replaced, or `Err(actual)` when the
    /// comparison failed, including possible spurious failure. The returned
    /// value preserves the observed value in both cases.
    fn compare_exchange_weak(&self, current: Self::Value, new: Self::Value) -> Result<Self::Value, Self::Value>;

    /// Updates the value using a function, returning the old value.
    ///
    /// Internally uses a CAS loop until the update succeeds.
    ///
    /// # Type Parameters
    ///
    /// * `F` - The closure type used to compute each candidate value.
    ///
    /// # Parameters
    ///
    /// * `f` - The callback applied to each observed value; contention may
    ///   invoke it again after a failed compare-exchange. value.
    ///
    /// # Returns
    ///
    /// The old value before the update.
    ///
    /// The closure may be called more than once when concurrent updates cause
    /// CAS retries.
    #[must_use]
    fn fetch_update<F>(&self, f: F) -> Self::Value
    where
        F: FnMut(Self::Value) -> Self::Value;

    /// Updates the value using a function, returning the new value.
    ///
    /// Internally uses a CAS loop until the update succeeds.
    ///
    /// # Type Parameters
    ///
    /// * `F` - The closure type used to compute each candidate value.
    ///
    /// # Parameters
    ///
    /// * `f` - The callback applied to each observed value; contention may
    ///   invoke it again after a failed compare-exchange. value.
    ///
    /// # Returns
    ///
    /// The value committed by the successful update.
    ///
    /// The closure may be called more than once when concurrent updates cause
    /// CAS retries.
    #[must_use]
    fn update_and_get<F>(&self, f: F) -> Self::Value
    where
        F: FnMut(Self::Value) -> Self::Value;

    /// Conditionally updates the value using a function.
    ///
    /// Internally uses a CAS loop until the update succeeds or the closure
    /// rejects the current value by returning `None`.
    ///
    /// # Type Parameters
    ///
    /// * `F` - The closure type used to accept or reject each candidate value.
    ///
    /// # Parameters
    ///
    /// * `f` - The retryable callback; Some(candidate) attempts a commit and
    ///   None rejects the observed value. new value, or `None` to leave the
    ///   atomic unchanged.
    ///
    /// # Returns
    ///
    /// `Some(old_value)` when the update succeeds, or `None` when `f` rejects
    /// the observed current value. The closure may be called more than once
    /// when concurrent updates cause CAS retries.
    #[must_use]
    fn try_update<F>(&self, f: F) -> Option<Self::Value>
    where
        F: FnMut(Self::Value) -> Option<Self::Value>;

    /// Conditionally updates the value using a function, returning the new
    /// value.
    ///
    /// Internally uses a CAS loop until the update succeeds or the closure
    /// rejects the current value by returning `None`.
    ///
    /// # Type Parameters
    ///
    /// * `F` - The closure type used to accept or reject each candidate value.
    ///
    /// # Parameters
    ///
    /// * `f` - The retryable callback; Some(candidate) attempts a commit and
    ///   None rejects the observed value. new value, or `None` to leave the
    ///   atomic unchanged.
    ///
    /// # Returns
    ///
    /// `Some(new_value)` when the update succeeds, or `None` when `f` rejects
    /// the observed current value. The closure may be called more than once
    /// when concurrent updates cause CAS retries.
    #[must_use]
    fn try_update_and_get<F>(&self, f: F) -> Option<Self::Value>
    where
        F: FnMut(Self::Value) -> Option<Self::Value>;
}
