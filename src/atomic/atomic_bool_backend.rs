// =============================================================================
//    Copyright (c) 2025 - 2026 Haixing Hu.
//
//    SPDX-License-Identifier: Apache-2.0
//
//    Licensed under the Apache License, Version 2.0.
// =============================================================================

//! # Atomic Boolean
//!
//! Provides an easy-to-use atomic boolean type with sensible default memory
//! orderings.

use std::sync::atomic::AtomicBool as StdAtomicBool;
use std::sync::atomic::Ordering;

use crate::atomic::atomic_ops::AtomicOps;

/// Atomic boolean type.
///
/// Provides easy-to-use atomic operations with automatic memory ordering
/// selection. All methods are thread-safe and can be shared across threads.
///
/// # Memory Ordering Strategy
///
/// This type uses carefully selected default memory orderings:
///
/// - **Read operations** (`load`): Use `Acquire` ordering. This synchronizes
///   with a `Release` store or its release sequence only when this load
///   observes that store or sequence; writes sequenced before the release are
///   then visible after this load.
///
/// - **Write operations** (`store`): Use `Release` ordering to publish prior
///   writes to an acquire operation only when it observes this store or its
///   release sequence.
///
/// - **Read-Modify-Write operations** (`swap`, `compare_set`, `fetch_*`): The
///   acquire read side synchronizes only when it reads from a release operation
///   or its release sequence. A successful write side publishes prior writes.
///
/// - **CAS failure**: Uses `Acquire` ordering for the value actually observed;
///   it synchronizes only if that value came from a release operation or its
///   release sequence.
///
/// These orderings provide a balance between performance and correctness
/// for typical concurrent programming patterns.
///
/// A successful `set_if_false(true)` elects a claimant; it does not mean that
/// the claimant has finished initializing data. Publish completed data with a
/// later `store(true)` on a separate ready flag, and have readers observe that
/// flag with `load()` before accessing the published data.
///
/// # Features
///
/// - Automatic memory ordering selection
/// - Rich set of boolean-specific operations
/// - Thin `#[repr(transparent)]` wrapper with inline forwarding methods
/// - Access to underlying type via `inner()` for advanced use cases
///
/// # Examples
///
/// ```rust
/// use qubit_atomic::atomic::primitive::AtomicBool;
/// use std::sync::Arc;
/// use std::thread;
///
/// let flag = Arc::new(AtomicBool::new(false));
/// let flag_clone = flag.clone();
///
/// let handle = thread::spawn(move || {
///     flag_clone.store(true);
/// });
///
/// handle.join().unwrap();
/// assert_eq!(flag.load(), true);
/// ```
#[repr(transparent)]
pub struct AtomicBoolBackend {
    /// Standard-library atomic boolean used as the storage backend.
    inner: StdAtomicBool,
}

impl AtomicBoolBackend {
    /// Creates a new atomic boolean.
    ///
    /// # Parameters
    ///
    /// * `value` - The initial value.
    ///
    /// # Returns
    ///
    /// An atomic boolean initialized to `value`.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use qubit_atomic::Atomic;
    ///
    /// let flag = Atomic::<bool>::new(false);
    /// assert_eq!(flag.load(), false);
    /// ```
    #[must_use]
    #[inline]
    pub const fn new(value: bool) -> Self {
        Self {
            inner: StdAtomicBool::new(value),
        }
    }

    /// Gets the current value.
    ///
    /// # Memory Ordering
    ///
    /// Uses `Acquire` ordering. It synchronizes with a release store or its
    /// release sequence only if this load observes it. In that case:
    /// - Writes sequenced before that release are visible after this load.
    /// - Prevents reordering of subsequent reads/writes before this load.
    ///
    /// An acquire load alone does not establish synchronization with every
    /// release.
    ///
    /// # Returns
    ///
    /// The current value.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use qubit_atomic::Atomic;
    ///
    /// let flag = Atomic::<bool>::new(true);
    /// assert_eq!(flag.load(), true);
    /// ```
    #[must_use]
    #[inline]
    pub fn load(&self) -> bool {
        self.inner.load(Ordering::Acquire)
    }

