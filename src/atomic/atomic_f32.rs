// =============================================================================
//    Copyright (c) 2025 - 2026 Haixing Hu.
//
//    SPDX-License-Identifier: Apache-2.0
//
//    Licensed under the Apache License, Version 2.0.
// =============================================================================

//! # Atomic 32-bit Floating Point
//!
//! Provides an easy-to-use atomic 32-bit floating point type with sensible
//! default memory orderings. Implemented using bit conversion with AtomicU32.

use std::sync::atomic::AtomicU32;
use std::sync::atomic::Ordering;

use crate::atomic::atomic_number_ops::AtomicNumberOps;
use crate::atomic::atomic_ops::AtomicOps;

/// Atomic 32-bit floating point number.
///
/// Provides easy-to-use atomic operations with automatic memory ordering
/// selection. Implemented using `AtomicU32` with bit conversion.
///
/// # Memory Ordering Strategy
///
/// Loads and stores use `Acquire` and `Release`, respectively. Swaps and CAS
/// use `AcqRel` on success and `Acquire` on failure. Their acquire read sides
/// synchronize only when they observe a corresponding release store or release
/// sequence; only successful RMWs have a release write side. Failed Acquire CAS
/// operations relate only to the value they actually observe. CAS-based
/// floating-point arithmetic and updates use the same success/failure pair.
/// Integer counter add/sub/inc/dec operations instead default to `Relaxed`.
///
/// - **Read operations** (`load`): Use `Acquire` ordering. This synchronizes
///   with a `Release` store or its release sequence only when the load observes
///   that store or sequence.
///
/// - **Write operations** (`store`): Use `Release` ordering to publish prior
///   writes to an acquire operation only when it observes this store or its
///   release sequence.
///
/// - **Read-Modify-Write operations** use `AcqRel` on success and `Acquire` on
///   failure. The acquire read side synchronizes only when it observes a
///   release operation or its release sequence; only a successful write side
///   publishes prior writes. A failed Acquire CAS relates only to its observed
///   value.
/// - **CAS-based arithmetic** uses `AcqRel` on successful updates and `Acquire`
///   on failed attempts, with the same conditional synchronization.
///
/// # Implementation Details
///
/// Since hardware doesn't provide native atomic floating-point operations,
/// this type is implemented using `AtomicU32` with `f32::to_bits()` and
/// `f32::from_bits()` conversions. This preserves bit patterns exactly,
/// including special values like NaN and infinity.
///
/// # Features
///
/// - Automatic memory ordering selection
/// - Arithmetic operations via CAS loops
/// - Inline API over raw-bit atomic storage and CAS loops
/// - Access to underlying type via `inner()` for advanced use cases
///
/// # Limitations
///
/// - Arithmetic operations use CAS loops (slower than integer operations)
/// - CAS comparisons use exact IEEE-754 bit patterns, so different NaN payloads
///   and `0.0`/`-0.0` are treated as different values
/// - No max/min operations (complex floating point semantics)
///
/// # Examples
///
/// ```rust
/// use qubit_atomic::atomic::primitive::AtomicF32;
/// use std::sync::Arc;
/// use std::thread;
///
/// let sum = Arc::new(AtomicF32::new(0.0));
/// let mut handles = vec![];
///
/// for _ in 0..10 {
///     let sum = sum.clone();
///     let handle = thread::spawn(move || {
///         for _ in 0..100 {
///             sum.fetch_add(0.1);
///         }
///     });
///     handles.push(handle);
/// }
///
/// for handle in handles {
///     handle.join().unwrap();
/// }
///
/// // Note: Due to floating point precision, result may not be exactly 100.0
/// let result = sum.load();
/// assert!((result - 100.0).abs() < 0.01);
/// ```
#[repr(transparent)]
pub struct AtomicF32 {
    /// Raw-bit atomic storage for the `f32` value.
    inner: AtomicU32,
}

