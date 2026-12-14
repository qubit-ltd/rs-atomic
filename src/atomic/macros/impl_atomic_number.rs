// =============================================================================
//    Copyright (c) 2025 - 2026 Haixing Hu.
//
//    SPDX-License-Identifier: Apache-2.0
//
//    Licensed under the Apache License, Version 2.0.
// =============================================================================

//! # Atomic Integer Macro
//!
//! Provides a macro to generate atomic integer types with consistent
//! implementations.

/// Macro to generate atomic integer types.
///
/// This macro generates a complete atomic integer type with all methods,
/// trait implementations, and documentation.
///
/// # Parameters
///
/// * `$name` - The name of the atomic type (e.g., `AtomicI32`)
/// * `$inner_type` - The underlying std atomic type (e.g.,
///   `std::sync::atomic::AtomicI32`)
/// * `$value_type` - The value type (e.g., `i32`)
/// * `$doc_type` - The type description for documentation (e.g., "32-bit signed
///   integer")
macro_rules! impl_atomic_number {
    ($name:ident, $inner_type:ty, $value_type:ty, $doc_type:expr) => {
        #[doc = concat!("Atomic ", $doc_type, ".")]
        ///
        /// Provides easy-to-use atomic operations with automatic memory
        /// ordering selection. All methods are thread-safe and can be
        /// shared across threads.
        ///
        /// # Memory Ordering Strategy
        ///
        /// This type uses carefully chosen default memory orderings:
        ///
        /// - **Read operations** (`load`): Use `Acquire` ordering to ensure visibility
        ///   of writes from other threads.
        /// - **Write operations** (`store`): Use `Release` ordering to ensure writes
        ///   are visible to other threads.
        /// - **Read-Modify-Write** (`swap`, CAS): Use `AcqRel` ordering for both read
        ///   and write synchronization.
        /// - **Counter arithmetic** (`fetch_inc`, `fetch_dec`, `fetch_add`,
        ///   `fetch_sub`): Use `Relaxed` ordering for optimal performance in pure
        ///   counting scenarios where no other data needs synchronization. Use the
        ///   corresponding `_with_ordering` variants when the counter value is used as
        ///   a synchronization signal. These operations intentionally follow Rust
        ///   integer atomic wrapping semantics on overflow and underflow.
        /// - **CAS-based arithmetic and updates** (`fetch_mul`, `fetch_div`,
        ///   `fetch_update`, `update_and_get`, `try_update`, `try_update_and_get`,
        ///   `fetch_accumulate`, `accumulate_and_get`): Use `AcqRel` ordering on
        ///   successful update and `Acquire` ordering on failed CAS attempts.
        /// - **Bit operations** (`fetch_and`, `fetch_or`, etc.): Use `AcqRel` ordering
        ///   as they typically synchronize flag states.
        /// - **Max/Min operations**: Use `AcqRel` ordering as they often coordinate
        ///   with threshold-based logic.
        ///
        /// For advanced use cases requiring different memory orderings,
        /// use `inner()` to access the underlying backend atomic type.
        ///
        /// # Features
        ///
        /// - Automatic memory ordering selection
        /// - Rich set of integer operations (increment, decrement, arithmetic, etc.)
        /// - Thin `#[repr(transparent)]` wrapper with inline methods
        /// - Access to underlying type via `inner()` for advanced use cases
        ///
        /// # Examples
        ///
        /// ```rust
        /// use qubit_atomic::Atomic;
        /// use std::sync::Arc;
        /// use std::thread;
        #[doc = concat!("let counter = Arc::new(Atomic::<", stringify!($value_type), ">::new(0));")]
        /// let mut handles = vec![];
        ///
        /// for _ in 0..10 {
        ///     let counter = counter.clone();
        ///     let handle = thread::spawn(move || {
        ///         for _ in 0..10 {
        ///             counter.fetch_inc();
        ///         }
        ///     });
        ///     handles.push(handle);
        /// }
        /// for handle in handles {
        ///     handle.join().unwrap();
        /// }
        /// assert_eq!(counter.load(), 100);
        /// ```
        ///
        #[must_use = "an atomic value has no effect unless it is used"]
        #[repr(transparent)]
        pub struct $name {
            /// Backend atomic integer used to store the value.
            inner: $inner_type,
        }

        impl $name {
            /// Creates a new atomic integer.
            ///
            /// # Parameters
            ///
            /// * `value` - The candidate value supplied to the atomic operation.
            ///
            /// # Returns
            ///
            /// An atomic number initialized to `value`.
            ///
            /// # Examples
            ///
            /// ```rust
            /// use qubit_atomic::Atomic;
            ///
            #[doc = concat!("let atomic = Atomic::<", stringify!($value_type), ">::new(42);")]
            /// assert_eq!(atomic.load(), 42);
            /// ```
            #[inline]
            pub const fn new(value: $value_type) -> Self {
                Self {
                    inner: <$inner_type>::new(value),
                }
            }

            /// Loads the current value.
            ///
            /// # Memory Ordering
            ///
            /// Uses `Acquire` ordering to ensure that:
            /// - Subsequent memory operations in the current thread cannot be reordered
            ///   before this load.
            /// - If this load observes a value written by a `Release` store, writes
            ///   sequenced before that store are visible after this load.
            ///
            /// This is the standard choice for reading shared state that
            /// may have been modified by other threads.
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
            #[doc = concat!("let atomic = Atomic::<", stringify!($value_type), ">::new(42);")]
            /// assert_eq!(atomic.load(), 42);
            /// ```
            #[must_use]
            #[inline]
            pub fn load(&self) -> $value_type {
                self.inner.load(Ordering::Acquire)
            }

            /// Stores a new value.
            ///
            /// # Parameters
            ///
            /// * `value` - The new value to store.
            ///
            /// # Memory Ordering
            ///
            /// Uses `Release` ordering to ensure that:
            /// - All memory operations before this store in the current thread
            ///   happen-before the store.
            /// - When another thread performs an `Acquire` load and sees this value,
            ///   all writes before this store become visible.
            ///
            /// This is the standard choice for publishing data to other
            /// threads.
            ///
            /// # Examples
            ///
            /// ```rust
            /// use qubit_atomic::Atomic;
            ///
            #[doc = concat!("let atomic = Atomic::<", stringify!($value_type), ">::new(0);")]
            /// atomic.store(42);
            /// assert_eq!(atomic.load(), 42);
            /// ```
            #[inline]
            pub fn store(&self, value: $value_type) {
                self.inner.store(value, Ordering::Release);
            }

            /// Swaps the current value with a new value, returning the old
            /// value.
            ///
            /// # Parameters
            ///
            /// * `value` - The new value to swap in.
            ///
            /// # Memory Ordering
            ///
            /// Uses `AcqRel` ordering to ensure that:
            /// - **Acquire**: Reads the current value and establishes happens-before
            ///   with prior `Release` operations.
            /// - **Release**: Writes the new value and makes all prior writes visible
            ///   to subsequent `Acquire` operations.
            ///
            /// This is the standard choice for atomic exchange operations
            /// that both read and write.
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
            #[doc = concat!("let atomic = Atomic::<", stringify!($value_type), ">::new(10);")]
            /// let old = atomic.swap(20);
            /// assert_eq!(old, 10);
            /// assert_eq!(atomic.load(), 20);
            /// ```
            #[must_use]
            #[inline]
            pub fn swap(&self, value: $value_type) -> $value_type {
                self.inner.swap(value, Ordering::AcqRel)
            }

            /// Compares and sets the value atomically.
            ///
            /// If the current value equals `current`, sets it to `new` and
            /// returns `Ok(())`. Otherwise, returns `Err(actual)` where
            /// `actual` is the current value.
            ///
            /// # Parameters
            ///
            /// * `current` - The expected current value.
            /// * `new` - The new value to set if current matches.
            ///
            /// # Memory Ordering
            ///
            /// - **Success**: Uses `AcqRel` ordering (both Acquire and Release) to
            ///   synchronize with other threads.
            /// - **Failure**: Uses `Acquire` ordering to observe the value returned by
            ///   the failed CAS and any release it synchronizes with.
            ///
            /// This is the standard CAS pattern: on success, we need
            /// Release to publish our write; on failure, Acquire can
            /// synchronize with the release sequence supplying the observed
            /// value.
            ///
            /// # Returns
            ///
            /// `Ok(())` when the value was replaced.
            ///
            /// # Errors
            ///
            /// Returns `Err(actual)` with the observed value when the
            /// comparison fails. In that case, `new` is not stored.
            ///
            /// # Examples
            ///
            /// ```rust
            /// use qubit_atomic::Atomic;
            ///
            #[doc = concat!("let atomic = Atomic::<", stringify!($value_type), ">::new(10);")]
            /// assert!(atomic.compare_set(10, 20).is_ok());
            /// assert_eq!(atomic.load(), 20);
            /// ```
            #[inline]
            pub fn compare_set(&self, current: $value_type, new: $value_type) -> Result<(), $value_type> {
                self.inner
                    .compare_exchange(current, new, Ordering::AcqRel, Ordering::Acquire)
                    .map(|_| ())
            }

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
            /// * `current` - The expected current value.
            /// * `new` - The new value to set if current matches.
            ///
            /// # Returns
            ///
            /// `Ok(())` when the value was replaced.
            ///
            /// # Errors
            ///
            /// Returns `Err(actual)` with the observed value when the
            /// comparison fails, including possible spurious failures. In
            /// that case, `new` is not stored.
            ///
            /// # Examples
            ///
            /// ```rust
            /// use qubit_atomic::Atomic;
            ///
            #[doc = concat!("let atomic = Atomic::<", stringify!($value_type), ">::new(10);")]
            /// let mut current = atomic.load();
            /// loop {
            ///     match atomic.compare_set_weak(current, current + 1) {
            ///         Ok(_) => break,
            ///         Err(actual) => current = actual,
            ///     }
            /// }
            /// assert_eq!(atomic.load(), 11);
            /// ```
            #[inline]
            pub fn compare_set_weak(&self, current: $value_type, new: $value_type) -> Result<(), $value_type> {
                self.inner
                    .compare_exchange_weak(current, new, Ordering::AcqRel, Ordering::Acquire)
                    .map(|_| ())
            }

            /// Compares and exchanges the value atomically, returning the
            /// previous value.
            ///
            /// If the current value equals `current`, sets it to `new` and
            /// returns the old value. Otherwise, returns the actual current
            /// value.
            ///
            /// Uses `AcqRel` ordering on success and `Acquire` ordering on
            /// failure.
            ///
            /// # Parameters
            ///
            /// * `current` - The expected current value.
            /// * `new` - The new value to set if current matches.
            ///
            /// # Returns
            ///
            /// The value observed before the operation completed. If the
            /// returned value equals `current`, the exchange succeeded;
            /// otherwise it is the actual value that prevented the exchange.
            ///
            /// # Examples
            ///
            /// ```rust
            /// use qubit_atomic::Atomic;
            ///
            #[doc = concat!("let atomic = Atomic::<", stringify!($value_type), ">::new(10);")]
            /// let prev = atomic.compare_and_exchange(10, 20);
            /// assert_eq!(prev, 10);
            /// assert_eq!(atomic.load(), 20);
            /// ```
            #[must_use]
            #[inline]
            pub fn compare_and_exchange(&self, current: $value_type, new: $value_type) -> $value_type {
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
            /// May spuriously fail even when the comparison succeeds. Should
            /// be used in a loop.
            ///
            /// Uses `AcqRel` ordering on success and `Acquire` ordering on
            /// failure.
            ///
            /// # Parameters
            ///
            /// * `current` - The expected current value.
            /// * `new` - The new value to set if current matches.
            ///
            /// # Returns
            ///
            /// `Ok(previous)` when the value was replaced, or `Err(actual)`
            /// when the comparison failed, including possible spurious
            /// failure.
            ///
            /// # Examples
            ///
            /// ```rust
            /// use qubit_atomic::Atomic;
            ///
            #[doc = concat!("let atomic = Atomic::<", stringify!($value_type), ">::new(10);")]
            /// let mut current = atomic.load();
            /// loop {
            ///     match atomic.compare_and_exchange_weak(current, current + 5) {
            ///         Ok(previous) => {
            ///             assert_eq!(previous, current);
            ///             break;
            ///         }
            ///         Err(actual) => current = actual,
            ///     }
            /// }
            /// assert_eq!(atomic.load(), 15);
            /// ```
            #[inline]
            pub fn compare_and_exchange_weak(
                &self,
                current: $value_type,
                new: $value_type,
            ) -> Result<$value_type, $value_type> {
                self.inner
                    .compare_exchange_weak(current, new, Ordering::AcqRel, Ordering::Acquire)
            }

            /// Increments the value by 1, returning the old value.
            ///
            /// Arithmetic wraps on overflow, matching Rust atomic integer
            /// operations.
            ///
            /// # Memory Ordering
            ///
            /// Uses `Relaxed` ordering for optimal performance. This is
            /// appropriate for pure counters where:
            /// - Only the counter value itself needs to be atomic.
            /// - No other data needs to be synchronized.
            /// - The typical use case is statistics/counting.
            ///
            /// **Rationale**: Counters are the most common use of atomic
            /// integers. Using `Relaxed` provides maximum performance
            /// (especially on ARM) while maintaining correctness for the
            /// counter value itself. If you need to synchronize other
            /// data, use `load()`/`store()` with their stronger orderings.
            ///
            /// # Returns
            ///
            /// The old value before incrementing.
            ///
            /// # Examples
            ///
            /// ```rust
            /// use qubit_atomic::Atomic;
            ///
            #[doc = concat!("let atomic = Atomic::<", stringify!($value_type), ">::new(10);")]
            /// let old = atomic.fetch_inc();
            /// assert_eq!(old, 10);
            /// assert_eq!(atomic.load(), 11);
            /// ```
            #[must_use]
            #[inline]
            pub fn fetch_inc(&self) -> $value_type {
                self.inner.fetch_add(1, Ordering::Relaxed)
            }

            /// Increments the value by 1 with an explicit memory ordering,
            /// returning the old value.
            ///
            /// Arithmetic wraps on overflow, matching Rust atomic integer
            /// operations.
            ///
            /// # Parameters
            ///
            /// * `ordering` - The memory ordering used by the atomic read-modify-write
            ///   operation.
            ///
            /// # Returns
            ///
            /// The old value before incrementing.
            ///
            /// # Examples
            ///
            /// ```rust
            /// use qubit_atomic::Atomic;
            /// use std::sync::atomic::Ordering;
            ///
            #[doc = concat!("let atomic = Atomic::<", stringify!($value_type), ">::new(10);")]
            /// let old = atomic.rmw(qubit_atomic::RmwOrder::AcqRel).fetch_inc();
            /// assert_eq!(old, 10);
            /// assert_eq!(atomic.load(), 11);
            /// ```
            #[must_use]
            #[inline]
            pub fn fetch_inc_with_ordering(&self, ordering: Ordering) -> $value_type {
                self.inner.fetch_add(1, ordering)
            }

            /// Decrements the value by 1, returning the old value.
            ///
            /// Arithmetic wraps on underflow, matching Rust atomic integer
            /// operations.
            ///
            /// Uses `Relaxed` ordering.
            ///
            /// # Returns
            ///
            /// The old value before decrementing.
            ///
            /// # Examples
            ///
            /// ```rust
            /// use qubit_atomic::Atomic;
            ///
            #[doc = concat!("let atomic = Atomic::<", stringify!($value_type), ">::new(10);")]
            /// let old = atomic.fetch_dec();
            /// assert_eq!(old, 10);
            /// assert_eq!(atomic.load(), 9);
            /// ```
            #[must_use]
            #[inline]
            pub fn fetch_dec(&self) -> $value_type {
                self.inner.fetch_sub(1, Ordering::Relaxed)
            }

            /// Decrements the value by 1 with an explicit memory ordering,
            /// returning the old value.
            ///
            /// Arithmetic wraps on underflow, matching Rust atomic integer
            /// operations.
            ///
            /// # Parameters
            ///
            /// * `ordering` - The memory ordering used by the atomic read-modify-write
            ///   operation.
            ///
            /// # Returns
            ///
            /// The old value before decrementing.
            ///
            /// # Examples
            ///
            /// ```rust
            /// use qubit_atomic::Atomic;
            /// use std::sync::atomic::Ordering;
            ///
            #[doc = concat!("let atomic = Atomic::<", stringify!($value_type), ">::new(10);")]
            /// let old = atomic.rmw(qubit_atomic::RmwOrder::AcqRel).fetch_dec();
            /// assert_eq!(old, 10);
            /// assert_eq!(atomic.load(), 9);
            /// ```
            #[must_use]
            #[inline]
            pub fn fetch_dec_with_ordering(&self, ordering: Ordering) -> $value_type {
                self.inner.fetch_sub(1, ordering)
            }

            /// Adds a delta to the value, returning the old value.
            ///
            /// Arithmetic wraps on overflow and underflow, matching Rust
            /// atomic integer operations.
            ///
            /// # Parameters
            ///
            /// * `delta` - The value to add.
            ///
            /// # Memory Ordering
            ///
            /// Uses `Relaxed` ordering for the same reasons as
            /// `fetch_inc()`: optimal performance for pure counting
            /// scenarios. See `fetch_inc()` documentation for detailed
            /// rationale.
            ///
            /// # Returns
            ///
            /// The old value before adding.
            ///
            /// # Examples
            ///
            /// ```rust
            /// use qubit_atomic::Atomic;
            ///
            #[doc = concat!("let atomic = Atomic::<", stringify!($value_type), ">::new(10);")]
            /// let old = atomic.fetch_add(5);
            /// assert_eq!(old, 10);
            /// assert_eq!(atomic.load(), 15);
            /// ```
            #[must_use]
            #[inline]
            pub fn fetch_add(&self, delta: $value_type) -> $value_type {
                self.inner.fetch_add(delta, Ordering::Relaxed)
            }

            /// Adds a delta to the value with an explicit memory ordering,
            /// returning the old value.
            ///
            /// Arithmetic wraps on overflow and underflow, matching Rust
            /// atomic integer operations.
            ///
            /// # Parameters
            ///
            /// * `delta` - The value to add.
            /// * `ordering` - The memory ordering used by the atomic read-modify-write
            ///   operation.
            ///
            /// # Returns
            ///
            /// The old value before adding.
            ///
            /// # Examples
            ///
            /// ```rust
            /// use qubit_atomic::Atomic;
            /// use std::sync::atomic::Ordering;
            ///
            #[doc = concat!("let atomic = Atomic::<", stringify!($value_type), ">::new(10);")]
            /// let old = atomic.rmw(qubit_atomic::RmwOrder::AcqRel).fetch_add(5);
            /// assert_eq!(old, 10);
            /// assert_eq!(atomic.load(), 15);
            /// ```
            #[must_use]
            #[inline]
            pub fn fetch_add_with_ordering(&self, delta: $value_type, ordering: Ordering) -> $value_type {
                self.inner.fetch_add(delta, ordering)
            }

            /// Subtracts a delta from the value, returning the old value.
            ///
            /// Arithmetic wraps on overflow and underflow, matching Rust
            /// atomic integer operations.
            ///
            /// Uses `Relaxed` ordering.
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
            /// use qubit_atomic::Atomic;
            ///
            #[doc = concat!("let atomic = Atomic::<", stringify!($value_type), ">::new(10);")]
            /// let old = atomic.fetch_sub(3);
            /// assert_eq!(old, 10);
            /// assert_eq!(atomic.load(), 7);
            /// ```
            #[must_use]
            #[inline]
            pub fn fetch_sub(&self, delta: $value_type) -> $value_type {
                self.inner.fetch_sub(delta, Ordering::Relaxed)
            }

            /// Subtracts a delta from the value with an explicit memory
            /// ordering, returning the old value.
            ///
            /// Arithmetic wraps on overflow and underflow, matching Rust
            /// atomic integer operations.
            ///
            /// # Parameters
            ///
            /// * `delta` - The value to subtract.
            /// * `ordering` - The memory ordering used by the atomic read-modify-write
            ///   operation.
            ///
            /// # Returns
            ///
            /// The old value before subtracting.
            ///
            /// # Examples
            ///
            /// ```rust
            /// use qubit_atomic::Atomic;
            /// use std::sync::atomic::Ordering;
            ///
            #[doc = concat!("let atomic = Atomic::<", stringify!($value_type), ">::new(10);")]
            /// let old = atomic.rmw(qubit_atomic::RmwOrder::AcqRel).fetch_sub(3);
            /// assert_eq!(old, 10);
            /// assert_eq!(atomic.load(), 7);
            /// ```
            #[must_use]
            #[inline]
            pub fn fetch_sub_with_ordering(&self, delta: $value_type, ordering: Ordering) -> $value_type {
                self.inner.fetch_sub(delta, ordering)
            }

            /// Multiplies the value by a factor, returning the old value.
            ///
            /// Arithmetic wraps on overflow and underflow.
            ///
            /// # Parameters
            ///
            /// * `factor` - The factor to multiply by.
            ///
            /// # Memory Ordering
            ///
            /// Internally uses a CAS loop via `compare_set`, which uses
            /// `AcqRel` ordering on success and `Acquire` ordering on
            /// failure.
            ///
            /// # Returns
            ///
            /// The old value before multiplication.
            ///
            /// # Examples
            ///
            /// ```rust
            /// use qubit_atomic::Atomic;
            ///
            #[doc = concat!("let atomic = Atomic::<", stringify!($value_type), ">::new(10);")]
            /// let old = atomic.fetch_update(|current| current.wrapping_mul(3));
            /// assert_eq!(old, 10);
            /// assert_eq!(atomic.load(), 30);
            /// ```
            #[must_use]
            pub fn fetch_mul(&self, factor: $value_type) -> $value_type {
                self.fetch_update(|current| current.wrapping_mul(factor))
            }

            /// Divides the value by a divisor, returning the old value.
            ///
            /// Arithmetic uses wrapping division. For signed integers,
            /// `MIN / -1` wraps to `MIN`.
            ///
            /// # Parameters
            ///
            /// * `divisor` - The divisor to divide by.
            ///
            /// # Memory Ordering
            ///
            /// Internally uses a CAS loop via `compare_set`, which uses
            /// `AcqRel` ordering on success and `Acquire` ordering on
            /// failure.
            ///
            /// # Returns
            ///
            /// The old value before division.
            ///
            /// # Panics
            ///
            /// Panics if `divisor` is zero.
            ///
            /// # Examples
            ///
            /// ```rust
            /// use qubit_atomic::Atomic;
            ///
            #[doc = concat!("let atomic = Atomic::<", stringify!($value_type), ">::new(30);")]
            /// let old = atomic.fetch_update(|current| current.wrapping_div(3));
            /// assert_eq!(old, 30);
            /// assert_eq!(atomic.load(), 10);
            /// ```
            #[must_use]
            pub fn fetch_div(&self, divisor: $value_type) -> $value_type {
                assert!(divisor != 0, "division by zero");
                self.fetch_update(|current| current.wrapping_div(divisor))
            }

            /// Performs bitwise AND, returning the old value.
            ///
            /// # Parameters
            ///
            /// * `value` - The value to AND with.
            ///
            /// # Memory Ordering
            ///
            /// Uses `AcqRel` ordering because bit operations typically
            /// manipulate flag bits that coordinate access to other data.
            ///
            /// **Rationale**: Unlike pure counters, bit operations are
            /// commonly used for:
            /// - State flags (INITIALIZED, RUNNING, STOPPED, etc.)
            /// - Feature toggles
            /// - Permission masks
            ///
            /// These scenarios require synchronization with related data,
            /// so we use the stronger `AcqRel` ordering by default.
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
            #[doc = concat!("let atomic = Atomic::<", stringify!($value_type), ">::new(0b1111);")]
            /// let old = atomic.fetch_and(0b1100);
            /// assert_eq!(old, 0b1111);
            /// assert_eq!(atomic.load(), 0b1100);
            /// ```
            #[must_use]
            #[inline]
            pub fn fetch_and(&self, value: $value_type) -> $value_type {
                self.inner.fetch_and(value, Ordering::AcqRel)
            }

            /// Performs bitwise OR, returning the old value.
            ///
            /// Uses `AcqRel` ordering.
            ///
            /// # Parameters
            ///
            /// * `value` - The value to OR with.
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
            #[doc = concat!("let atomic = Atomic::<", stringify!($value_type), ">::new(0b1100);")]
            /// let old = atomic.fetch_or(0b0011);
            /// assert_eq!(old, 0b1100);
            /// assert_eq!(atomic.load(), 0b1111);
            /// ```
            #[must_use]
            #[inline]
            pub fn fetch_or(&self, value: $value_type) -> $value_type {
                self.inner.fetch_or(value, Ordering::AcqRel)
            }

            /// Performs bitwise XOR, returning the old value.
            ///
            /// Uses `AcqRel` ordering.
            ///
            /// # Parameters
            ///
            /// * `value` - The value to XOR with.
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
            #[doc = concat!("let atomic = Atomic::<", stringify!($value_type), ">::new(0b1100);")]
            /// let old = atomic.fetch_xor(0b0110);
            /// assert_eq!(old, 0b1100);
            /// assert_eq!(atomic.load(), 0b1010);
            /// ```
            #[must_use]
            #[inline]
            pub fn fetch_xor(&self, value: $value_type) -> $value_type {
                self.inner.fetch_xor(value, Ordering::AcqRel)
            }

            /// Performs bitwise NOT, returning the old value.
            ///
            /// This is a convenience method equivalent to XOR with an all-ones
            /// bit mask. Uses `AcqRel` ordering.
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
            #[doc = concat!("let value: ", stringify!($value_type), " = 42;")]
            #[doc = concat!("let atomic = Atomic::<", stringify!($value_type), ">::new(value);")]
            /// let old = atomic.fetch_not();
            /// assert_eq!(old, value);
            /// assert_eq!(atomic.load(), !value);
            /// ```
            ///
            /// # Note
            ///
            /// This method is implemented using `fetch_xor(!0)` because
            /// hardware and LLVM do not provide a native atomic NOT
            /// instruction. The compiler will optimize this into
            /// efficient machine code.
            #[must_use]
            #[inline]
            pub fn fetch_not(&self) -> $value_type {
                self.inner.fetch_xor(!0, Ordering::AcqRel)
            }

            /// Updates the value using a function, returning the old value.
            ///
            /// Reuses the backend's conditional-update operation instead of
            /// maintaining a crate-local CAS loop, while preserving this
            /// method's infallible closure and default orderings. Standard
            /// integer atomics use the standard library's `try_update`; the
            /// portable 128-bit backend uses its equivalent `fetch_update`.
            /// The algorithm loads with `Acquire`, tries
            /// `compare_exchange_weak` with `AcqRel`/`Acquire`, and recomputes
            /// the candidate after a failed CAS until it succeeds.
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
            /// The closure may be called more than once when concurrent
            /// updates cause CAS retries.
            ///
            /// # Examples
            ///
            /// ```rust
            /// use qubit_atomic::Atomic;
            ///
            #[doc = concat!("let atomic = Atomic::<", stringify!($value_type), ">::new(10);")]
            /// let old = atomic.fetch_update(|x| x * 2);
            /// assert_eq!(old, 10);
            /// assert_eq!(atomic.load(), 20);
            /// ```
            #[must_use]
            pub fn fetch_update<F>(&self, mut f: F) -> $value_type
            where
                F: FnMut($value_type) -> $value_type,
            {
                match $crate::atomic::atomic_ops::AtomicTryUpdate::try_update_with_ordering(
                    &self.inner,
                    Ordering::AcqRel,
                    Ordering::Acquire,
                    |current| Some(f(current)),
                ) {
                    Ok(old) => old,
                    Err(_) => unreachable!("the update closure always accepts the value"),
                }
            }

            /// Updates the value using a function, returning the new value.
            ///
            /// Delegates to the backend's conditional-update operation,
            /// retaining the candidate from the successful CAS. Standard
            /// integer atomics use the standard library's `try_update`; the
            /// portable 128-bit backend uses its equivalent `fetch_update`.
            /// It loads with `Acquire`, tries `compare_exchange_weak` with
            /// `AcqRel`/`Acquire`, and recomputes the candidate after a failed
            /// CAS until it succeeds.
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
            /// The closure may be called more than once when concurrent
            /// updates cause CAS retries.
            ///
            /// # Examples
            ///
            /// ```rust
            /// use qubit_atomic::Atomic;
            ///
            #[doc = concat!("let atomic = Atomic::<", stringify!($value_type), ">::new(10);")]
            /// let new = atomic.update_and_get(|x| x * 2);
            /// assert_eq!(new, 20);
            /// assert_eq!(atomic.load(), 20);
            /// ```
            #[must_use]
            pub fn update_and_get<F>(&self, mut f: F) -> $value_type
            where
                F: FnMut($value_type) -> $value_type,
            {
                let mut updated = None;
                match $crate::atomic::atomic_ops::AtomicTryUpdate::try_update_with_ordering(
                    &self.inner,
                    Ordering::AcqRel,
                    Ordering::Acquire,
                    |current| {
                        let next = f(current);
                        updated = Some(next);
                        Some(next)
                    },
                ) {
                    Ok(_) => match updated {
                        Some(value) => value,
                        None => unreachable!("the update closure ran before the CAS"),
                    },
                    Err(_) => unreachable!("the update closure always accepts the value"),
                }
            }

            /// Conditionally updates the value using a function.
            ///
            /// Reuses the backend's conditional-update operation rather than
            /// maintaining a separate loop. Standard integer atomics use the
            /// standard library's `try_update`; 128-bit atomics use the
            /// equivalent `portable-atomic` operation. It loads with
            /// `Acquire`, applies `f`, and attempts a weak CAS with
            /// `AcqRel`/`Acquire`; after a failed CAS it retries with the newly
            /// observed value. Returning `None` stops without modifying the
            /// atomic.
            ///
            /// # Parameters
            ///
            /// * `f` - A function that takes the current value and returns the new
            ///   value, or `None` to leave the value unchanged.
            ///
            /// # Returns
            ///
            /// `Some(old_value)` when the update succeeds, or `None` when
            /// `f` rejects the observed current value.
            ///
            /// The closure may be called more than once when concurrent
            /// updates cause CAS retries.
            ///
            /// # Examples
            ///
            /// ```rust
            /// use qubit_atomic::Atomic;
            ///
            #[doc = concat!("let atomic = Atomic::<", stringify!($value_type), ">::new(3);")]
            /// assert_eq!(atomic.try_fetch_update(|x| (x % 2 == 1).then_some(x + 1)),
            /// Ok(3)); assert_eq!(atomic.load(), 4);
            /// assert_eq!(atomic.try_fetch_update(|x| (x % 2 == 1).then_some(x + 1)),
            /// Err(4)); assert_eq!(atomic.load(), 4);
            /// ```
            #[must_use]
            pub fn try_update<F>(&self, f: F) -> Option<$value_type>
            where
                F: FnMut($value_type) -> Option<$value_type>,
            {
                $crate::atomic::atomic_ops::AtomicTryUpdate::try_update_with_ordering(
                    &self.inner,
                    Ordering::AcqRel,
                    Ordering::Acquire,
                    f,
                )
                .ok()
            }

            /// Conditionally updates the value using the backend's ordered
            /// conditional-update operation and returns the candidate from
            /// the successful attempt. Standard integer atomics use the
            /// standard library's `try_update`; 128-bit atomics use the
            /// equivalent `portable-atomic` operation. Each failed weak CAS
            /// retries the closure with the newly observed value; `None`
            /// rejects without a write.
            ///
            /// # Parameters
            ///
            /// * `f` - A function that takes the current value and returns the new
            ///   value, or `None` to leave the value unchanged.
            ///
            /// # Returns
            ///
            /// `Some(new_value)` when the update succeeds, or `None` when
            /// `f` rejects the observed current value.
            ///
            /// The closure may be called more than once when concurrent
            /// updates cause CAS retries.
            ///
            /// # Examples
            ///
            /// ```rust
            /// use qubit_atomic::Atomic;
            ///
            #[doc = concat!("let atomic = Atomic::<", stringify!($value_type), ">::new(3);")]
            /// assert_eq!(
            ///     atomic.try_update_and_get(|x| (x % 2 == 1).then_some(x + 1)),
            ///     Ok(4),
            /// );
            /// assert_eq!(atomic.load(), 4);
            /// assert_eq!(
            ///     atomic.try_update_and_get(|x| (x % 2 == 1).then_some(x + 1)),
            ///     Err(4),
            /// );
            /// assert_eq!(atomic.load(), 4);
            /// ```
            #[must_use]
            pub fn try_update_and_get<F>(&self, mut f: F) -> Option<$value_type>
            where
                F: FnMut($value_type) -> Option<$value_type>,
            {
                let mut updated = None;
                match $crate::atomic::atomic_ops::AtomicTryUpdate::try_update_with_ordering(
                    &self.inner,
                    Ordering::AcqRel,
                    Ordering::Acquire,
                    |current| {
                        f(current).map(|next| {
                            updated = Some(next);
                            next
                        })
                    },
                ) {
                    Ok(_) => updated,
                    Err(_) => None,
                }
            }

            /// Accumulates a value using a binary function, returning the
            /// old value.
            ///
            /// Delegates to the backend's conditional-update operation with a
            /// closure that always accepts the candidate. Standard integer
            /// atomics use the standard library's `try_update`; 128-bit
            /// atomics use the equivalent `portable-atomic` operation. The
            /// algorithm uses `Acquire` loads and weak CAS attempts with
            /// `AcqRel`/`Acquire` orderings, retrying the closure with the newly
            /// observed value after contention.
            ///
            /// # Parameters
            ///
            /// * `x` - The value to accumulate with.
            /// * `f` - A binary function that takes the current value and `x`,
            ///   returning the new value.
            ///
            /// # Returns
            ///
            /// The old value before the accumulation.
            ///
            /// The closure may be called more than once when concurrent
            /// updates cause CAS retries.
            ///
            /// # Examples
            ///
            /// ```rust
            /// use qubit_atomic::Atomic;
            ///
            #[doc = concat!("let atomic = Atomic::<", stringify!($value_type), ">::new(10);")]
            /// let old = atomic.fetch_update(|a| a + 5);
            /// assert_eq!(old, 10);
            /// assert_eq!(atomic.load(), 15);
            /// ```
            #[must_use]
            pub fn fetch_accumulate<F>(&self, x: $value_type, mut f: F) -> $value_type
            where
                F: FnMut($value_type, $value_type) -> $value_type,
            {
                match $crate::atomic::atomic_ops::AtomicTryUpdate::try_update_with_ordering(
                    &self.inner,
                    Ordering::AcqRel,
                    Ordering::Acquire,
                    |current| Some(f(current, x)),
                ) {
                    Ok(old) => old,
                    Err(_) => unreachable!("the update closure always accepts the value"),
                }
            }

            /// Accumulates a value using a binary function, returning the
            /// new value.
            ///
            /// Delegates to the backend's conditional-update operation with
            /// `AcqRel`/`Acquire` orderings. Standard integer atomics use the
            /// standard library's `try_update`; 128-bit atomics use the
            /// equivalent `portable-atomic` operation. It retries the closure
            /// after a failed weak CAS and returns the candidate from the
            /// successful attempt.
            ///
            /// # Parameters
            ///
            /// * `x` - The value to accumulate with.
            /// * `f` - A binary function that takes the current value and `x`,
            ///   returning the new value.
            ///
            /// # Returns
            ///
            /// The value committed by the successful accumulation.
            ///
            /// The closure may be called more than once when concurrent
            /// updates cause CAS retries.
            ///
            /// # Examples
            ///
            /// ```rust
            /// use qubit_atomic::Atomic;
            ///
            #[doc = concat!("let atomic = Atomic::<", stringify!($value_type), ">::new(10);")]
            /// let new = atomic.update_and_get(|a| a + 5);
            /// assert_eq!(new, 15);
            /// assert_eq!(atomic.load(), 15);
            /// ```
            #[must_use]
            pub fn accumulate_and_get<F>(&self, x: $value_type, mut f: F) -> $value_type
            where
                F: FnMut($value_type, $value_type) -> $value_type,
            {
                let mut updated = None;
                match $crate::atomic::atomic_ops::AtomicTryUpdate::try_update_with_ordering(
                    &self.inner,
                    Ordering::AcqRel,
                    Ordering::Acquire,
                    |current| {
                        let next = f(current, x);
                        updated = Some(next);
                        Some(next)
                    },
                ) {
                    Ok(_) => match updated {
                        Some(value) => value,
                        None => unreachable!("the update closure ran before the CAS"),
                    },
                    Err(_) => unreachable!("the update closure always accepts the value"),
                }
            }

            /// Sets the value to the maximum of the current value and the
            /// given value, returning the old value.
            ///
            /// # Parameters
            ///
            /// * `value` - The value to compare with.
            ///
            /// # Memory Ordering
            ///
            /// Uses `AcqRel` ordering because max/min operations often
            /// coordinate with threshold-based logic and related metadata.
            ///
            /// **Rationale**: Common use cases include:
            /// - Peak value tracking with timestamp recording
            /// - High-water marks that trigger alerts
            /// - Resource allocation thresholds
            ///
            /// These scenarios typically need to synchronize with other
            /// data (timestamps, alert states, etc.), so we use `AcqRel`
            /// for safety.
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
            #[doc = concat!("let atomic = Atomic::<", stringify!($value_type), ">::new(10);")]
            /// atomic.fetch_max(20);
            /// assert_eq!(atomic.load(), 20);
            ///
            /// atomic.fetch_max(15);
            /// assert_eq!(atomic.load(), 20);
            /// ```
            #[must_use]
            #[inline]
            pub fn fetch_max(&self, value: $value_type) -> $value_type {
                self.inner.fetch_max(value, Ordering::AcqRel)
            }

            /// Sets the value to the minimum of the current value and the
            /// given value, returning the old value.
            ///
            /// Uses `AcqRel` ordering.
            ///
            /// # Parameters
            ///
            /// * `value` - The value to compare with.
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
            #[doc = concat!("let atomic = Atomic::<", stringify!($value_type), ">::new(10);")]
            /// atomic.fetch_min(5);
            /// assert_eq!(atomic.load(), 5);
            ///
            /// atomic.fetch_min(8);
            /// assert_eq!(atomic.load(), 5);
            /// ```
            #[must_use]
            #[inline]
            pub fn fetch_min(&self, value: $value_type) -> $value_type {
                self.inner.fetch_min(value, Ordering::AcqRel)
            }

            /// Gets a reference to the underlying backend atomic type.
            ///
            /// This allows direct access to the backend atomic operations for
            /// advanced use cases that require fine-grained control over
            /// memory ordering.
            ///
            /// # Returns
            #[doc = concat!("A reference to the underlying backend atomic type `", stringify!($inner_type), "`.")]
            ///
            /// # Examples
            ///
            /// ```ignore
            /// use qubit_atomic::Atomic;
            /// use std::sync::atomic::Ordering;
            ///
            #[doc = concat!("let atomic = Atomic::<", stringify!($value_type), ">::new(0);")]
            /// atomic.as_std_atomic().store(42, Ordering::Relaxed);
            /// assert_eq!(atomic.as_std_atomic().load(Ordering::Relaxed), 42);
            /// ```
            #[must_use]
            #[inline]
            pub fn inner(&self) -> &$inner_type {
                &self.inner
            }
        }

        // Internal trait implementations forward to the concrete backend so
        // the public Atomic<T> wrapper can delegate without duplicating logic.

        impl crate::atomic::atomic_ops::AtomicOps for $name {
            type Value = $value_type;

            #[inline]
            fn load_with_ordering(&self, ordering: Ordering) -> $value_type {
                self.inner.load(ordering)
            }

            #[inline]
            fn store_with_ordering(&self, value: $value_type, ordering: Ordering) {
                self.inner.store(value, ordering);
            }

            #[inline]
            fn swap_with_ordering(&self, value: $value_type, ordering: Ordering) -> $value_type {
                self.inner.swap(value, ordering)
            }

            #[inline]
            fn compare_exchange_with_ordering(
                &self,
                current: $value_type,
                new: $value_type,
                success: Ordering,
                failure: Ordering,
            ) -> Result<$value_type, $value_type> {
                let result = self.inner.compare_exchange(current, new, success, failure);
                #[cfg(test)]
                $crate::atomic::atomic_try_update::record_cas_dispatch(
                    true,
                    success,
                    failure,
                    result.is_ok(),
                );
                result
            }

            #[inline]
            fn compare_exchange_weak_with_ordering(
                &self,
                current: $value_type,
                new: $value_type,
                success: Ordering,
                failure: Ordering,
            ) -> Result<$value_type, $value_type> {
                let result = self.inner.compare_exchange_weak(current, new, success, failure);
                #[cfg(test)]
                $crate::atomic::atomic_try_update::record_cas_dispatch(
                    false,
                    success,
                    failure,
                    result.is_ok(),
                );
                result
            }

            #[inline]
            fn try_update_with_ordering<F>(
                &self,
                success: Ordering,
                failure: Ordering,
                f: F,
            ) -> Result<$value_type, $value_type>
            where
                F: FnMut($value_type) -> Option<$value_type>,
            {
                $crate::atomic::atomic_try_update::AtomicTryUpdate::try_update_with_ordering(&self.inner, success, failure, f)
            }

            #[inline]
            fn load(&self) -> $value_type {
                self.load()
            }

            #[inline]
            fn store(&self, value: $value_type) {
                self.store(value);
            }

            #[inline]
            fn swap(&self, value: $value_type) -> $value_type {
                self.swap(value)
            }

            #[inline]
            fn compare_set(&self, current: $value_type, new: $value_type) -> Result<(), $value_type> {
                self.compare_set(current, new)
            }

            #[inline]
            fn compare_set_weak(&self, current: $value_type, new: $value_type) -> Result<(), $value_type> {
                self.compare_set_weak(current, new)
            }

            #[inline]
            fn compare_exchange(&self, current: $value_type, new: $value_type) -> $value_type {
                self.compare_and_exchange(current, new)
            }

            #[inline]
            fn compare_exchange_weak(
                &self,
                current: $value_type,
                new: $value_type,
            ) -> Result<$value_type, $value_type> {
                self.compare_and_exchange_weak(current, new)
            }

            fn fetch_update<F>(&self, f: F) -> $value_type
            where
                F: FnMut($value_type) -> $value_type,
            {
                self.fetch_update(f)
            }

            fn update_and_get<F>(&self, f: F) -> $value_type
            where
                F: FnMut($value_type) -> $value_type,
            {
                self.update_and_get(f)
            }

            fn try_update<F>(&self, f: F) -> Option<$value_type>
            where
                F: FnMut($value_type) -> Option<$value_type>,
            {
                self.try_update(f)
            }

            fn try_update_and_get<F>(&self, f: F) -> Option<$value_type>
            where
                F: FnMut($value_type) -> Option<$value_type>,
            {
                self.try_update_and_get(f)
            }
        }

        impl crate::atomic::atomic_number_ops::AtomicNumberOps for $name {
            #[inline]
            fn fetch_add(&self, delta: $value_type) -> $value_type {
                self.fetch_add_with_ordering(delta, Ordering::AcqRel)
            }

            #[inline]
            fn fetch_sub(&self, delta: $value_type) -> $value_type {
                self.fetch_sub_with_ordering(delta, Ordering::AcqRel)
            }

            fn fetch_mul(&self, factor: $value_type) -> $value_type {
                self.fetch_mul(factor)
            }

            fn fetch_div(&self, divisor: $value_type) -> $value_type {
                self.fetch_div(divisor)
            }
        }

        // The public primitive aliases wrap `crate::Atomic<T>`, so integration
        // tests cannot call these module-private generated backend methods
        // directly. Keep their return and state-transition contract exercised
        // in the root package unit-test target for every primitive expansion.
        #[cfg(test)]
        mod generated_backend_tests {
            use super::$name;
            use crate::atomic::atomic_number_ops::AtomicNumberOps;
            use crate::atomic::atomic_ops::AtomicOps;
            use std::sync::atomic::Ordering;

            #[test]
            fn test_generated_backend_numeric_and_bit_operations() {
                let atomic = $name::new(8 as $value_type);
                assert_eq!(atomic.fetch_inc(), 8 as $value_type);
                assert_eq!(atomic.fetch_inc_with_ordering(Ordering::AcqRel), 9 as $value_type);
                assert_eq!(atomic.fetch_dec(), 10 as $value_type);
                assert_eq!(atomic.fetch_dec_with_ordering(Ordering::Relaxed), 9 as $value_type);
                assert_eq!(atomic.fetch_add(2 as $value_type), 8 as $value_type);
                assert_eq!(atomic.fetch_add_with_ordering(2 as $value_type, Ordering::Release), 10 as $value_type);
                assert_eq!(atomic.fetch_sub(1 as $value_type), 12 as $value_type);
                assert_eq!(atomic.fetch_sub_with_ordering(3 as $value_type, Ordering::AcqRel), 11 as $value_type);
                assert_eq!(atomic.fetch_mul(2 as $value_type), 8 as $value_type);
                assert_eq!(atomic.fetch_div(4 as $value_type), 16 as $value_type);
                assert_eq!(atomic.load(), 4 as $value_type);

                let bits = $name::new(0b1100 as $value_type);
                assert_eq!(bits.fetch_and(0b1010 as $value_type), 0b1100 as $value_type);
                assert_eq!(bits.fetch_or(0b0011 as $value_type), 0b1000 as $value_type);
                assert_eq!(bits.fetch_xor(0b0010 as $value_type), 0b1011 as $value_type);
                assert_eq!(bits.fetch_not(), 0b1001 as $value_type);
                let inverted = !(0b1001 as $value_type);
                assert_eq!(bits.fetch_max(<$value_type>::MIN), inverted);
                assert_eq!(bits.fetch_min(<$value_type>::MAX), inverted);
                assert_eq!(bits.load(), inverted);
            }

            #[test]
            fn test_generated_backend_update_and_accumulate_contracts() {
                let atomic = $name::new(4 as $value_type);
                assert_eq!(atomic.fetch_update(|value| value.wrapping_add(2)), 4 as $value_type);
                assert_eq!(atomic.update_and_get(|value| value.wrapping_mul(2)), 12 as $value_type);
                assert_eq!(atomic.try_update(|value| Some(value.wrapping_sub(1))), Some(12 as $value_type));
                assert_eq!(atomic.try_update(|_| None), None);
                assert_eq!(atomic.try_update_and_get(|value| Some(value.wrapping_add(3))), Some(14 as $value_type));
                assert_eq!(atomic.try_update_and_get(|_| None), None);
                assert_eq!(atomic.fetch_accumulate(2 as $value_type, |value, delta| value.wrapping_add(delta)), 14 as $value_type);
                assert_eq!(atomic.accumulate_and_get(3 as $value_type, |value, delta| value.wrapping_add(delta)), 19 as $value_type);
                assert_eq!(atomic.load(), 19 as $value_type);
            }

            #[test]
            fn test_generated_backend_trait_forwarding_preserves_results() {
                let atomic = $name::new(1 as $value_type);
                assert_eq!(< $name as AtomicOps >::load(&atomic), 1 as $value_type);
                < $name as AtomicOps >::store(&atomic, 2 as $value_type);
                assert_eq!(< $name as AtomicOps >::swap(&atomic, 3 as $value_type), 2 as $value_type);
                assert_eq!(< $name as AtomicOps >::compare_set(&atomic, 3 as $value_type, 4 as $value_type), Ok(()));
                assert_eq!(< $name as AtomicOps >::compare_set(&atomic, 3 as $value_type, 5 as $value_type), Err(4 as $value_type));
                assert_eq!(< $name as AtomicOps >::compare_exchange(&atomic, 4 as $value_type, 5 as $value_type), 4 as $value_type);
                let weak_exchange = < $name as AtomicOps >::compare_exchange_weak(&atomic, 5 as $value_type, 6 as $value_type);
                assert!(matches!(weak_exchange, Ok(value) | Err(value) if value == 5 as $value_type));
                < $name as AtomicOps >::store(&atomic, 6 as $value_type);
                let weak_set = < $name as AtomicOps >::compare_set_weak(&atomic, 6 as $value_type, 7 as $value_type);
                match weak_set {
                    Ok(()) => assert_eq!(< $name as AtomicOps >::load(&atomic), 7 as $value_type),
                    Err(observed) => {
                        assert_eq!(observed, 6 as $value_type);
                        assert_eq!(< $name as AtomicOps >::load(&atomic), 6 as $value_type);
                    }
                }

                < $name as AtomicOps >::store_with_ordering(&atomic, 8 as $value_type, Ordering::Release);
                assert_eq!(< $name as AtomicOps >::load_with_ordering(&atomic, Ordering::Acquire), 8 as $value_type);
                assert_eq!(< $name as AtomicOps >::swap_with_ordering(&atomic, 9 as $value_type, Ordering::AcqRel), 8 as $value_type);
                assert_eq!(< $name as AtomicOps >::compare_exchange_with_ordering(&atomic, 9 as $value_type, 10 as $value_type, Ordering::AcqRel, Ordering::Acquire), Ok(9 as $value_type));
                assert_eq!(< $name as AtomicOps >::fetch_update(&atomic, |value| value.wrapping_add(1)), 10 as $value_type);
                assert_eq!(< $name as AtomicOps >::update_and_get(&atomic, |value| value.wrapping_add(1)), 12 as $value_type);
                assert_eq!(< $name as AtomicOps >::try_update(&atomic, |value| Some(value.wrapping_add(1))), Some(12 as $value_type));
                assert_eq!(< $name as AtomicOps >::try_update_and_get(&atomic, |value| Some(value.wrapping_add(1))), Some(14 as $value_type));

                assert_eq!(< $name as AtomicNumberOps >::fetch_add(&atomic, 2 as $value_type), 14 as $value_type);
                assert_eq!(< $name as AtomicNumberOps >::fetch_sub(&atomic, 1 as $value_type), 16 as $value_type);
                assert_eq!(< $name as AtomicNumberOps >::fetch_mul(&atomic, 2 as $value_type), 15 as $value_type);
                assert_eq!(< $name as AtomicNumberOps >::fetch_div(&atomic, 2 as $value_type), 30 as $value_type);
                assert_eq!(atomic.inner().load(Ordering::Relaxed), 15 as $value_type);
            }
        }
    };
}