    /// Sets a new value.
    ///
    /// # Parameters
    ///
    /// * `value` - The new value to set.
    ///
    /// # Memory Ordering
    ///
    /// Uses `Release` ordering. This ensures that:
    /// - All prior writes in this thread are visible to other threads that
    ///   perform an `Acquire` load that observes this store or its release
    ///   sequence.
    /// - Prevents reordering of prior reads/writes after this store.
    ///
    /// This is appropriate for publishing shared state to other threads.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use qubit_atomic::Atomic;
    ///
    /// let flag = Atomic::<bool>::new(false);
    /// flag.store(true);
    /// assert_eq!(flag.load(), true);
    /// ```
    #[inline]
    pub fn store(&self, value: bool) {
        self.inner.store(value, Ordering::Release);
    }

    /// Swaps the current value with a new value, returning the old value.
    ///
    /// # Parameters
    ///
    /// * `value` - The new value to swap in.
    ///
    /// # Memory Ordering
    ///
    /// Uses `AcqRel` ordering. This ensures that:
    /// - **Acquire read side**: Synchronizes with a release operation or its
    ///   release sequence only when this RMW reads from it; preceding writes
    ///   are then visible after this operation.
    /// - **Release**: All prior writes in this thread are visible to other
    ///   threads whose acquire operation reads from this successful write or
    ///   its release sequence.
    ///
    /// # Returns
    ///
    /// The old value.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use qubit_atomic::Atomic;
    ///
    /// let flag = Atomic::<bool>::new(false);
    /// let old = flag.swap(true);
    /// assert_eq!(old, false);
    /// assert_eq!(flag.load(), true);
    /// ```
    #[must_use]
    #[inline]
    pub fn swap(&self, value: bool) -> bool {
        self.inner.swap(value, Ordering::AcqRel)
    }

    /// Compares and sets the value atomically.
    ///
    /// If the current value equals `current`, sets it to `new` and returns
    /// `Ok(())`. Otherwise, returns `Err(actual)` where `actual` is the
    /// current value.
    ///
    /// # Parameters
    ///
    /// * `current` - The expected current value.
    /// * `new` - The new value to set if current matches.
    ///
    /// # Memory Ordering
    ///
    /// - **Success**: The acquire read side synchronizes only if it reads from
    ///   a release operation or its release sequence; the successful write side
    ///   publishes prior writes.
    /// - **Failure**: Uses `Acquire` ordering for the value actually observed.
    ///   It synchronizes only if that value came from a release operation or
    ///   its release sequence.
    ///
    /// This pattern is essential for implementing lock-free algorithms where
    /// you need to retry based on the observed value.
    ///
    /// # Returns
    ///
    /// `Ok(())` when the value was replaced.
    ///
    /// # Errors
    ///
    /// Returns `Err(actual)` with the observed value when the comparison
    /// fails. In that case, `new` is not stored.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use qubit_atomic::Atomic;
    ///
    /// let flag = Atomic::<bool>::new(false);
    /// assert!(flag.compare_set(false, true).is_ok());
    /// assert_eq!(flag.load(), true);
    ///
    /// // Fails because current value is true, not false
    /// assert!(flag.compare_set(false, false).is_err());
    /// ```
    #[inline]
    pub fn compare_set(&self, current: bool, new: bool) -> Result<(), bool> {
        self.inner
            .compare_exchange(current, new, Ordering::AcqRel, Ordering::Acquire)
            .map(|_| ())
    }

    /// Weak version of compare-and-set.
    ///
    /// May spuriously fail even when the comparison succeeds. Should be used
    /// in a loop.
    ///
    /// Uses `AcqRel` ordering on success and `Acquire` ordering on failure.
    ///
    /// # Parameters
    ///
    /// * `current` - The expected current value.
    /// * `new` - The new value to set if current matches.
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
    ///
    /// # Examples
    ///
    /// ```rust
    /// use qubit_atomic::Atomic;
    ///
    /// let flag = Atomic::<bool>::new(false);
    /// let mut current = flag.load();
    /// loop {
    ///     match flag.compare_set_weak(current, true) {
    ///         Ok(_) => break,
    ///         Err(actual) => current = actual,
    ///     }
    /// }
    /// assert_eq!(flag.load(), true);
    /// ```
    #[inline]
    pub fn compare_set_weak(&self, current: bool, new: bool) -> Result<(), bool> {
        self.inner
            .compare_exchange_weak(current, new, Ordering::AcqRel, Ordering::Acquire)
            .map(|_| ())
    }

