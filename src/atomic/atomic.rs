// =============================================================================
//    Copyright (c) 2025 - 2026 Haixing Hu.
//
//    SPDX-License-Identifier: Apache-2.0
//
//    Licensed under the Apache License, Version 2.0.
// =============================================================================

//! # Generic Atomic Wrapper
//!
//! Provides the public [`Atomic<T>`] wrapper for supported primitive values.

use std::sync::atomic::Ordering;

use super::atomic_ops::AtomicOps;
use super::atomic_value::AtomicValue;
use super::rmw::Rmw;
use super::rmw_order::RmwOrder;

// Provides arithmetic methods for supported numeric values.
mod number_ops;
// Provides arithmetic and bitwise methods for integer values.
mod integer_ops;
// Provides logical methods for boolean values.
mod bool_ops;
// Implements bitwise methods for integer values.
mod bit_ops;
// Implements conditional scalar update methods.
mod update;
// Implements standard traits for the atomic wrapper.
mod trait_impls;

/// A high-level atomic wrapper for supported primitive value types.
///
/// This type is the main entry point for primitive atomic values. It hides
/// explicit memory-ordering parameters behind crate-defined defaults. It also
/// provides ordered RMW views for protocols that need to choose memory order.
///
/// # Type Parameters
///
/// * `T` - A supported value type whose `AtomicValue` implementation supplies
///   the atomic backend.
///
/// Supported value types are:
///
/// - `bool`
/// - `u8`, `i8`, `u16`, `i16`, `u32`, `i32`, `u64`, `i64`, `u128`, `i128`
/// - `usize`, `isize`
/// - `f32`, `f64`
///
/// This crate requires target support for 8-, 16-, 32-, and 64-bit atomics
/// and pointer-width atomics. The `i128` and `u128` specializations use
/// `portable-atomic` and have no matching standard-library atomic types. Other
/// listed types use a standard atomic backend only when the compilation target
/// supports that type. Native lock-free support is target-dependent, and
/// portable backends may use locks
/// when suitable atomic instructions are unavailable. The `as_std_atomic` and
/// `as_std_bits` accessors are consequently available only for supported
/// target/type combinations; float accessors expose their integer bit storage.
///
/// # Specialization API
///
/// Rustdoc documents [`Atomic<T>`] as one generic type rather than generating a
/// separate page for each concrete `T`. The following table summarizes the
/// methods available for each specialization:
///
/// | Specialization | Additional methods |
/// | --- | --- |
/// | `Atomic<bool>` | `fetch_set`, `fetch_clear`, `fetch_not`, `fetch_and`, `fetch_or`, `fetch_xor`, `set_if_false`, `set_if_true` |
/// | `Atomic<i8>`, `Atomic<i16>`, `Atomic<i32>`, `Atomic<i64>`, `Atomic<i128>`, `Atomic<isize>` | `fetch_add`, `fetch_sub`, checked/saturating arithmetic, `fetch_inc`, `fetch_dec`, `try_fetch_inc_up_to`, `try_fetch_dec_down_to`, bitwise operations, `fetch_min`, `fetch_max` |
/// | `Atomic<u8>`, `Atomic<u16>`, `Atomic<u32>`, `Atomic<u64>`, `Atomic<u128>`, `Atomic<usize>` | `fetch_add`, `fetch_sub`, checked/saturating arithmetic, `try_fetch_inc_up_to`, `try_fetch_dec_down_to`, `try_fetch_add_up_to`, `try_fetch_sub_down_to`, `fetch_inc`, `fetch_dec`, bitwise operations, `fetch_min`, `fetch_max` |
/// | `Atomic<f32>`, `Atomic<f64>` | `fetch_add`, `fetch_sub`, conditional updates |
///
/// Generic `fetch_add` and `fetch_sub` are shared by numeric values when `T`
/// implements [`crate::AtomicNumber`] and its primitive backend implements
/// `AtomicNumberOps<Value = T>`. These methods use the default
/// read-modify-write ordering; ordered add/sub operations apply to concrete
/// integer and float implementations on [`Rmw`] views, subject to each
/// operation's backend support. Integer-only checked, saturating, bounded,
/// bitwise, min/max and increment/decrement operations are implemented for
/// concrete integer specializations; ordered integer arithmetic is available
/// where supported. This does not create an ordered variant for every method.
///
/// The bounded increment/decrement methods are available for signed and
/// unsigned integers. Their candidate may equal the bound, but checked
/// overflow or underflow still rejects the update. Delta-taking bounded
/// add/sub methods are available only for unsigned integers.
///
/// All supported specializations also provide [`new`](Self::new),
/// [`load`](Self::load), [`store`](Self::store), [`swap`](Self::swap),
/// [`compare_set`](Self::compare_set),
/// [`compare_set_weak`](Self::compare_set_weak),
/// [`compare_and_exchange`](Self::compare_and_exchange),
/// [`fetch_update`](Self::fetch_update),
/// [`update_and_get`](Self::update_and_get),
/// [`try_fetch_update`](Self::try_fetch_update),
/// [`try_update_and_get`](Self::try_update_and_get), and
/// [`try_update_with`](Self::try_update_with). Strong
/// [`compare_exchange`](Self::compare_exchange) returns `Result<old, actual>`,
/// while the convenience [`compare_and_exchange`](Self::compare_and_exchange)
/// returns the observed value directly. Weak `compare_and_exchange_weak`
/// returns `Result<old, actual>` so a spurious failure is distinguishable.
/// Boolean `set_if_false` and `set_if_true` remain convenience methods
/// returning `Result<(), actual>`; use conditional update when a different
/// transition is needed. Removed legacy spellings and wrapper entry points are
/// not aliases in the current API; see the migration guide for their
/// replacements.
///
/// Integer arithmetic operations intentionally follow Rust atomic integer
/// semantics and wrap on overflow and underflow. Use [`crate::AtomicCount`] or
/// [`crate::AtomicSignedCount`] when overflow or underflow must be rejected
/// instead of wrapping.
///
/// Floating-point compare-and-set/exchange operations compare raw
/// [`to_bits`](f32::to_bits) representations, not [`PartialEq`]. This means
/// distinct bit patterns that compare equal, such as `0.0` and `-0.0`, do not
/// match for CAS, and NaN payloads must match exactly. Prefer
/// [`compare_set`](Self::compare_set) or
/// [`compare_set_weak`](Self::compare_set_weak) when the caller needs an
/// explicit success indicator for `f32` or `f64`.
///
/// Integer-only operations are unavailable for non-integer values:
///
/// ```compile_fail
/// use qubit_atomic::Atomic;
/// let value = Atomic::<f32>::new(1.0);
/// value.fetch_and(1.0);
/// ```
///
/// # Examples
///
/// ```rust
/// use qubit_atomic::Atomic;
///
/// let counter = Atomic::<u64>::new(0);
/// counter.fetch_inc();
/// assert_eq!(counter.load(), 1);
///
/// let flag = Atomic::new(false);
/// assert_eq!(flag.fetch_set(), false);
/// assert!(flag.load());
/// ```
///
/// An ordered boolean bitwise update can call the operation directly on its
/// ordered view. It returns the old value, and even an unchanged result still
/// performs an RMW with the selected ordering.
///
/// ```rust
/// use qubit_atomic::atomic::RmwOrder;
/// use qubit_atomic::Atomic;
///
/// let flag = Atomic::new(true);
/// let mask = false;
/// let old = flag.rmw(RmwOrder::AcqRel).fetch_and(mask);
/// assert!(old);
/// assert!(!flag.load());
/// ```
///
/// When the value type is ambiguous (for example integer literals), specify
/// `T` explicitly with a [turbofish] on the constructor, or by annotating the
/// binding:
///
/// ```rust
/// use qubit_atomic::Atomic;
///
/// let wide: Atomic<u64> = Atomic::new(0);
/// assert_eq!(wide.load(), 0u64);
///
/// let narrow = Atomic::<i16>::new(0);
/// assert_eq!(narrow.load(), 0i16);
/// ```
///
/// [turbofish]: https://doc.rust-lang.org/book/appendix-02-operators.html#the-turbofish
#[doc(alias = "AtomicBool")]
#[doc(alias = "AtomicI8")]
#[doc(alias = "AtomicU8")]
#[doc(alias = "AtomicI16")]
#[doc(alias = "AtomicU16")]
#[doc(alias = "AtomicI32")]
#[doc(alias = "AtomicU32")]
#[doc(alias = "AtomicI64")]
#[doc(alias = "AtomicU64")]
#[doc(alias = "AtomicI128")]
#[doc(alias = "AtomicU128")]
#[doc(alias = "AtomicIsize")]
#[doc(alias = "AtomicUsize")]
#[doc(alias = "AtomicF32")]
#[doc(alias = "AtomicF64")]
#[repr(transparent)]
pub struct Atomic<T>
where
    T: AtomicValue,
{
    /// Primitive backend that performs the concrete atomic operations for `T`.
    pub(super) primitive: T::Primitive,
}

