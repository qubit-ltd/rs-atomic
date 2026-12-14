// =============================================================================
//    Copyright (c) 2025 - 2026 Haixing Hu.
//
//    SPDX-License-Identifier: Apache-2.0
//
//    Licensed under the Apache License, Version 2.0.
// =============================================================================

//! Pointer atomic container and its default-order operations.

use loom::sync::atomic::AtomicPtr;
use loom::sync::atomic::Ordering;

use super::LoomPtrRmw;
use crate::RmwOrder;

/// A Loom atomic pointer that leaves pointee ownership with the caller.
///
/// Pointer addresses pass through unchanged. This wrapper never dereferences
/// the pointer or manages the pointee's lifetime. Keep each pointee alive while
/// any modeled thread may use its address. Its `unsync_load` follows Loom's
/// backend contract: no other thread may access the atomic during that read,
/// and prior accesses must be properly synchronized. Scheduling accesses at
/// different times alone does not establish safety; a prior unsynchronized
/// access can invalidate a later bare read.
///
/// # Type Parameters
/// - `T`: pointee type. The wrapper does not require `T: Copy`.
///
/// # Examples
/// ```
/// use qubit_atomic_loom::LoomAtomicPtr;
///
/// loom::model(|| {
///     let mut item = 5_u8;
///     let pointer = std::ptr::from_mut(&mut item);
///     let atomic = LoomAtomicPtr::new(pointer);
///     assert!(std::ptr::eq(atomic.load(), pointer));
/// });
/// ```
pub struct LoomAtomicPtr<T> {
    /// The pointer slot modeled by Loom; pointee ownership remains external.
    pub(super) inner: AtomicPtr<T>,
}

impl<T> LoomAtomicPtr<T> {
    /// Creates an atomic pointer without taking ownership of its pointee.
    ///
    /// # Parameters
    /// - `value`: address to store without dereferencing.
    ///
    /// # Returns
    /// A new pointer wrapper.
    pub fn new(value: *mut T) -> Self {
        Self {
            inner: AtomicPtr::new(value),
        }
    }

    /// Consumes the wrapper and returns its stored address without accessing
    /// the pointee.
    ///
    /// # Returns
    /// The pointer value stored in this atomic.
    pub fn into_inner(self) -> *mut T {
        self.inner.into_inner()
    }

    /// Borrows the same Loom atomic used by this wrapper.
    ///
    /// Native atomic calls through the reference observe and modify this
    /// wrapper's state.
    ///
    /// # Returns
    /// A shared reference to the underlying pointer atomic.
    pub fn as_loom_atomic(&self) -> &AtomicPtr<T> {
        &self.inner
    }

    /// Reads the pointer without synchronization or dereferencing it.
    ///
    /// # Returns
    /// The pointer value observed by Loom's unsynchronized read.
    ///
    /// # Safety
    /// No other thread may access this atomic during the read, and all accesses
    /// must obey Rust's synchronization requirements. A prior unsynchronized
    /// access can invalidate this read even when scheduling separates them;
    /// separation alone does not establish a happens-before relationship.
    pub unsafe fn unsync_load(&self) -> *mut T {
        unsafe { self.inner.unsync_load() }
    }

    /// Loads the pointer using Acquire ordering.
    ///
    /// # Returns
    /// The pointer observed by the load.
    pub fn load(&self) -> *mut T {
        self.inner.load(Ordering::Acquire)
    }

    /// Loads the pointer using Relaxed ordering.
    ///
    /// # Returns
    /// The pointer observed by the load.
    pub fn load_relaxed(&self) -> *mut T {
        self.inner.load(Ordering::Relaxed)
    }

    /// Loads the pointer using SeqCst ordering.
    ///
    /// # Returns
    /// The pointer observed by the load.
    pub fn load_seq_cst(&self) -> *mut T {
        self.inner.load(Ordering::SeqCst)
    }

    /// Stores an address using Release ordering, without dereferencing it.
    ///
    /// # Parameters
    /// - `value`: address to store.
    pub fn store(&self, value: *mut T) {
        self.inner.store(value, Ordering::Release)
    }

    /// Stores an address using Relaxed ordering.
    ///
    /// # Parameters
    /// - `value`: address to store.
    pub fn store_relaxed(&self, value: *mut T) {
        self.inner.store(value, Ordering::Relaxed)
    }

    /// Stores an address using SeqCst ordering.
    ///
    /// # Parameters
    /// - `value`: address to store.
    pub fn store_seq_cst(&self, value: *mut T) {
        self.inner.store(value, Ordering::SeqCst)
    }