    /// Compares and exchanges the value atomically, returning the previous
    /// value.
    ///
    /// If the current value equals `current`, sets it to `new` and returns
    /// the old value. Otherwise, returns the actual current value.
    ///
    /// Uses `AcqRel` ordering on success and `Acquire` ordering on failure.
    ///
    /// # Parameters
    ///
    /// * `current` - The expected current value.
    /// * `new` - The new value to set if current matches.
    ///
    /// # Returns
    ///
    /// The value observed before the operation completed. If the returned
    /// value equals `current`, the exchange succeeded; otherwise it is the
    /// actual value that prevented the exchange.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use qubit_atomic::Atomic;
    ///
    /// let flag = Atomic::<bool>::new(false);
    /// let prev = flag.compare_and_exchange(false, true);
    /// assert_eq!(prev, false);
    /// assert_eq!(flag.load(), true);
    /// ```
    #[must_use]
    #[inline]
    pub fn compare_and_exchange(&self, current: bool, new: bool) -> bool {
        match self
            .inner
            .compare_exchange(current, new, Ordering::AcqRel, Ordering::Acquire)
        {
            Ok(prev) => prev,
            Err(actual) => actual,
        }
    }

    /// Weak version of compare-and-exchange.
    ///
    /// May spuriously fail even when the comparison succeeds. Should be used
    /// in a loop.
    ///
    /// Uses `AcqRel` ordering on success and `Acquire` ordering on failure.
    ///
    /// # Parameters
    ///
    /// * `current` - The expected current value.
    /// * `new` - The new value to set if current matches.
    ///
    /// # Returns
    ///
    /// `Ok(previous)` when the value was replaced, or `Err(actual)` when the
    /// comparison failed, including possible spurious failure.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use qubit_atomic::Atomic;
    ///
    /// let flag = Atomic::<bool>::new(false);
    /// let mut current = flag.load();
    /// loop {
    ///     match flag.compare_and_exchange_weak(current, true) {
    ///         Ok(previous) => {
    ///             assert_eq!(previous, current);
    ///             break;
    ///         }
    ///         Err(actual) => current = actual,
    ///     }
    /// }
    /// assert_eq!(flag.load(), true);
    /// ```
    #[inline]
    pub fn compare_and_exchange_weak(&self, current: bool, new: bool) -> Result<bool, bool> {
        self.inner
            .compare_exchange_weak(current, new, Ordering::AcqRel, Ordering::Acquire)
    }

    /// Atomically sets the value to `true`, returning the old value.
    ///
    /// # Memory Ordering
    ///
    /// Uses `AcqRel` ordering (via `swap`). This ensures full
    /// synchronization with other threads for this read-modify-write
    /// operation.
    ///
    /// # Returns
    ///
    /// The old value before setting to `true`.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use qubit_atomic::Atomic;
    ///
    /// let flag = Atomic::<bool>::new(false);
    /// let old = flag.fetch_set();
    /// assert_eq!(old, false);
    /// assert_eq!(flag.load(), true);
    /// ```
    #[must_use]
    #[inline]
    pub fn fetch_set(&self) -> bool {
        self.swap(true)
    }

    /// Atomically sets the value to `false`, returning the old value.
    ///
    /// # Memory Ordering
    ///
    /// Uses `AcqRel` ordering (via `swap`). This ensures full
    /// synchronization with other threads for this read-modify-write
    /// operation.
    ///
    /// # Returns
    ///
    /// The old value before setting to `false`.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use qubit_atomic::Atomic;
    ///
    /// let flag = Atomic::<bool>::new(true);
    /// let old = flag.fetch_clear();
    /// assert_eq!(old, true);
    /// assert_eq!(flag.load(), false);
    /// ```
    #[must_use]
    #[inline]
    pub fn fetch_clear(&self) -> bool {
        self.swap(false)
    }

    /// Atomically negates the value, returning the old value.
    ///
    /// # Memory Ordering
    ///
    /// Uses `AcqRel` ordering. The acquire read side synchronizes only when it
    /// reads from a release operation or its release sequence; the successful
    /// write side publishes prior writes.
    ///
    /// # Returns
    ///
    /// The old value before negation.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use qubit_atomic::Atomic;
    ///
    /// let flag = Atomic::<bool>::new(false);
    /// assert_eq!(flag.fetch_not(), false);
    /// assert_eq!(flag.load(), true);
    /// assert_eq!(flag.fetch_not(), true);
    /// assert_eq!(flag.load(), false);
    /// ```
    #[must_use]
    #[inline]
    pub fn fetch_not(&self) -> bool {
        self.inner.fetch_xor(true, Ordering::AcqRel)
    }