impl<T> Atomic<T>
where
    T: AtomicValue,
{
    /// Creates a new atomic value.
    ///
    /// # Parameters
    ///
    /// * `value` - The initial value.
    ///
    /// # Returns
    ///
    /// An atomic wrapper initialized to `value`.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use qubit_atomic::Atomic;
    ///
    /// let atomic = Atomic::new(42);
    /// assert_eq!(atomic.load(), 42);
    /// ```
    ///
    /// To pick a concrete `T` when inference would be ambiguous (for example
    /// `0` as `u64` vs `i32`), write `Atomic::<T>::new(...)` (turbofish) or add
    /// a type annotation on the binding (for example `let x: Atomic<u64> =
    /// ...`):
    ///
    /// ```rust
    /// use qubit_atomic::Atomic;
    ///
    /// let a = Atomic::<u64>::new(0);
    /// assert_eq!(a.load(), 0u64);
    ///
    /// let b: Atomic<isize> = Atomic::new(0);
    /// assert_eq!(b.load(), 0isize);
    /// ```
    #[must_use = "use the returned value"]
    #[inline]
    pub fn new(value: T) -> Self {
        Self {
            primitive: T::new_primitive(value),
        }
    }

    /// Loads the current value.
    ///
    /// Uses `Acquire` ordering by default.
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
    /// let atomic = Atomic::new(7);
    /// assert_eq!(atomic.load(), 7);
    /// ```
    #[must_use = "use the returned value"]
    #[inline]
    pub fn load(&self) -> T {
        AtomicOps::load(&self.primitive)
    }

    /// Loads the current value with relaxed ordering.
    #[must_use = "use the returned value"]
    #[inline]
    pub fn load_relaxed(&self) -> T {
        AtomicOps::load_with_ordering(&self.primitive, Ordering::Relaxed)
    }

    /// Loads the current value with sequentially consistent ordering.
    #[must_use = "use the returned value"]
    #[inline]
    pub fn load_seq_cst(&self) -> T {
        AtomicOps::load_with_ordering(&self.primitive, Ordering::SeqCst)
    }

    /// Stores a new value.
    ///
    /// Uses `Release` ordering by default.
    ///
    /// # Parameters
    ///
    /// * `value` - The value to publish into the atomic.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use qubit_atomic::Atomic;
    ///
    /// let atomic = Atomic::new(1);
    /// atomic.store(2);
    /// assert_eq!(atomic.load(), 2);
    /// ```
    #[inline]
    pub fn store(&self, value: T) {
        AtomicOps::store(&self.primitive, value);
    }

    ///
    /// Stores a value with relaxed ordering.
    ///
    /// # Parameters
    ///
    /// * `value` - The value to publish into the atomic.
    #[inline]
    pub fn store_relaxed(&self, value: T) {
        AtomicOps::store_with_ordering(&self.primitive, value, Ordering::Relaxed);
    }

    ///
    /// Stores a value with sequentially consistent ordering.
    ///
    /// # Parameters
    ///
    /// * `value` - The value to publish into the atomic.
    #[inline]
    pub fn store_seq_cst(&self, value: T) {
        AtomicOps::store_with_ordering(&self.primitive, value, Ordering::SeqCst);
    }

    ///
    /// Borrows this atomic with the requested read-modify-write ordering.
    ///
    /// # Parameters
    ///
    /// * `order` - The selected RmwOrder, which determines success and failure
    ///   orderings.
    #[must_use = "use the returned value"]
    #[inline]
    pub fn rmw(&self, order: RmwOrder) -> Rmw<'_, T> {
        Rmw::new(self, order)
    }

    /// Borrows this atomic with relaxed read-modify-write ordering.
    #[must_use = "use the returned value"]
    #[inline]
    pub fn relaxed(&self) -> Rmw<'_, T> {
        self.rmw(RmwOrder::Relaxed)
    }

    /// Borrows this atomic with sequentially consistent RMW ordering.
    #[must_use = "use the returned value"]
    #[inline]
    pub fn seq_cst(&self) -> Rmw<'_, T> {
        self.rmw(RmwOrder::SeqCst)
    }

    /// Consumes this atomic and returns its stored value.
    #[must_use = "use the returned value"]
    #[inline]
    pub fn into_inner(self) -> T {
        self.load()
    }

    /// Compares and exchanges the value, returning the old value or the
    /// observed value on failure.
    ///
    /// # Parameters
    ///
    /// * `expected` - The value that must still be current for the exchange to
    ///   commit.
    /// * `new` - The candidate value to publish when the expected value
    ///   matches.
    ///
    /// The operation uses AcqRel ordering on success and Acquire ordering on
    /// failure. `Ok` contains the replaced value; `Err` contains the observed
    /// value that prevented the exchange.
    #[inline]
    pub fn compare_exchange(&self, expected: T, new: T) -> Result<T, T> {
        let (success, failure) = RmwOrder::AcqRel.pair();
        AtomicOps::compare_exchange_with_ordering(&self.primitive, expected, new, success, failure)
    }

    /// Weak compare-exchange can fail spuriously. This backend may provide a
    /// stronger operation, but callers should use the weak operation's result
    /// contract.
    ///
    /// # Parameters
    ///
    /// * `expected` - The value that must still be current for the exchange to
    ///   commit.
    /// * `new` - The candidate value to publish when the expected value
    ///   matches.
    ///
    /// A weak operation may fail spuriously. Its failure ordering is Acquire.
    /// # Parameters
    ///
    /// * `expected` - The value that must still be current for the exchange to
    ///   commit.
    /// * `new` - The candidate value to publish when the expected value
    ///   matches.
    #[inline]
    pub fn compare_exchange_weak(&self, expected: T, new: T) -> Result<T, T> {
        self.rmw(RmwOrder::AcqRel).compare_exchange_weak(expected, new)
    }

    /// Swaps the current value with `value`.
    ///
    /// Unlike [`store`](Self::store), this returns the value that was in the
    /// atomic immediately before the swap, in the same atomic step. Use
    /// [`store`](Self::store) when you do not need the previous value.
    ///
    /// Uses `AcqRel` ordering by default.
    ///
    /// # Parameters
    ///
    /// * `value` - The new value to store.
    ///
    /// # Returns
    ///
    /// The previous value.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use qubit_atomic::Atomic;
    ///
    /// let a = Atomic::new(100);
    /// a.store(200);
    /// // store has no return value; you only see the new value via load().
    /// assert_eq!(a.load(), 200);
    ///
    /// let b = Atomic::new(100);
    /// // swap returns the old value and installs the new one atomically.
    /// assert_eq!(b.swap(200), 100);
    /// assert_eq!(b.load(), 200);
    /// ```
    #[must_use = "use the returned value"]
    #[inline]
    pub fn swap(&self, value: T) -> T {
        AtomicOps::swap(&self.primitive, value)
    }

    /// Compares the current value with `current` and stores `new` on match.
    ///
    /// Uses `AcqRel` ordering on success and `Acquire` ordering on failure.
    ///
    /// # Parameters
    ///
    /// * `current` - The expected current value.
    /// * `new` - The replacement value to store when the comparison matches.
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
    /// let atomic = Atomic::new(1);
    /// assert!(atomic.compare_set(1, 2).is_ok());
    /// assert_eq!(atomic.load(), 2);
    /// assert_eq!(atomic.compare_set(1, 3), Err(2));
    /// ```
    #[inline]
    pub fn compare_set(&self, current: T, new: T) -> Result<(), T> {
        AtomicOps::compare_set(&self.primitive, current, new)
    }

    /// Weak version of [`compare_set`](Self::compare_set).
    ///
    /// This operation may fail spuriously and is intended for retry loops.
    ///
    /// # Parameters
    ///
    /// * `current` - The expected current value.
    /// * `new` - The replacement value to store when the comparison matches.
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
    /// let atomic = Atomic::new(1);
    /// loop {
    ///     match atomic.compare_set_weak(1, 2) {
    ///         Ok(()) => break,
    ///         Err(actual) => assert_eq!(actual, 1),
    ///     }
    /// }
    /// assert_eq!(atomic.load(), 2);
    /// ```
    #[inline]
    pub fn compare_set_weak(&self, current: T, new: T) -> Result<(), T> {
        AtomicOps::compare_set_weak(&self.primitive, current, new)
    }

    /// Compares and exchanges the value, returning the value seen before the
    /// operation.
    ///
    /// For integer and boolean values, success is described by value
    /// equality with `current`. For `f32` and `f64`, success is described by
    /// bit equality with `current` instead.
    ///
    /// # Parameters
    ///
    /// * `current` - The expected current value.
    /// * `new` - The replacement value to store when the comparison matches.
    ///
    /// # Returns
    ///
    /// The value observed before the operation completed. For integers and
    /// `bool`, the comparison uses value equality; for `f32` and `f64`, it
    /// uses bit equality. Thus, `0.0` and `-0.0` are different comparison
    /// values, while NaNs with the same bits match.
    ///
    /// For `Atomic<f32>` and `Atomic<f64>`, CAS compares raw IEEE-754 bit
    /// patterns rather than [`PartialEq`]. A returned floating-point value
    /// comparing equal to `current` is therefore not always enough to prove
    /// success; use [`compare_set`](Self::compare_set) for an explicit
    /// `Ok`/`Err`, or compare [`to_bits`](f32::to_bits) values yourself.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use qubit_atomic::Atomic;
    ///
    /// let atomic = Atomic::new(5);
    /// assert_eq!(atomic.compare_and_exchange(5, 10), 5);
    /// assert_eq!(atomic.load(), 10);
    /// assert_eq!(atomic.compare_and_exchange(5, 0), 10);
    /// ```
    #[must_use = "use the returned value"]
    #[inline]
    pub fn compare_and_exchange(&self, current: T, new: T) -> T {
        AtomicOps::compare_exchange(&self.primitive, current, new)
    }

    /// Weak version of [`compare_and_exchange`](Self::compare_and_exchange).
    ///
    /// This operation may fail spuriously and is intended for retry loops.
    ///
    /// # Parameters
    ///
    /// * `current` - The expected current value.
    /// * `new` - The replacement value to store when the comparison matches.
    ///
    /// # Returns
    ///
    /// `Ok(previous)` means the operation committed and replaced the value.
    /// `Err(observed)` means it did not commit, whether the comparison found
    /// a different value or the weak operation failed spuriously. In
    /// particular, `Err(current)` (the expected value) is possible when the
    /// observed value still matches it.
    ///
    /// # Errors
    ///
    /// Returns `Err(observed)` with the value observed when the operation did
    /// not commit. A weak exchange may return this error spuriously even when
    /// `observed` matches `current`.
    ///
    /// For `Atomic<f32>` and `Atomic<f64>`, matching uses raw-bit equality:
    /// `0.0` and `-0.0` have different bits, while NaNs with identical bits
    /// match. [`to_bits`](f32::to_bits) describes the bit pattern used for
    /// matching and the observed value; it does not indicate whether a weak
    /// operation committed. Use the `Ok` or `Err` result for that signal:
    /// even equal expected and observed bits can accompany a spurious `Err`.
    ///
    /// # Examples
    ///
    /// Weak CAS may fail spuriously; retry on `Err(actual)`.
    ///
    /// ```rust
    /// use qubit_atomic::Atomic;
    ///
    /// let atomic = Atomic::new(5);
    /// let mut current = 5;
    /// loop {
    ///     match atomic.compare_and_exchange_weak(current, 10) {
    ///         Ok(previous) => {
    ///             assert_eq!(previous, current);
    ///             break;
    ///         }
    ///         Err(actual) => current = actual,
    ///     }
    /// }
    /// assert_eq!(atomic.load(), 10);
    /// ```
    #[inline]
    pub fn compare_and_exchange_weak(&self, current: T, new: T) -> Result<T, T> {
        AtomicOps::compare_exchange_weak(&self.primitive, current, new)
    }

    /// Applies an infallible transformation until its candidate is committed,
    /// then returns the previous value.
    ///
    /// The closure receives the current value and returns a replacement. The
    /// compare-exchange loop may call it repeatedly after contention or a
    /// spurious backend failure, so it must not perform externally visible
    /// side effects or depend on an exact call count. Success linearizes at
    /// the successful CAS. This method uses AcqRel ordering for successful
    /// updates and Acquire ordering for reads and failed CASes.
    ///
    /// # Type Parameters
    ///
    /// * `F` - An `FnMut(T) -> T` transformation that may run more than once.
    ///
    /// # Parameters
    ///
    /// * `f` - Computes a replacement for the value observed by this attempt.
    ///
    /// # Returns
    ///
    /// Returns the value observed before the successful update, as supplied
    /// to the closure for the committing attempt.
    ///
    /// # Panics
    ///
    /// Panics if `f` panics. A callback-body panic before commit leaves that
    /// attempt uncommitted. A by-value value captured by `f` can panic during
    /// destruction after a normal callback return and successful commit; the
    /// panic then does not reveal whether the atomic was updated. The
    /// regression
    /// test `test_update_callback_capture_drop_panic_keeps_successful_commit`
    /// covers this behavior. Writes already performed by `f` or other threads
    /// are not rolled back.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use qubit_atomic::Atomic;
    ///
    /// let atomic = Atomic::new(3);
    /// assert_eq!(atomic.fetch_update(|x| x * 2), 3);
    /// assert_eq!(atomic.load(), 6);
    /// ```
    #[inline]
    pub fn fetch_update<F>(&self, f: F) -> T
    where
        F: FnMut(T) -> T,
    {
        AtomicOps::fetch_update(&self.primitive, f)
    }

    /// Applies an infallible transformation until its candidate is committed,
    /// then returns that committed candidate.
    ///
    /// The closure receives the current value and returns a replacement. The
    /// compare-exchange loop may call it repeatedly after contention or a
    /// spurious backend failure, so it must not perform externally visible
    /// side effects or depend on an exact call count. Success linearizes at
    /// the successful CAS; this method returns its candidate without loading
    /// again. It uses AcqRel ordering for successful updates and Acquire
    /// ordering for reads and failed CASes.
    ///
    /// # Type Parameters
    ///
    /// * `F` - An `FnMut(T) -> T` transformation that may run more than once.
    ///
    /// # Parameters
    ///
    /// * `f` - Computes a replacement for the value observed by this attempt.
    ///
    /// # Returns
    ///
    /// Returns the candidate committed by the successful update.
    ///
    /// # Panics
    ///
    /// Panics if `f` panics. A callback-body panic before commit leaves that
    /// attempt uncommitted. A by-value value captured by `f` can panic during
    /// destruction after a normal callback return and successful commit; the
    /// panic then does not reveal whether the atomic was updated. The
    /// regression
    /// test `test_update_callback_capture_drop_panic_keeps_successful_commit`
    /// covers this behavior. Writes already performed by `f` or other threads
    /// are not rolled back.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use qubit_atomic::Atomic;
    ///
    /// let atomic = Atomic::new(3);
    /// assert_eq!(atomic.update_and_get(|x| x * 2), 6);
    /// assert_eq!(atomic.load(), 6);
    /// ```
    #[inline]
    pub fn update_and_get<F>(&self, f: F) -> T
    where
        F: FnMut(T) -> T,
    {
        AtomicOps::update_and_get(&self.primitive, f)
    }
}

