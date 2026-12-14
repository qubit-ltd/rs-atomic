// =============================================================================
//    Copyright (c) 2025 - 2026 Haixing Hu.
//
//    SPDX-License-Identifier: Apache-2.0
//
//    Licensed under the Apache License, Version 2.0.
// =============================================================================

//! Ordered pointer read-modify-write operations.

use super::LoomAtomicPtr;
use crate::RmwOrder;
use crate::common::dispatch_compare_exchange;
use crate::common::dispatch_swap;
use crate::common::dispatch_update;

/// A borrowed pointer atomic view that carries one RMW ordering policy.
///
/// Operations preserve pointer addresses and do not dereference pointees.
///
/// # Type Parameters
/// - `'a`: lifetime of the borrowed pointer atomic.
/// - `T`: pointee type; no `Copy` bound is required.
///
/// # Examples
/// ```
/// use qubit_atomic_loom::{LoomAtomicPtr, RmwOrder};
///
/// loom::model(|| {
///     let mut item = 3_u8;
///     let pointer = std::ptr::from_mut(&mut item);
///     let atomic = LoomAtomicPtr::new(pointer);
///     assert!(std::ptr::eq(atomic.rmw(RmwOrder::Release).swap(pointer), pointer));
/// });
/// ```
#[must_use = "an ordered view has no effect until an operation is called"]
pub struct LoomPtrRmw<'a, T> {
    /// Borrow of the pointer atomic receiving this view's operation.
    pub(super) atomic: &'a LoomAtomicPtr<T>,
    /// Memory ordering policy used when this view dispatches operations.
    pub(super) order: RmwOrder,
}

impl<T> LoomPtrRmw<'_, T> {
    /// Exchanges the pointer using this view's success ordering.
    ///
    /// # Parameters
    /// - `value`: address to store.
    ///
    /// # Returns
    /// The pointer previously stored.
    pub fn swap(self, value: *mut T) -> *mut T {
        dispatch_swap(self.order, |success| self.atomic.inner.swap(value, success))
    }

    /// Performs a strong compare-exchange using this view's success/failure
    /// pair.
    ///
    /// # Parameters
    /// - `old`: expected address.
    /// - `new`: replacement address when the expected address matches.
    ///
    /// # Returns
    /// `Ok(old)` after replacement or `Err(observed)` when the address differs.
    pub fn compare_exchange(self, old: *mut T, new: *mut T) -> Result<*mut T, *mut T> {
        dispatch_compare_exchange(self.order, |success, failure| {
            self.atomic.inner.compare_exchange(old, new, success, failure)
        })
    }

    /// Performs a weak compare-exchange using this view's ordering pair.
    ///
    /// # Parameters
    /// - `old`: expected address.
    /// - `new`: replacement address when the expected address matches.
    ///
    /// # Returns
    /// `Ok(old)` after replacement or `Err(observed)` on mismatch. This Loom
    /// implementation forwards to strong compare-exchange and does not model
    /// production weak-CAS spurious failure.
    pub fn compare_exchange_weak(self, old: *mut T, new: *mut T) -> Result<*mut T, *mut T> {
        dispatch_compare_exchange(self.order, |success, failure| {
            self.atomic.inner.compare_exchange_weak(old, new, success, failure)
        })
    }

    /// Applies a total update and returns the old address.
    ///
    /// # Parameters
    /// - `f`: callback producing a new address; contention may call it
    ///   repeatedly.
    ///
    /// # Returns
    /// The address observed before the successful update.
    pub fn fetch_update(self, mut f: impl FnMut(*mut T) -> *mut T) -> *mut T {
        self.try_fetch_update(|v| Some(f(v)))
            .expect("total update always proposes a pointer")
    }

    /// Applies a total update and returns its committed address.
    ///
    /// # Parameters
    /// - `f`: callback producing a new address; contention may call it
    ///   repeatedly.
    ///
    /// # Returns
    /// The address committed by the successful update.
    pub fn update_and_get(self, mut f: impl FnMut(*mut T) -> *mut T) -> *mut T {
        self.try_update_and_get(|v| Some(f(v)))
            .expect("total update always proposes a pointer")
    }

    /// Attempts an update using this view's ordering pair.
    ///
    /// # Parameters
    /// - `f`: callback proposing a new address, or rejecting the current
    ///   address with `None`.
    ///
    /// # Returns
    /// `Ok(old)` after commit or `Err(observed)` after rejection.
    pub fn try_fetch_update(self, f: impl FnMut(*mut T) -> Option<*mut T>) -> Result<*mut T, *mut T> {
        dispatch_update(self.order, |success, failure| {
            self.atomic.inner.fetch_update(success, failure, f)
        })
    }

    /// Attempts an update and returns its committed address.
    ///
    /// # Parameters
    /// - `f`: callback proposing a new address, or rejecting the current
    ///   address with `None`.
    ///
    /// # Returns
    /// `Ok(new)` after commit or `Err(observed)` after rejection.
    pub fn try_update_and_get(self, mut f: impl FnMut(*mut T) -> Option<*mut T>) -> Result<*mut T, *mut T> {
        self.try_update_with(|old| match f(old) {
            Some(next) => Ok((next, next)),
            None => Err(old),
        })
    }

    /// Attempts an update and returns the final callback result.
    ///
    /// # Type Parameters
    /// - `R`: result associated with a committed address.
    /// - `E`: rejection value.
    /// - `F`: callback type.
    ///
    /// # Parameters
    /// - `f`: callback returning a proposed address and result, or a rejection;
    ///   contention may invoke it repeatedly.
    ///
    /// # Returns
    /// The result from the final successful proposal or final rejection.
    pub fn try_update_with<R, E, F>(self, mut f: F) -> Result<R, E>
    where
        F: FnMut(*mut T) -> Result<(*mut T, R), E>,
    {
        let mut last = None;
        let _ = dispatch_update(self.order, |success, failure| {
            self.atomic.inner.fetch_update(success, failure, |current| {
                drop(last.take());
                match f(current) {
                    Ok((next, result)) => {
                        last = Some(Ok(result));
                        Some(next)
                    }
                    Err(error) => {
                        last = Some(Err(error));
                        None
                    }
                }
            })
        });
        last.expect("Loom invokes the callback before returning")
    }
}