    /// Atomically performs logical AND, returning the old value.
    ///
    /// # Parameters
    ///
    /// * `value` - The value to AND with.
    ///
    /// # Memory Ordering
    ///
    /// Uses `AcqRel` ordering. The acquire read side synchronizes only when it
    /// reads from a release operation or its release sequence; the successful
    /// write side publishes prior writes. This operation depends on the current
    /// value.
    ///
    /// # Returns
    ///
    /// The old value before the operation.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use qubit_atomic::Atomic;
    ///
    /// let flag = Atomic::<bool>::new(true);
    /// assert_eq!(flag.fetch_and(false), true);
    /// assert_eq!(flag.load(), false);
    /// ```
    #[must_use]
    #[inline]
    pub fn fetch_and(&self, value: bool) -> bool {
        self.inner.fetch_and(value, Ordering::AcqRel)
    }

    /// Atomically performs logical OR, returning the old value.
    ///
    /// # Parameters
    ///
    /// * `value` - The value to OR with.
    ///
    /// # Memory Ordering
    ///
    /// Uses `AcqRel` ordering. The acquire read side synchronizes only when it
    /// reads from a release operation or its release sequence; the successful
    /// write side publishes prior writes. This operation depends on the current
    /// value.
    ///
    /// # Returns
    ///
    /// The old value before the operation.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use qubit_atomic::Atomic;
    ///
    /// let flag = Atomic::<bool>::new(false);
    /// assert_eq!(flag.fetch_or(true), false);
    /// assert_eq!(flag.load(), true);
    /// ```
    #[must_use]
    #[inline]
    pub fn fetch_or(&self, value: bool) -> bool {
        self.inner.fetch_or(value, Ordering::AcqRel)
    }

    /// Atomically performs logical XOR, returning the old value.
    ///
    /// # Parameters
    ///
    /// * `value` - The value to XOR with.
    ///
    /// # Memory Ordering
    ///
    /// Uses `AcqRel` ordering. The acquire read side synchronizes only when it
    /// reads from a release operation or its release sequence; the successful
    /// write side publishes prior writes. This operation depends on the current
    /// value.
    ///
    /// # Returns
    ///
    /// The old value before the operation.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use qubit_atomic::Atomic;
    ///
    /// let flag = Atomic::<bool>::new(false);
    /// assert_eq!(flag.fetch_xor(true), false);
    /// assert_eq!(flag.load(), true);
    /// ```
    #[must_use]
    #[inline]
    pub fn fetch_xor(&self, value: bool) -> bool {
        self.inner.fetch_xor(value, Ordering::AcqRel)
    }

    /// Conditionally sets the value if it is currently `false`.
    ///
    /// Uses `AcqRel` ordering on success and `Acquire` ordering on failure.
    ///
    /// # Parameters
    ///
    /// * `new` - The new value to set if current is `false`.
    ///
    /// # Returns
    ///
    /// `Ok(())` if the value was `false` and has been set to `new`.
    ///
    /// # Errors
    ///
    /// Returns `Err(true)` if the value was already `true`. In that case,
    /// `new` is not stored.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use qubit_atomic::Atomic;
    ///
    /// let flag = Atomic::<bool>::new(false);
    /// assert!(flag.set_if_false(true).is_ok());
    /// assert_eq!(flag.load(), true);
    ///
    /// // Second attempt fails
    /// assert!(flag.set_if_false(true).is_err());
    /// ```
    #[inline]
    pub fn set_if_false(&self, new: bool) -> Result<(), bool> {
        self.compare_set(false, new)
    }

    /// Conditionally sets the value if it is currently `true`.
    ///
    /// Uses `AcqRel` ordering on success and `Acquire` ordering on failure.
    ///
    /// # Parameters
    ///
    /// * `new` - The new value to set if current is `true`.
    ///
    /// # Returns
    ///
    /// `Ok(())` if the value was `true` and has been set to `new`.
    ///
    /// # Errors
    ///
    /// Returns `Err(false)` if the value was already `false`. In that case,
    /// `new` is not stored.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use qubit_atomic::Atomic;
    ///
    /// let flag = Atomic::<bool>::new(true);
    /// assert!(flag.set_if_true(false).is_ok());
    /// assert_eq!(flag.load(), false);
    ///
    /// // Second attempt fails
    /// assert!(flag.set_if_true(false).is_err());
    /// ```
    #[inline]
    pub fn set_if_true(&self, new: bool) -> Result<(), bool> {
        self.compare_set(true, new)
    }