impl AtomicF32 {
    /// Creates a new atomic floating point number.
    ///
    /// # Parameters
    ///
    /// * `value` - The initial value.
    ///
    /// # Returns
    ///
    /// An atomic `f32` initialized to `value`.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use qubit_atomic::atomic::primitive::AtomicF32;
    ///
    /// let atomic = AtomicF32::new(3.14);
    /// assert_eq!(atomic.load(), 3.14);
    /// ```
    #[must_use]
    #[inline]
    pub const fn new(value: f32) -> Self {
        Self {
            inner: AtomicU32::new(value.to_bits()),
        }
    }

    /// Gets the current value.
    ///
    /// # Memory Ordering
    ///
    /// Uses `Acquire` ordering on the underlying `AtomicU32`. It synchronizes
    /// with a release store or its release sequence only when this load
    /// observes it; writes sequenced before that release are then visible after
    /// this load.
    ///
    /// # Returns
    ///
    /// The current value.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use qubit_atomic::atomic::primitive::AtomicF32;
    ///
    /// let atomic = AtomicF32::new(3.14);
    /// assert_eq!(atomic.load(), 3.14);
    /// ```
    #[must_use]
    #[inline]
    pub fn load(&self) -> f32 {
        f32::from_bits(self.inner.load(Ordering::Acquire))
    }

    /// Sets a new value.
    ///
    /// # Memory Ordering
    ///
    /// Uses `Release` ordering to publish prior writes to an acquire operation
    /// only when it observes this store or its release sequence.
    ///
    /// # Parameters
    ///
    /// * `value` - The new value to set.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use qubit_atomic::atomic::primitive::AtomicF32;
    ///
    /// let atomic = AtomicF32::new(0.0);
    /// atomic.store(3.14);
    /// assert_eq!(atomic.load(), 3.14);
    /// ```
    #[inline]
    pub fn store(&self, value: f32) {
        self.inner.store(value.to_bits(), Ordering::Release);
    }

    /// Swaps the current value with a new value, returning the old value.
    ///
    /// # Memory Ordering
    ///
    /// Uses `AcqRel` ordering on the underlying `AtomicU32`. Its acquire read
    /// side synchronizes only when it reads from a release operation or its
    /// release sequence; its successful write side publishes prior writes.
    ///
    /// # Parameters
    ///
    /// * `value` - The new value to swap in.
    ///
    /// # Returns
    ///
    /// The old value.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use qubit_atomic::atomic::primitive::AtomicF32;
    ///
    /// let atomic = AtomicF32::new(1.0);
    /// let old = atomic.swap(2.0);
    /// assert_eq!(old, 1.0);
    /// assert_eq!(atomic.load(), 2.0);
    /// ```
    #[must_use]
    #[inline]
    pub fn swap(&self, value: f32) -> f32 {
        f32::from_bits(self.inner.swap(value.to_bits(), Ordering::AcqRel))
    }

    /// Compares and sets the value atomically.
    ///
    /// If the current value equals `current`, sets it to `new` and returns
    /// `Ok(())`. Otherwise, returns `Err(actual)` where `actual` is the
    /// current value.
    ///
    /// A strong CAS compares the exact raw bits from `to_bits()`, not
    /// `PartialEq`: positive and negative zero differ, and NaN payloads must
    /// match. Weak CAS may fail spuriously even when the bits match; determine
    /// success from its `Result`.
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
    /// Returns `Err(actual)` with the observed value when the raw-bit
    /// comparison fails. In that case, `new` is not stored.
    ///
    /// # Warning
    ///
    /// NaN values compare by raw bits. A stored NaN and `current` must have
    /// the same payload bits for the CAS to succeed.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use qubit_atomic::atomic::primitive::AtomicF32;
    ///
    /// let atomic = AtomicF32::new(1.0);
    /// assert!(atomic.compare_set(1.0, 2.0).is_ok());
    /// assert_eq!(atomic.load(), 2.0);
    /// ```
    #[inline]
    pub fn compare_set(&self, current: f32, new: f32) -> Result<(), f32> {
        self.inner
            .compare_exchange(current.to_bits(), new.to_bits(), Ordering::AcqRel, Ordering::Acquire)
            .map(|_| ())
            .map_err(f32::from_bits)
    }