    /// Creates a borrowed view that applies the selected ordering to RMW
    /// operations.
    ///
    /// # Parameters
    /// - `order`: success ordering and its corresponding CAS failure ordering.
    ///
    /// # Returns
    /// A view borrowing this pointer atomic.
    pub fn rmw(&self, order: RmwOrder) -> LoomPtrRmw<'_, T> {
        LoomPtrRmw { atomic: self, order }
    }

    /// Creates a Relaxed read-modify-write view.
    ///
    /// # Returns
    /// A view borrowing this pointer atomic.
    pub fn relaxed(&self) -> LoomPtrRmw<'_, T> {
        self.rmw(RmwOrder::Relaxed)
    }

    /// Creates a SeqCst read-modify-write view.
    ///
    /// # Returns
    /// A view borrowing this pointer atomic.
    pub fn seq_cst(&self) -> LoomPtrRmw<'_, T> {
        self.rmw(RmwOrder::SeqCst)
    }

    /// Provides exclusive mutable access to the pointer slot, not to its
    /// pointee.
    ///
    /// # Type Parameters
    /// - `R`: value returned by the access closure.
    ///
    /// # Parameters
    /// - `f`: closure called with a mutable reference to the stored pointer.
    ///
    /// # Returns
    /// The value returned by `f`.
    pub fn with_mut<R>(&mut self, f: impl FnOnce(&mut *mut T) -> R) -> R {
        self.inner.with_mut(f)
    }

    /// Exchanges the pointer using the default AcqRel ordering.
    ///
    /// # Parameters
    /// - `value`: address to store.
    ///
    /// # Returns
    /// The pointer previously stored.
    pub fn swap(&self, value: *mut T) -> *mut T {
        self.rmw(RmwOrder::AcqRel).swap(value)
    }

    /// Performs a strong compare-exchange using default AcqRel/Acquire
    /// orderings.
    ///
    /// # Parameters
    /// - `old`: expected address.
    /// - `new`: replacement address when `old` matches.
    ///
    /// # Returns
    /// `Ok(old)` on success or `Err(observed)` on failure.
    pub fn compare_exchange(&self, old: *mut T, new: *mut T) -> Result<*mut T, *mut T> {
        self.rmw(RmwOrder::AcqRel).compare_exchange(old, new)
    }

    /// Performs a weak compare-exchange using default AcqRel/Acquire orderings.
    ///
    /// # Parameters
    /// - `old`: expected address.
    /// - `new`: replacement address when `old` matches.
    ///
    /// # Returns
    /// `Ok(old)` on success or `Err(observed)` on failure, including spurious
    /// failure.
    pub fn compare_exchange_weak(&self, old: *mut T, new: *mut T) -> Result<*mut T, *mut T> {
        self.rmw(RmwOrder::AcqRel).compare_exchange_weak(old, new)
    }

    /// Applies a total update using default AcqRel/Acquire orderings.
    ///
    /// # Parameters
    /// - `f`: callback producing a replacement address; contention may call it
    ///   repeatedly.
    ///
    /// # Returns
    /// The address observed before the successful update.
    pub fn fetch_update(&self, f: impl FnMut(*mut T) -> *mut T) -> *mut T {
        self.rmw(RmwOrder::AcqRel).fetch_update(f)
    }

    /// Applies a total update and returns its committed address.
    ///
    /// # Parameters
    /// - `f`: callback producing a replacement address; contention may call it
    ///   repeatedly.
    ///
    /// # Returns
    /// The address committed by the successful update.
    pub fn update_and_get(&self, f: impl FnMut(*mut T) -> *mut T) -> *mut T {
        self.rmw(RmwOrder::AcqRel).update_and_get(f)
    }

    /// Attempts an update using default AcqRel/Acquire orderings.
    ///
    /// # Parameters
    /// - `f`: callback returning `None` to reject the current address.
    ///
    /// # Returns
    /// `Ok(old)` after a commit or `Err(observed)` when the callback rejects.
    pub fn try_fetch_update(&self, f: impl FnMut(*mut T) -> Option<*mut T>) -> Result<*mut T, *mut T> {
        self.rmw(RmwOrder::AcqRel).try_fetch_update(f)
    }

    /// Attempts an update and returns its committed address.
    ///
    /// # Parameters
    /// - `f`: callback returning `None` to reject the current address.
    ///
    /// # Returns
    /// `Ok(new)` after a commit or `Err(observed)` when the callback rejects.
    pub fn try_update_and_get(&self, f: impl FnMut(*mut T) -> Option<*mut T>) -> Result<*mut T, *mut T> {
        self.rmw(RmwOrder::AcqRel).try_update_and_get(f)
    }

    /// Attempts an update that also computes an associated result.
    ///
    /// # Type Parameters
    /// - `R`: result returned for the committed proposal.
    /// - `E`: rejection value returned by the callback.
    /// - `F`: callback type.
    ///
    /// # Parameters
    /// - `f`: callback proposing an address and result, or rejecting; it may
    ///   run repeatedly under contention.
    ///
    /// # Returns
    /// The callback result from the final successful proposal or final
    /// rejection.
    pub fn try_update_with<R, E, F>(&self, f: F) -> Result<R, E>
    where
        F: FnMut(*mut T) -> Result<(*mut T, R), E>,
    {
        self.rmw(RmwOrder::AcqRel).try_update_with(f)
    }
}