    /// Updates the value using a function, returning the old value.
    ///
    /// Internally uses a CAS loop until the update succeeds.
    ///
    /// # Type Parameters
    ///
    /// * `F` - An update closure that may be called multiple times during CAS
    ///   retries under contention.
    ///
    /// # Parameters
    ///
    /// * `f` - A function that takes the current value and returns the new
    ///   value.
    ///
    /// # Returns
    ///
    /// The old value before the update.
    ///
    /// The closure may be called more than once when concurrent updates cause
    /// CAS retries.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use qubit_atomic::Atomic;
    ///
    /// let flag = Atomic::<bool>::new(false);
    /// assert_eq!(flag.fetch_update(|current| !current), false);
    /// assert_eq!(flag.load(), true);
    /// ```
    #[must_use]
    pub fn fetch_update<F>(&self, mut f: F) -> bool
    where
        F: FnMut(bool) -> bool,
    {
        let mut current = self.load();
        loop {
            let new = f(current);
            match self.compare_set_weak(current, new) {
                Ok(_) => return current,
                Err(actual) => current = actual,
            }
        }
    }

    /// Updates the value using a function, returning the new value.
    ///
    /// Internally uses a CAS loop until the update succeeds.
    ///
    /// # Type Parameters
    ///
    /// * `F` - An update closure that may be called multiple times during CAS
    ///   retries under contention.
    ///
    /// # Parameters
    ///
    /// * `f` - A function that takes the current value and returns the new
    ///   value.
    ///
    /// # Returns
    ///
    /// The value committed by the successful update.
    ///
    /// The closure may be called more than once when concurrent updates cause
    /// CAS retries.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use qubit_atomic::Atomic;
    ///
    /// let flag = Atomic::<bool>::new(false);
    /// assert_eq!(flag.update_and_get(|current| !current), true);
    /// assert_eq!(flag.load(), true);
    /// ```
    #[must_use]
    pub fn update_and_get<F>(&self, mut f: F) -> bool
    where
        F: FnMut(bool) -> bool,
    {
        let mut current = self.load();
        loop {
            let new = f(current);
            match self.compare_set_weak(current, new) {
                Ok(_) => return new,
                Err(actual) => current = actual,
            }
        }
    }

    /// Conditionally updates the value using a function.
    ///
    /// Internally uses a CAS loop until the update succeeds or the closure
    /// rejects the current value by returning `None`.
    ///
    /// # Type Parameters
    ///
    /// * `F` - A conditional update closure that may be called multiple times
    ///   during CAS retries under contention.
    ///
    /// # Parameters
    ///
    /// * `f` - A function that takes the current value and returns the new
    ///   value, or `None` to leave the value unchanged.
    ///
    /// # Returns
    ///
    /// `Some(old_value)` when the update succeeds, or `None` when `f` rejects
    /// the observed current value.
    ///
    /// The closure may be called more than once when concurrent updates cause
    /// CAS retries.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use qubit_atomic::Atomic;
    ///
    /// let flag = Atomic::<bool>::new(false);
    /// assert_eq!(flag.try_fetch_update(|current| (!current).then_some(true)), Ok(false));
    /// assert_eq!(flag.load(), true);
    /// assert_eq!(flag.try_fetch_update(|current| (!current).then_some(true)), Err(true));
    /// assert_eq!(flag.load(), true);
    /// ```
    #[must_use]
    pub fn try_update<F>(&self, mut f: F) -> Option<bool>
    where
        F: FnMut(bool) -> Option<bool>,
    {
        let mut current = self.load();
        loop {
            let new = f(current)?;
            match self.compare_set_weak(current, new) {
                Ok(_) => return Some(current),
                Err(actual) => current = actual,
            }
        }
    }