    /// Weak version of compare-and-set.
    ///
    /// May spuriously fail even when the comparison succeeds. Should be used
    /// in a loop.
    ///
    /// Uses `AcqRel` ordering on success and `Acquire` ordering on failure.
    /// Comparison uses the exact raw bit pattern produced by
    /// [`f32::to_bits`].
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
    /// Returns `Err(actual)` with the observed value when the raw-bit
    /// comparison fails, including possible spurious failures. In that case,
    /// `new` is not stored.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use qubit_atomic::atomic::primitive::AtomicF32;
    ///
    /// let atomic = AtomicF32::new(1.0);
    /// let mut current = atomic.load();
    /// loop {
    ///     match atomic.compare_set_weak(current, current + 1.0) {
    ///         Ok(_) => break,
    ///         Err(actual) => current = actual,
    ///     }
    /// }
    /// assert_eq!(atomic.load(), 2.0);
    /// ```
    #[inline]
    pub fn compare_set_weak(&self, current: f32, new: f32) -> Result<(), f32> {
        self.inner
            .compare_exchange_weak(current.to_bits(), new.to_bits(), Ordering::AcqRel, Ordering::Acquire)
            .map(|_| ())
            .map_err(f32::from_bits)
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
    /// value has the same raw bits as `current`, the exchange succeeded;
    /// otherwise it is the actual value that prevented the exchange.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use qubit_atomic::atomic::primitive::AtomicF32;
    ///
    /// let atomic = AtomicF32::new(1.0);
    /// let prev = atomic.compare_and_exchange(1.0, 2.0);
    /// assert_eq!(prev, 1.0);
    /// assert_eq!(atomic.load(), 2.0);
    /// ```
    #[must_use]
    #[inline]
    pub fn compare_and_exchange(&self, current: f32, new: f32) -> f32 {
        match self
            .inner
            .compare_exchange(current.to_bits(), new.to_bits(), Ordering::AcqRel, Ordering::Acquire)
        {
            Ok(prev_bits) => f32::from_bits(prev_bits),
            Err(actual_bits) => f32::from_bits(actual_bits),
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
    /// comparison failed, including possible spurious failure. Values preserve
    /// their exact raw bit patterns.
    ///
    /// # Errors
    ///
    /// Returns `Err(actual)` when the expected raw bits do not match the
    /// current value, or when the weak exchange fails spuriously.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use qubit_atomic::atomic::primitive::AtomicF32;
    ///
    /// let atomic = AtomicF32::new(1.0);
    /// let mut current = atomic.load();
    /// loop {
    ///     match atomic.compare_and_exchange_weak(current, current + 1.0) {
    ///         Ok(_) => break,
    ///         Err(actual) => current = actual,
    ///     }
    /// }
    /// assert_eq!(atomic.load(), 2.0);
    /// ```
    #[inline]
    pub fn compare_and_exchange_weak(&self, current: f32, new: f32) -> Result<f32, f32> {
        self.inner
            .compare_exchange_weak(current.to_bits(), new.to_bits(), Ordering::AcqRel, Ordering::Acquire)
            .map(f32::from_bits)
            .map_err(f32::from_bits)
    }

    /// Atomically adds a value, returning the old value.
    ///
    /// # Memory Ordering
    ///
    /// Reuses the standard library's `AtomicU32::try_update` rather than
    /// maintaining a crate-local CAS loop, while preserving this method's
    /// infallible closure and default orderings. The standard implementation
    /// loads with `Acquire`, attempts a weak CAS with `AcqRel`/`Acquire`, and
    /// recomputes the candidate from the newly observed bits after a failed
    /// CAS. Values are converted through their exact bit representations.
    ///
    /// # Performance
    ///
    /// May be slow in high-contention scenarios due to the CAS loop.
    /// Consider using atomic integers if performance is critical.
    ///
    /// # Parameters
    ///
    /// * `delta` - The value to add.
    ///
    /// # Returns
    ///
    /// The old value before adding.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use qubit_atomic::atomic::primitive::AtomicF32;
    ///
    /// let atomic = AtomicF32::new(10.0);
    /// let old = atomic.fetch_add(5.5);
    /// assert_eq!(old, 10.0);
    /// assert_eq!(atomic.load(), 15.5);
    /// ```
    #[must_use]
    #[inline]
    pub fn fetch_add(&self, delta: f32) -> f32 {
        self.fetch_update(|current| current + delta)
    }

    /// Atomically subtracts a value, returning the old value.
    ///
    /// # Memory Ordering
    ///
    /// Reuses the standard library's `AtomicU32::try_update` rather than
    /// maintaining a crate-local CAS loop, while preserving the default
    /// `AcqRel`/`Acquire` orderings. It loads with `Acquire`, attempts a weak
    /// CAS, and recomputes the candidate from newly observed bits after a
    /// failed CAS. Values retain their exact bit representations.
    ///
    /// # Parameters
    ///
    /// * `delta` - The value to subtract.
    ///
    /// # Returns
    ///
    /// The old value before subtracting.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use qubit_atomic::atomic::primitive::AtomicF32;
    ///
    /// let atomic = AtomicF32::new(10.0);
    /// let old = atomic.fetch_sub(3.5);
    /// assert_eq!(old, 10.0);
    /// assert_eq!(atomic.load(), 6.5);
    /// ```
    #[must_use]
    #[inline]
    pub fn fetch_sub(&self, delta: f32) -> f32 {
        self.fetch_update(|current| current - delta)
    }

    /// Atomically multiplies by a factor, returning the old value.
    ///
    /// # Memory Ordering
    ///
    /// Uses `AtomicU32::try_update` with `AcqRel`/`Acquire` orderings through
    /// `fetch_update`. It loads with `Acquire`, attempts a weak CAS, and
    /// retries the closure with newly observed bits after failure.
    ///
    /// # Parameters
    ///
    /// * `factor` - The factor to multiply by.
    ///
    /// # Returns
    ///
    /// The old value before multiplying.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use qubit_atomic::atomic::primitive::AtomicF32;
    ///
    /// let atomic = AtomicF32::new(10.0);
    /// let old = atomic.fetch_mul(2.5);
    /// assert_eq!(old, 10.0);
    /// assert_eq!(atomic.load(), 25.0);
    /// ```
    #[must_use]
    #[inline]
    pub fn fetch_mul(&self, factor: f32) -> f32 {
        self.fetch_update(|current| current * factor)
    }

    /// Atomically divides by a divisor, returning the old value.
    ///
    /// # Memory Ordering
    ///
    /// Uses `AtomicU32::try_update` with `AcqRel`/`Acquire` orderings through
    /// `fetch_update`. It loads with `Acquire`, attempts a weak CAS, and
    /// retries the closure with newly observed bits after failure.
    ///
    /// # Parameters
    ///
    /// * `divisor` - The divisor to divide by.
    ///
    /// # Returns
    ///
    /// The old value before dividing.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use qubit_atomic::atomic::primitive::AtomicF32;
    ///
    /// let atomic = AtomicF32::new(10.0);
    /// let old = atomic.fetch_div(2.0);
    /// assert_eq!(old, 10.0);
    /// assert_eq!(atomic.load(), 5.0);
    /// ```
    #[must_use]
    #[inline]
    pub fn fetch_div(&self, divisor: f32) -> f32 {
        self.fetch_update(|current| current / divisor)
    }

    /// Updates the value using a function, returning the old value.
    ///
    /// # Memory Ordering
    ///
    /// Reuses the standard library's `AtomicU32::try_update` rather than
    /// maintaining a crate-local CAS loop, while preserving the default
    /// `AcqRel`/`Acquire` orderings. It loads with `Acquire`, attempts a weak
    /// CAS, and recomputes the candidate from newly observed bits after a
    /// failed CAS. Values retain their exact bit representations.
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
    /// use qubit_atomic::atomic::primitive::AtomicF32;
    ///
    /// let atomic = AtomicF32::new(10.0);
    /// let old = atomic.fetch_update(|x| x * 2.0);
    /// assert_eq!(old, 10.0);
    /// assert_eq!(atomic.load(), 20.0);
    /// ```
    #[must_use]
    pub fn fetch_update<F>(&self, mut f: F) -> f32
    where
        F: FnMut(f32) -> f32,
    {
        match self.inner.try_update(Ordering::AcqRel, Ordering::Acquire, |bits| {
            Some(f(f32::from_bits(bits)).to_bits())
        }) {
            Ok(old_bits) => f32::from_bits(old_bits),
            Err(_) => unreachable!("the update closure always accepts the value"),
        }
    }

    /// Updates the value using a function, returning the new value.
    ///
    /// Delegates to the standard library's `AtomicU32::try_update` using the
    /// same `AcqRel`/`Acquire` orderings. It retries a weak CAS with a newly
    /// computed candidate after contention and returns the candidate from the
    /// successful attempt. Values are converted through their exact bit
    /// representations.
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
    /// use qubit_atomic::atomic::primitive::AtomicF32;
    ///
    /// let atomic = AtomicF32::new(10.0);
    /// let new = atomic.update_and_get(|x| x * 2.0);
    /// assert_eq!(new, 20.0);
    /// assert_eq!(atomic.load(), 20.0);
    /// ```
    #[must_use]
    pub fn update_and_get<F>(&self, mut f: F) -> f32
    where
        F: FnMut(f32) -> f32,
    {
        let mut updated_bits = None;
        match self.inner.try_update(Ordering::AcqRel, Ordering::Acquire, |bits| {
            let next_bits = f(f32::from_bits(bits)).to_bits();
            updated_bits = Some(next_bits);
            Some(next_bits)
        }) {
            Ok(_) => match updated_bits {
                Some(bits) => f32::from_bits(bits),
                None => unreachable!("the update closure ran before the CAS"),
            },
            Err(_) => unreachable!("the update closure always accepts the value"),
        }
    }

    /// Conditionally updates the value using a function.
    ///
    /// Uses the standard library's `AtomicU32::try_update` CAS loop with
    /// `AcqRel`/`Acquire` orderings. It retries a weak CAS with the newly
    /// observed bits after contention; returning `None` rejects the update
    /// without writing. Values are converted through their exact bit
    /// representations.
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
    /// use qubit_atomic::atomic::primitive::AtomicF32;
    ///
    /// let atomic = AtomicF32::new(1.5);
    /// assert_eq!(atomic.try_update(|x| (x > 0.0).then_some(x * 2.0)), Some(1.5));
    /// assert_eq!(atomic.load(), 3.0);
    /// assert_eq!(atomic.try_update(|x| (x < 0.0).then_some(x * 2.0)), None);
    /// assert_eq!(atomic.load(), 3.0);
    /// ```
    pub fn try_update<F>(&self, mut f: F) -> Option<f32>
    where
        F: FnMut(f32) -> Option<f32>,
    {
        self.inner
            .try_update(Ordering::AcqRel, Ordering::Acquire, |bits| {
                f(f32::from_bits(bits)).map(f32::to_bits)
            })
            .ok()
            .map(f32::from_bits)
    }

    /// Conditionally updates the value using a function, returning the new
    /// value.
    ///
    /// Delegates to the standard library's `AtomicU32::try_update` CAS loop
    /// with `AcqRel`/`Acquire` orderings. It retries a weak CAS with the newly
    /// observed bits after contention and returns the candidate from the
    /// successful attempt; returning `None` rejects without writing. Values
    /// are converted through their exact bit representations.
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
    /// use qubit_atomic::atomic::primitive::AtomicF32;
    ///
    /// let atomic = AtomicF32::new(1.5);
    /// assert_eq!(
    ///     atomic.try_update_and_get(|x| (x > 0.0).then_some(x * 2.0)),
    ///     Some(3.0),
    /// );
    /// assert_eq!(atomic.load(), 3.0);
    /// assert_eq!(
    ///     atomic.try_update_and_get(|x| (x < 0.0).then_some(x * 2.0)),
    ///     None,
    /// );
    /// assert_eq!(atomic.load(), 3.0);
    /// ```
    pub fn try_update_and_get<F>(&self, mut f: F) -> Option<f32>
    where
        F: FnMut(f32) -> Option<f32>,
    {
        let mut updated_bits = None;
        match self.inner.try_update(Ordering::AcqRel, Ordering::Acquire, |bits| {
            f(f32::from_bits(bits)).map(|next| {
                let next_bits = next.to_bits();
                updated_bits = Some(next_bits);
                next_bits
            })
        }) {
            Ok(_) => updated_bits.map(f32::from_bits),
            Err(_) => None,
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
    /// ordering. Remember to use `f32::to_bits()` and `f32::from_bits()` for
    /// conversions.
    ///
    /// # Returns
    ///
    /// A reference to the underlying `std::sync::atomic::AtomicU32`.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use qubit_atomic::atomic::primitive::AtomicF32;
    /// use std::sync::atomic::Ordering;
    ///
    /// let atomic = AtomicF32::new(0.0);
    /// atomic.inner().store(3.14_f32.to_bits(), Ordering::Relaxed);
    /// let bits = atomic.inner().load(Ordering::Relaxed);
    /// assert_eq!(f32::from_bits(bits), 3.14);
    /// ```
    #[must_use]
    #[inline]
    pub fn inner(&self) -> &AtomicU32 {
        &self.inner
    }
}

impl AtomicOps for AtomicF32 {
    /// The primitive value type stored by this floating-point backend.
    type Value = f32;

    /// Forwards trait loads to the acquire-ordered inherent method.
    ///
    /// # Returns
    ///
    /// The value currently stored in the atomic.
    #[inline]
    fn load(&self) -> f32 {
        self.load()
    }

    /// Forwards trait stores to the release-ordered inherent method.
    ///
    /// # Parameters
    ///
    /// * `value` - The value to store.
    #[inline]
    fn store(&self, value: f32) {
        self.store(value);
    }

    /// Forwards trait swaps to the acquire-release inherent method.
    ///
    /// # Parameters
    ///
    /// * `value` - The value to store.
    ///
    /// # Returns
    ///
    /// The value observed before replacement.
    #[inline]
    fn swap(&self, value: f32) -> f32 {
        self.swap(value)
    }

    /// Forwards compare-and-set while preserving the backend's raw-bit
    /// comparison.
    ///
    /// # Parameters
    ///
    /// * `current` - The expected value, compared by its raw bits.
    /// * `new` - The value to store if the comparison succeeds.
    ///
    /// # Returns
    ///
    /// `Ok(())` on success, or `Err(actual)` with the observed value on
    /// failure.
    ///
    /// # Errors
    ///
    /// Returns `Err(actual)` when the raw-bit comparison fails.
    #[inline]
    fn compare_set(&self, current: f32, new: f32) -> Result<(), f32> {
        self.compare_set(current, new)
    }

    /// Forwards weak compare-and-set, including its possible spurious failure.
    ///
    /// # Parameters
    ///
    /// * `current` - The expected value, compared by its raw bits.
    /// * `new` - The value to store if the comparison succeeds.
    ///
    /// # Returns
    ///
    /// `Ok(())` on success, or `Err(actual)` with the observed value on
    /// failure.
    ///
    /// # Errors
    ///
    /// Returns `Err(actual)` when the comparison fails or the operation fails
    /// spuriously.
    #[inline]
    fn compare_set_weak(&self, current: f32, new: f32) -> Result<(), f32> {
        self.compare_set_weak(current, new)
    }

    /// Forwards compare-and-exchange with the floating-point backend semantics.
    ///
    /// # Parameters
    ///
    /// * `current` - The expected value, compared by its raw bits.
    /// * `new` - The value to store if the comparison succeeds.
    ///
    /// # Returns
    ///
    /// The value observed before the operation completed.
    #[inline]
    fn compare_exchange(&self, current: f32, new: f32) -> f32 {
        self.compare_and_exchange(current, new)
    }

    /// Forwards weak compare-and-exchange, including possible spurious failure.
    ///
    /// # Parameters
    ///
    /// * `current` - The expected value, compared by its raw bits.
    /// * `new` - The value to store if the comparison succeeds.
    ///
    /// # Returns
    ///
    /// `Ok(previous)` on success, or `Err(actual)` on failure.
    ///
    /// # Errors
    ///
    /// Returns `Err(actual)` if the comparison fails or the operation fails
    /// spuriously.
    #[inline]
    fn compare_exchange_weak(&self, current: f32, new: f32) -> Result<f32, f32> {
        self.compare_and_exchange_weak(current, new)
    }

    /// Forwards functional updates to the inherent CAS-loop implementation.
    ///
    /// # Type Parameters
    ///
    /// * `F` - The closure type used to calculate a candidate value.
    ///
    /// # Parameters
    ///
    /// * `f` - A closure that receives the current value and returns a
    ///   replacement.
    ///
    /// # Returns
    ///
    /// The value observed before the successful update.
    #[inline]
    fn fetch_update<F>(&self, f: F) -> f32
    where
        F: FnMut(f32) -> f32,
    {
        self.fetch_update(f)
    }

    /// Forwards updates that return the committed value.
    ///
    /// # Type Parameters
    ///
    /// * `F` - The closure type used to calculate a candidate value.
    ///
    /// # Parameters
    ///
    /// * `f` - A closure that receives the current value and returns a
    ///   replacement.
    ///
    /// # Returns
    ///
    /// The value committed by the successful update.
    #[inline]
    fn update_and_get<F>(&self, f: F) -> f32
    where
        F: FnMut(f32) -> f32,
    {
        self.update_and_get(f)
    }

    /// Forwards conditional updates to the inherent CAS-loop implementation.
    ///
    /// # Type Parameters
    ///
    /// * `F` - The closure type used to accept or reject a candidate value.
    ///
    /// # Parameters
    ///
    /// * `f` - A closure that returns a replacement or `None` to reject it.
    ///
    /// # Returns
    ///
    /// `Some(previous)` on success, or `None` when the closure rejects a value.
    #[inline]
    fn try_update<F>(&self, f: F) -> Option<f32>
    where
        F: FnMut(f32) -> Option<f32>,
    {
        self.try_update(f)
    }

    /// Forwards conditional updates that return the committed value.
    ///
    /// # Type Parameters
    ///
    /// * `F` - The closure type used to accept or reject a candidate value.
    ///
    /// # Parameters
    ///
    /// * `f` - A closure that returns a replacement or `None` to reject it.
    ///
    /// # Returns
    ///
    /// `Some(committed)` on success, or `None` when the closure rejects a
    /// value.
    #[inline]
    fn try_update_and_get<F>(&self, f: F) -> Option<f32>
    where
        F: FnMut(f32) -> Option<f32>,
    {
        self.try_update_and_get(f)
    }
}

impl AtomicNumberOps for AtomicF32 {
    /// Forwards addition to the inherent atomic floating-point operation.
    ///
    /// # Parameters
    ///
    /// * `delta` - The value to add.
    ///
    /// # Returns
    ///
    /// The value observed before addition.
    #[inline]
    fn fetch_add(&self, delta: f32) -> f32 {
        self.fetch_add(delta)
    }

    /// Forwards subtraction to the inherent atomic floating-point operation.
    ///
    /// # Parameters
    ///
    /// * `delta` - The value to subtract.
    ///
    /// # Returns
    ///
    /// The value observed before subtraction.
    #[inline]
    fn fetch_sub(&self, delta: f32) -> f32 {
        self.fetch_sub(delta)
    }

    /// Forwards multiplication to the inherent atomic floating-point operation.
    ///
    /// # Parameters
    ///
    /// * `factor` - The multiplier.
    ///
    /// # Returns
    ///
    /// The value observed before multiplication.
    #[inline]
    fn fetch_mul(&self, factor: f32) -> f32 {
        self.fetch_mul(factor)
    }

    /// Forwards division to the inherent atomic floating-point operation.
    ///
    /// # Parameters
    ///
    /// * `divisor` - The divisor.
    ///
    /// # Returns
    ///
    /// The value observed before division.
    #[inline]
    fn fetch_div(&self, divisor: f32) -> f32 {
        self.fetch_div(divisor)
    }
}
