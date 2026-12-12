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
/// Concrete integer adapters below use their backend's native conditional
/// update operation. Generic scalar APIs use this helper because their value
/// type may also be boolean or floating point.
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
    /// * `f` - Computes a replacement value, or rejects the update with `None`.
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
    fn try_update_with_ordering<F>(
        &self,
        set_order: Ordering,
        fetch_order: Ordering,
        f: F,
    ) -> Result<T, T>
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