    /// Conditionally updates the value using a function, returning the new
    /// value.
    ///
    /// Internally uses a CAS loop until the update succeeds or the closure
    /// rejects the current value by returning `None`.
    ///
    /// # Type Parameters
    ///
    /// * `F` - A conditional update closure that may be called multiple times
    ///   during CAS retries under contention.
    ///
    /// # Parameters
    ///
    /// * `f` - A function that takes the current value and returns the new
    ///   value, or `None` to leave the value unchanged.
    ///
    /// # Returns
    ///
    /// `Some(new_value)` when the update succeeds, or `None` when `f` rejects
    /// the observed current value.
    ///
    /// The closure may be called more than once when concurrent updates cause
    /// CAS retries.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use qubit_atomic::Atomic;
    ///
    /// let flag = Atomic::<bool>::new(false);
    /// assert_eq!(
    ///     flag.try_update_and_get(|current| (!current).then_some(true)),
    ///     Ok(true),
    /// );
    /// assert_eq!(flag.load(), true);
    /// assert_eq!(
    ///     flag.try_update_and_get(|current| (!current).then_some(true)),
    ///     Err(true),
    /// );
    /// assert_eq!(flag.load(), true);
    /// ```
    #[must_use]
    pub fn try_update_and_get<F>(&self, mut f: F) -> Option<bool>
    where
        F: FnMut(bool) -> Option<bool>,
    {
        let mut current = self.load();
        loop {
            let new = f(current)?;
            match self.compare_set_weak(current, new) {
                Ok(_) => return Some(new),
                Err(actual) => current = actual,
            }
        }
    }

    /// Gets a reference to the underlying standard library atomic type.
    ///
    /// This allows direct access to the standard library's atomic operations
    /// for advanced use cases that require fine-grained control over memory
    /// ordering.
    ///
    /// # Memory Ordering
    ///
    /// When using the returned reference, you have full control over memory
    /// ordering. Choose the appropriate ordering based on your specific
    /// synchronization requirements.
    ///
    /// # Returns
    ///
    /// A reference to the underlying `std::sync::atomic::AtomicBool`.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use qubit_atomic::Atomic;
    /// use std::sync::atomic::Ordering;
    ///
    /// let flag = Atomic::<bool>::new(false);
    /// flag.as_std_atomic().store(true, Ordering::Relaxed);
    /// assert_eq!(flag.as_std_atomic().load(Ordering::Relaxed), true);
    /// ```
    #[must_use]
    #[inline]
    pub fn inner(&self) -> &StdAtomicBool {
        &self.inner
    }
}

impl AtomicOps for AtomicBoolBackend {
    /// The boolean value stored by this atomic wrapper.
    type Value = bool;

    /// Loads the boolean using `ordering`.
    ///
    /// # Parameters
    ///
    /// * `ordering` - The memory ordering applied to this backend operation.
    ///
    /// # Returns
    ///
    /// The loaded boolean value.
    #[inline]
    fn load_with_ordering(&self, ordering: Ordering) -> bool {
        self.inner.load(ordering)
    }

    /// Stores `value` using `ordering`.
    ///
    /// # Parameters
    ///
    /// * `value` - The value to publish into the atomic.
    /// * `ordering` - The memory ordering applied to this backend operation.
    #[inline]
    fn store_with_ordering(&self, value: bool, ordering: Ordering) {
        self.inner.store(value, ordering);
    }

    /// Replaces the boolean using `ordering` and returns its previous value.
    ///
    /// # Parameters
    ///
    /// * `value` - The candidate value supplied to the atomic operation.
    /// * `ordering` - The memory ordering applied to this backend operation.
    ///
    /// # Returns
    ///
    /// The boolean value replaced by the swap.
    #[inline]
    fn swap_with_ordering(&self, value: bool, ordering: Ordering) -> bool {
        self.inner.swap(value, ordering)
    }

    /// Compares the current value and conditionally installs `new`.
    ///
    /// # Parameters
    ///
    /// * `current` - The expected current value compared with the stored value.
    /// * `new` - The candidate value to publish when the expected value
    ///   matches.
    /// * `success` - The memory ordering used when compare-exchange commits the
    ///   candidate.
    /// * `failure` - The valid load ordering used when compare-exchange
    ///   observes a different value.
    ///
    /// # Returns
    ///
    /// The previous value on success, or the observed value on failure.
    #[inline]
    fn compare_exchange_with_ordering(
        &self,
        current: bool,
        new: bool,
        success: Ordering,
        failure: Ordering,
    ) -> Result<bool, bool> {
        self.inner.compare_exchange(current, new, success, failure)
    }

    /// Performs a weak compare-exchange with explicit success and failure
    /// orderings. The exchange installs `new` when the observed value equals
    /// `current`; it may also fail spuriously. `failure` must be a valid load
    /// ordering no stronger than `success`.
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
    #[inline]
    fn compare_exchange_weak_with_ordering(
        &self,
        current: bool,
        new: bool,
        success: Ordering,
        failure: Ordering,
    ) -> Result<bool, bool> {
        self.inner.compare_exchange_weak(current, new, success, failure)
    }

