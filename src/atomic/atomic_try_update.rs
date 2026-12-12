// =============================================================================
//    Copyright (c) 2025 - 2026 Haixing Hu.
//
//    SPDX-License-Identifier: Apache-2.0
//
//    Licensed under the Apache License, Version 2.0.
// =============================================================================

//! # Internal Atomic Conditional Update Trait
//!
//! Defines ordered conditional updates for primitive integer backends.

use std::sync::atomic::AtomicI8;
use std::sync::atomic::AtomicI16;
use std::sync::atomic::AtomicI32;
use std::sync::atomic::AtomicI64;
use std::sync::atomic::AtomicIsize;
use std::sync::atomic::AtomicU8;
use std::sync::atomic::AtomicU16;
use std::sync::atomic::AtomicU32;
use std::sync::atomic::AtomicU64;
use std::sync::atomic::AtomicUsize;
use std::sync::atomic::Ordering;

use super::atomic_ops::AtomicOps;

/// Runs a conditional update for any scalar backend using explicit orderings.
///
/// It reads the current value, asks `f` for a candidate, then retries a strong
/// compare-exchange with the value observed after each failure. Consequently,
/// `f` may run repeatedly, including after spurious backend failures, and must
/// not rely on an exact call count or perform externally visible side effects.
/// A callback rejection is linearized by the read or failed CAS that supplied
/// its value; a commit is linearized by the successful CAS. The helper returns
/// the successful CAS's previous value or the rejected observation. Concrete
/// integer adapters use native conditional-update operations; generic scalar
/// APIs use this helper for integer, boolean, and floating-point values.
///
/// # Type Parameters
///
/// * `P` - An atomic backend supporting ordered load and compare-exchange.
/// * `F` - A callback that proposes a candidate or rejects an observation.
///
/// # Parameters
///
/// * `primitive` - The atomic backend to update.
/// * `success` - Ordering used by the committing compare-exchange.
/// * `failure` - Ordering used by initial and retry reads and failed CASes.
/// * `f` - Returns `Some(candidate)` to attempt a commit or `None` to reject.
///
/// # Returns
///
/// Returns `Ok(previous)` after a successful commit, or `Err(observed)` when
/// `f` rejects that observation. The rejected value may be stale on return.
///
/// # Errors
///
/// Returns `Err(observed)` when `f` returns `None`; the rejected attempt does
/// not write to the atomic.
///
/// # Panics
///
/// Propagates a panic from `f`. The panicking attempt does not update the
/// atomic, but it cannot roll back writes performed by `f` or other threads.
pub(crate) fn try_update_with_ordering<P, F>(
    primitive: &P,
    success: Ordering,
    failure: Ordering,
    mut f: F,
) -> Result<P::Value, P::Value>
where
    P: AtomicOps,
    P::Value: Copy,
    F: FnMut(P::Value) -> Option<P::Value>,
{
    let mut current = primitive.load_with_ordering(failure);
    loop {
        let Some(next) = f(current) else {
            return Err(current);
        };
        match primitive.compare_exchange_with_ordering(current, next, success, failure) {
            Ok(previous) => return Ok(previous),
            Err(observed) => current = observed,
        }
    }
}

use portable_atomic::AtomicI128;
use portable_atomic::AtomicU128;

/// Runs an ordered conditional update on a primitive integer backend.
///
/// Standard-library atomics delegate to their stable `try_update` method.
/// Portable 128-bit atomics use `portable-atomic`'s equivalent `fetch_update`
/// because the standard library does not provide 128-bit integer atomics.
///
/// # Type Parameters
///
/// * `T` - The primitive integer value stored by the backend atomic.
pub(crate) trait AtomicTryUpdate<T> {
    /// Applies `f` and returns the previous value, or the observed value when
    /// `f` rejects the update.
    ///
    /// # Type Parameters
    ///
    /// * `F` - The closure type used to compute a candidate value.
    ///
    /// # Parameters
    ///
    /// * `set_order` - Memory ordering used when the update succeeds.
    /// * `fetch_order` - Memory ordering used when reading or retrying.
    /// * `f` - The retryable callback; Some(candidate) attempts a commit and
    ///   None rejects the observed value.
    ///
    /// # Returns
    ///
    /// `Ok(previous)` when the closure accepts and commits a replacement;
    /// otherwise `Err(observed)` contains the value at the rejected attempt.
    ///
    /// # Errors
    ///
    /// Returns `Err(observed)` when `f` rejects the update. The atomic remains
    /// unchanged in that case.
    fn try_update_with_ordering<F>(&self, set_order: Ordering, fetch_order: Ordering, f: F) -> Result<T, T>
    where
        F: FnMut(T) -> Option<T>;
}

macro_rules! impl_std_atomic_try_update {
    ($($atomic:ty => $value:ty),+ $(,)?) => {
        $(
            impl AtomicTryUpdate<$value> for $atomic {
                #[inline]
                fn try_update_with_ordering<F>(
                    &self,
                    set_order: Ordering,
                    fetch_order: Ordering,
                    f: F,
                ) -> Result<$value, $value>
                where
                    F: FnMut($value) -> Option<$value>,
                {
                    self.try_update(set_order, fetch_order, f)
                }
            }
        )+
    };
}

impl_std_atomic_try_update!(
    AtomicI8 => i8,
    AtomicI16 => i16,
    AtomicI32 => i32,
    AtomicI64 => i64,
    AtomicIsize => isize,
    AtomicU8 => u8,
    AtomicU16 => u16,
    AtomicU32 => u32,
    AtomicU64 => u64,
    AtomicUsize => usize,
);

macro_rules! impl_portable_atomic_try_update {
    ($($atomic:ty => $value:ty),+ $(,)?) => {
        $(
            impl AtomicTryUpdate<$value> for $atomic {
                #[inline]
                fn try_update_with_ordering<F>(
                    &self,
                    set_order: Ordering,
                    fetch_order: Ordering,
                    f: F,
                ) -> Result<$value, $value>
                where
                    F: FnMut($value) -> Option<$value>,
                {
                    self.fetch_update(set_order, fetch_order, f)
                }
            }
        )+
    };
}

impl_portable_atomic_try_update!(AtomicI128 => i128, AtomicU128 => u128);
