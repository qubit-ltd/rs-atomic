// =============================================================================
//    Copyright (c) 2025 - 2026 Haixing Hu.
//
//    SPDX-License-Identifier: Apache-2.0
//
//    Licensed under the Apache License, Version 2.0.
// =============================================================================

//! Pointer atomic wrapper and ordered view.
//!
//! Pointer values pass through Loom unchanged. The wrapper never dereferences
//! them and never owns their pointees; callers must keep each pointee alive for
//! every use of its address, including uses by modeled threads.

use crate::{
    RmwOrder,
    common::{dispatch_compare_exchange, dispatch_swap, dispatch_update},
};

/// A Loom atomic pointer whose pointee remains caller-owned.
///
/// The pointer address is passed to Loom unchanged. This type never dereferences
/// the pointer or manages the pointee's lifetime, so callers must ensure that
/// every pointee remains valid for as long as any thread may use its address.
pub struct LoomAtomicPtr<T> {
    inner: loom::sync::atomic::AtomicPtr<T>,
}
impl<T> LoomAtomicPtr<T> {
    /// Creates an atomic pointer without taking ownership of its pointee.
    ///
    /// The address is stored unchanged. The caller remains responsible for
    /// keeping any pointee alive while its address can be used.
    pub fn new(value: *mut T) -> Self {
        Self {
            inner: loom::sync::atomic::AtomicPtr::new(value),
        }
    }
    /// Consumes the wrapper and returns its stored pointer.
    ///
    /// This does not access or take ownership of the pointee.
    pub fn into_inner(self) -> *mut T {
        self.inner.into_inner()
    }
    /// Borrows the same underlying Loom atomic used by this wrapper.
    ///
    /// Native atomic operations through this reference share the wrapper's
    /// state and may use Loom's full pointer atomic API.
    pub fn as_loom_atomic(&self) -> &loom::sync::atomic::AtomicPtr<T> {
        &self.inner
    }
    /// Reads the pointer without synchronization.
    ///
    /// The caller must ensure no other thread accesses the atomic for the
    /// duration of this read. This is the safety precondition of Loom's
    /// `AtomicPtr::unsync_load`; it does not permit dereferencing the pointer.
    ///
    /// # Safety
    /// No other thread may access this atomic while this value is read, as
    /// required by Loom's `AtomicPtr::unsync_load`.
    pub unsafe fn unsync_load(&self) -> *mut T {
        unsafe { self.inner.unsync_load() }
    }
    /// Loads with Acquire ordering.
    pub fn load(&self) -> *mut T {
        self.inner.load(loom::sync::atomic::Ordering::Acquire)
    }
    /// Loads with Relaxed ordering.
    pub fn load_relaxed(&self) -> *mut T {
        self.inner.load(loom::sync::atomic::Ordering::Relaxed)
    }
    /// Loads with SeqCst ordering.
    pub fn load_seq_cst(&self) -> *mut T {
        self.inner.load(loom::sync::atomic::Ordering::SeqCst)
    }
    /// Stores with Release ordering.
    pub fn store(&self, value: *mut T) {
        self.inner
            .store(value, loom::sync::atomic::Ordering::Release)
    }
    /// Stores with Relaxed ordering.
    pub fn store_relaxed(&self, value: *mut T) {
        self.inner
            .store(value, loom::sync::atomic::Ordering::Relaxed)
    }
    /// Stores with SeqCst ordering.
    pub fn store_seq_cst(&self, value: *mut T) {
        self.inner
            .store(value, loom::sync::atomic::Ordering::SeqCst)
    }
    /// Creates an ordered view.
    pub fn rmw(&self, order: RmwOrder) -> LoomPtrRmw<'_, T> {
        LoomPtrRmw {
            atomic: self,
            order,
        }
    }
    /// Creates a Relaxed view.
    pub fn relaxed(&self) -> LoomPtrRmw<'_, T> {
        self.rmw(RmwOrder::Relaxed)
    }
    /// Creates a SeqCst view.
    pub fn seq_cst(&self) -> LoomPtrRmw<'_, T> {
        self.rmw(RmwOrder::SeqCst)
    }
    /// Grants exclusive mutable access to the pointer slot.
    ///
    /// The closure borrows only the stored pointer slot; it does not borrow,
    /// dereference, or take ownership of the pointee.
    pub fn with_mut<R>(&mut self, f: impl FnOnce(&mut *mut T) -> R) -> R {
        self.inner.with_mut(f)
    }
    /// Exchanges the pointer with AcqRel ordering.
    pub fn swap(&self, value: *mut T) -> *mut T {
        self.rmw(RmwOrder::AcqRel).swap(value)
    }
    /// Performs an AcqRel strong compare-exchange.
    pub fn compare_exchange(&self, old: *mut T, new: *mut T) -> Result<*mut T, *mut T> {
        self.rmw(RmwOrder::AcqRel).compare_exchange(old, new)
    }
    /// Performs an AcqRel weak compare-exchange.
    pub fn compare_exchange_weak(&self, old: *mut T, new: *mut T) -> Result<*mut T, *mut T> {
        self.rmw(RmwOrder::AcqRel).compare_exchange_weak(old, new)
    }
    /// Applies a total update and returns the old pointer.
    pub fn fetch_update(&self, f: impl FnMut(*mut T) -> *mut T) -> *mut T {
        self.rmw(RmwOrder::AcqRel).fetch_update(f)
    }
    /// Applies a total update and returns the committed pointer.
    pub fn update_and_get(&self, f: impl FnMut(*mut T) -> *mut T) -> *mut T {
        self.rmw(RmwOrder::AcqRel).update_and_get(f)
    }
    /// Attempts an update and returns the old pointer or rejection.
    pub fn try_fetch_update(
        &self,
        f: impl FnMut(*mut T) -> Option<*mut T>,
    ) -> Result<*mut T, *mut T> {
        self.rmw(RmwOrder::AcqRel).try_fetch_update(f)
    }
    /// Attempts an update and returns the new pointer or rejection.
    pub fn try_update_and_get(
        &self,
        f: impl FnMut(*mut T) -> Option<*mut T>,
    ) -> Result<*mut T, *mut T> {
        self.rmw(RmwOrder::AcqRel).try_update_and_get(f)
    }
    /// Attempts an update with an associated result.
    pub fn try_update_with<R, E, F>(&self, f: F) -> Result<R, E>
    where
        F: FnMut(*mut T) -> Result<(*mut T, R), E>,
    {
        self.rmw(RmwOrder::AcqRel).try_update_with(f)
    }
}
#[must_use = "an ordered view has no effect until an operation is called"]
pub struct LoomPtrRmw<'a, T> {
    atomic: &'a LoomAtomicPtr<T>,
    order: RmwOrder,
}
impl<T> LoomPtrRmw<'_, T> {
    /// Exchanges the pointer with the view's success ordering.
    pub fn swap(self, value: *mut T) -> *mut T {
        dispatch_swap(self.order, |success| self.atomic.inner.swap(value, success))
    }
    /// Performs a strong compare-exchange using the view ordering pair.
    pub fn compare_exchange(self, old: *mut T, new: *mut T) -> Result<*mut T, *mut T> {
        dispatch_compare_exchange(self.order, |success, failure| {
            self.atomic
                .inner
                .compare_exchange(old, new, success, failure)
        })
    }
    /// Performs a weak compare-exchange using the view ordering pair.
    pub fn compare_exchange_weak(self, old: *mut T, new: *mut T) -> Result<*mut T, *mut T> {
        dispatch_compare_exchange(self.order, |success, failure| {
            self.atomic
                .inner
                .compare_exchange_weak(old, new, success, failure)
        })
    }
    /// Applies a total update and returns the old pointer.
    pub fn fetch_update(self, mut f: impl FnMut(*mut T) -> *mut T) -> *mut T {
        self.try_fetch_update(|v| Some(f(v))).expect("total update")
    }
    /// Applies a total update and returns committed pointer.
    pub fn update_and_get(self, mut f: impl FnMut(*mut T) -> *mut T) -> *mut T {
        self.try_update_and_get(|v| Some(f(v)))
            .expect("total update")
    }
    /// Attempts an update and returns old pointer or rejection.
    pub fn try_fetch_update(
        self,
        f: impl FnMut(*mut T) -> Option<*mut T>,
    ) -> Result<*mut T, *mut T> {
        dispatch_update(self.order, |success, failure| {
            self.atomic.inner.fetch_update(success, failure, f)
        })
    }
    /// Attempts an update and returns new pointer or rejection.
    pub fn try_update_and_get(
        self,
        mut f: impl FnMut(*mut T) -> Option<*mut T>,
    ) -> Result<*mut T, *mut T> {
        self.try_update_with(|old| match f(old) {
            Some(next) => Ok((next, next)),
            None => Err(old),
        })
    }
    /// Attempts an update and returns its final associated result.
    pub fn try_update_with<R, E, F>(self, mut f: F) -> Result<R, E>
    where
        F: FnMut(*mut T) -> Result<(*mut T, R), E>,
    {
        let mut last = None;
        let _ = dispatch_update(self.order, |success, failure| {
            self.atomic.inner.fetch_update(success, failure, |cur| {
                drop(last.take());
                match f(cur) {
                    Ok((next, out)) => {
                        last = Some(Ok(out));
                        Some(next)
                    }
                    Err(err) => {
                        last = Some(Err(err));
                        None
                    }
                }
            })
        });
        last.expect("Loom invokes the callback before returning")
    }
}