    /// Runs a conditional update using explicit success and failure orderings.
    /// The closure receives the observed value; returning `Some(candidate)`
    /// attempts to install it, while `None` rejects the update. A failed weak
    /// compare-exchange retries with the newly observed value. `failure` must
    /// be a valid load ordering no stronger than `success`.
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
    #[inline]
    fn try_update_with_ordering<F>(&self, success: Ordering, failure: Ordering, f: F) -> Result<bool, bool>
    where
        F: FnMut(bool) -> Option<bool>,
    {
        self.inner.try_update(success, failure, f)
    }

    /// Loads the current boolean using this wrapper's acquire ordering.
    ///
    /// # Returns
    ///
    /// The value observed by the load.
    #[inline]
    fn load(&self) -> bool {
        self.load()
    }

    /// Stores a boolean using this wrapper's release ordering.
    ///
    /// # Parameters
    ///
    /// * `value` - The value to publish into the atomic.
    #[inline]
    fn store(&self, value: bool) {
        self.store(value);
    }

    /// Replaces the value atomically and returns the previous value.
    ///
    /// # Parameters
    ///
    /// * `value` - The candidate value to install atomically.
    ///
    /// # Returns
    ///
    /// The value observed before the replacement.
    #[inline]
    fn swap(&self, value: bool) -> bool {
        self.swap(value)
    }

    /// Replaces the value only when it equals `current`, reporting failure
    /// with the observed value.
    ///
    /// # Parameters
    ///
    /// * `current` - The expected current value compared with the stored value.
    /// * `new` - The candidate value to publish when the expected value
    ///   matches.
    ///
    /// # Returns
    ///
    /// `Ok(())` when the replacement succeeds.
    ///
    /// # Errors
    ///
    /// Returns the observed value if it differs from `current`.
    #[inline]
    fn compare_set(&self, current: bool, new: bool) -> Result<(), bool> {
        self.compare_set(current, new)
    }

    /// Performs a weak conditional replacement, which may fail spuriously.
    ///
    /// # Parameters
    ///
    /// * `current` - The expected current value compared with the stored value.
    /// * `new` - The candidate value to publish when the expected value
    ///   matches.
    ///
    /// # Returns
    ///
    /// `Ok(())` when the replacement succeeds.
    ///
    /// # Errors
    ///
    /// Returns the observed value when the comparison fails, including a
    /// possible spurious failure.
    #[inline]
    fn compare_set_weak(&self, current: bool, new: bool) -> Result<(), bool> {
        self.compare_set_weak(current, new)
    }

    /// Replaces the value conditionally and returns the value observed by
    /// the operation.
    ///
    /// # Parameters
    ///
    /// * `current` - The expected current value compared with the stored value.
    /// * `new` - The candidate value to publish when the expected value
    ///   matches.
    ///
    /// # Returns
    ///
    /// The value observed before the operation completed.
    #[inline]
    fn compare_exchange(&self, current: bool, new: bool) -> bool {
        self.compare_and_exchange(current, new)
    }

    /// Performs a weak conditional exchange, which may fail spuriously.
    ///
    /// # Parameters
    ///
    /// * `current` - The expected current value compared with the stored value.
    /// * `new` - The candidate value to publish when the expected value
    ///   matches.
    ///
    /// # Returns
    ///
    /// `Ok(previous)` when the replacement succeeds, or `Err(actual)` when
    /// the comparison fails, including a possible spurious failure.
    #[inline]
    fn compare_exchange_weak(&self, current: bool, new: bool) -> Result<bool, bool> {
        self.compare_and_exchange_weak(current, new)
    }

    /// Applies an update closure and returns the value that was replaced.
    /// The closure may run multiple times if concurrent updates cause retries.
    ///
    /// # Type Parameters
    ///
    /// * `F` - The update closure type.
    ///
    /// # Parameters
    ///
    /// * `f` - The callback applied to each observed value; contention may
    ///   invoke it again after a failed compare-exchange.
    ///
    /// # Returns
    ///
    /// The value replaced by the successful update.
    #[inline]
    fn fetch_update<F>(&self, f: F) -> bool
    where
        F: FnMut(bool) -> bool,
    {
        self.fetch_update(f)
    }