macro_rules! impl_const_new {
    ($value:ty, $backend:ty) => {
        impl Atomic<$value>
        where
            $value: AtomicValue<Primitive = $backend>,
        {
            /// Constructs a scalar atomic in a static initializer.
            #[must_use = "use the returned value"]
            #[inline]
            pub const fn const_new(value: $value) -> Self {
                Self {
                    primitive: <$backend>::new(value),
                }
            }
        }
    };
}

macro_rules! impl_std_atomic_ref {
    ($value:ty, $backend:ty, $std:ty) => {
        impl Atomic<$value> {
            /// Borrows the standard library atomic storage used by this type.
            #[must_use = "use the returned value"]
            #[inline]
            pub fn as_std_atomic(&self) -> &$std {
                self.primitive.inner()
            }
        }
    };
}

macro_rules! impl_std_bits_ref {
    ($value:ty, $backend:ty, $std:ty) => {
        impl Atomic<$value> {
            /// Borrows the integer atomic storage containing this float's bits.
            #[must_use = "use the returned value"]
            #[inline]
            pub fn as_std_bits(&self) -> &$std {
                self.primitive.inner()
            }
        }
    };
}

impl_std_atomic_ref!(
    bool,
    super::atomic_bool_backend::AtomicBoolBackend,
    std::sync::atomic::AtomicBool
);
impl_std_atomic_ref!(i8, super::atomic_i8::AtomicI8Backend, std::sync::atomic::AtomicI8);
impl_std_atomic_ref!(i16, super::atomic_i16::AtomicI16Backend, std::sync::atomic::AtomicI16);
impl_std_atomic_ref!(i32, super::atomic_i32::AtomicI32Backend, std::sync::atomic::AtomicI32);
impl_std_atomic_ref!(i64, super::atomic_i64::AtomicI64Backend, std::sync::atomic::AtomicI64);
impl_std_atomic_ref!(
    isize,
    super::atomic_isize::AtomicIsizeBackend,
    std::sync::atomic::AtomicIsize
);
impl_std_atomic_ref!(u8, super::atomic_u8::AtomicU8Backend, std::sync::atomic::AtomicU8);
impl_std_atomic_ref!(u16, super::atomic_u16::AtomicU16Backend, std::sync::atomic::AtomicU16);
impl_std_atomic_ref!(u32, super::atomic_u32::AtomicU32Backend, std::sync::atomic::AtomicU32);
impl_std_atomic_ref!(u64, super::atomic_u64::AtomicU64Backend, std::sync::atomic::AtomicU64);
impl_std_atomic_ref!(
    usize,
    super::atomic_usize::AtomicUsizeBackend,
    std::sync::atomic::AtomicUsize
);
impl_std_bits_ref!(
    f32,
    super::atomic_f32_backend::AtomicF32Backend,
    std::sync::atomic::AtomicU32
);
impl_std_bits_ref!(
    f64,
    super::atomic_f64_backend::AtomicF64Backend,
    std::sync::atomic::AtomicU64
);

impl_const_new!(bool, super::atomic_bool_backend::AtomicBoolBackend);
impl_const_new!(f32, super::atomic_f32_backend::AtomicF32Backend);
impl_const_new!(f64, super::atomic_f64_backend::AtomicF64Backend);
impl_const_new!(i8, super::atomic_i8::AtomicI8Backend);
impl_const_new!(i16, super::atomic_i16::AtomicI16Backend);
impl_const_new!(i32, super::atomic_i32::AtomicI32Backend);
impl_const_new!(i64, super::atomic_i64::AtomicI64Backend);
impl_const_new!(i128, super::atomic_i128::AtomicI128Backend);
impl_const_new!(isize, super::atomic_isize::AtomicIsizeBackend);
impl_const_new!(u8, super::atomic_u8::AtomicU8Backend);
impl_const_new!(u16, super::atomic_u16::AtomicU16Backend);
impl_const_new!(u32, super::atomic_u32::AtomicU32Backend);
impl_const_new!(u64, super::atomic_u64::AtomicU64Backend);
impl_const_new!(u128, super::atomic_u128::AtomicU128Backend);
impl_const_new!(usize, super::atomic_usize::AtomicUsizeBackend);