    /// Applies an update closure and returns the value committed by the
    /// operation. The closure may run multiple times if concurrent updates
    /// cause retries.
    ///
    /// # Type Parameters
    ///
    /// * `F` - The update closure type.
    ///
    /// # Parameters
    ///
    /// * `f` - The callback applied to each observed value; contention may
    ///   invoke it again after a failed compare-exchange.
    ///
    /// # Returns
    ///
    /// The value committed by the successful update.
    #[inline]
    fn update_and_get<F>(&self, f: F) -> bool
    where
        F: FnMut(bool) -> bool,
    {
        self.update_and_get(f)
    }

    /// Applies an update only when the closure accepts the observed value.
    /// The closure may run multiple times if concurrent updates cause retries.
    ///
    /// # Type Parameters
    ///
    /// * `F` - The conditional update closure type.
    ///
    /// # Parameters
    ///
    /// * `f` - The retryable callback; Some(candidate) attempts a commit and
    ///   None rejects the observed value.
    ///
    /// # Returns
    ///
    /// `Some(old_value)` when an update succeeds, or `None` when rejected.
    #[inline]
    fn try_update<F>(&self, f: F) -> Option<bool>
    where
        F: FnMut(bool) -> Option<bool>,
    {
        self.try_update(f)
    }

    /// Conditionally updates the value and returns the committed value when
    /// successful. The closure may run multiple times if concurrent updates
    /// cause retries.
    ///
    /// # Type Parameters
    ///
    /// * `F` - The conditional update closure type.
    ///
    /// # Parameters
    ///
    /// * `f` - The retryable callback; Some(candidate) attempts a commit and
    ///   None rejects the observed value.
    ///
    /// # Returns
    ///
    /// `Some(new_value)` when an update succeeds, or `None` when rejected.
    #[inline]
    fn try_update_and_get<F>(&self, f: F) -> Option<bool>
    where
        F: FnMut(bool) -> Option<bool>,
    {
        self.try_update_and_get(f)
    }
}

/// Alias for [`crate::Atomic<bool>`].
pub type AtomicBool = crate::Atomic<bool>;

#[cfg(test)]
mod tests {
    use super::AtomicBoolBackend;
    use crate::atomic::atomic_ops::AtomicOps;

    #[test]
    fn test_atomic_ops_adapter_returns_observed_values_and_respects_rejection() {
        let atomic = AtomicBoolBackend::new(false);

        assert_eq!(
            <AtomicBoolBackend as AtomicOps>::compare_set(&atomic, true, true),
            Err(false)
        );
        assert!(!<AtomicBoolBackend as AtomicOps>::load(&atomic));
        assert_eq!(
            <AtomicBoolBackend as AtomicOps>::compare_set(&atomic, false, true),
            Ok(())
        );
        assert!(<AtomicBoolBackend as AtomicOps>::fetch_update(&atomic, |value| !value));
        assert!(!<AtomicBoolBackend as AtomicOps>::load(&atomic));

        assert_eq!(<AtomicBoolBackend as AtomicOps>::try_update(&atomic, |_| None), None);
        assert!(!<AtomicBoolBackend as AtomicOps>::load(&atomic));
        assert_eq!(
            <AtomicBoolBackend as AtomicOps>::try_update_and_get(&atomic, |_| Some(true)),
            Some(true)
        );
        assert!(!<AtomicBoolBackend as AtomicOps>::update_and_get(&atomic, |value| {
            !value
        }));
        assert!(!<AtomicBoolBackend as AtomicOps>::load(&atomic));
    }

    #[test]
    fn test_boolean_backend_setters_and_conditional_updates_preserve_contracts() {
        let atomic = AtomicBoolBackend::new(false);
        assert!(!atomic.fetch_set());
        assert!(atomic.load());
        assert!(atomic.fetch_clear());
        assert!(!atomic.load());
        assert!(!atomic.fetch_not());
        assert!(atomic.load());

        assert_eq!(atomic.set_if_true(false), Ok(()));
        assert!(!atomic.load());
        assert_eq!(atomic.set_if_true(true), Err(false));
        assert!(!atomic.load());
        assert_eq!(atomic.set_if_false(true), Ok(()));
        assert!(atomic.load());
        assert_eq!(atomic.set_if_false(false), Err(true));
        assert!(atomic.load());

        assert_eq!(atomic.try_update(|value| Some(!value)), Some(true));
        assert!(!atomic.load());
        assert_eq!(atomic.try_update(|_| None), None);
        assert!(!atomic.load());
        assert_eq!(atomic.try_update_and_get(|value| Some(!value)), Some(true));
        assert!(atomic.load());
        assert_eq!(atomic.try_update_and_get(|_| None), None);
        assert!(atomic.load());
    }
}
