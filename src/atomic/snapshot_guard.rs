// =============================================================================
//    Copyright (c) 2025 - 2026 Haixing Hu.
//
//    SPDX-License-Identifier: Apache-2.0
//
//    Licensed under the Apache License, Version 2.0.
// =============================================================================

use std::fmt;
use std::ops::Deref;
use std::sync::Arc;

use arc_swap::Guard;

/// A read-protected view of one `AtomicRef` snapshot.
///
/// The guard keeps its original allocation alive while the atomic reference is
/// replaced. Use [`as_arc`](Self::as_arc) for identity-based comparison or
/// [`into_arc`](Self::into_arc) to retain that exact snapshot beyond the guard.
///
/// # Type Parameters
///
/// * `T` - The value contained by the protected snapshot.
///
/// # Examples
///
/// ```rust
/// use qubit_atomic::AtomicRef;
///
/// let state = AtomicRef::from_value(7);
/// let snapshot = state.load_guard();
/// assert_eq!(*snapshot, 7);
/// assert_eq!(**snapshot.as_arc(), 7);
/// ```
#[must_use]
pub struct SnapshotGuard<T> {
    /// ArcSwap protection token owning the observed allocation.
    inner: Guard<Arc<T>>,
}

impl<T> SnapshotGuard<T> {
    /// Wraps an ArcSwap read token without changing its protected allocation.
    ///
    /// # Parameters
    ///
    /// * `inner` - The backend guard produced by a protected ArcSwap load.
    pub(crate) fn new(inner: Guard<Arc<T>>) -> Self {
        Self { inner }
    }

    /// Borrows the exact Arc observed by this guard for identity comparison.
    ///
    /// # Returns
    ///
    /// The original snapshot Arc, without cloning it or loading again.
    #[must_use]
    #[inline]
    pub fn as_arc(&self) -> &Arc<T> {
        &self.inner
    }

    /// Converts this guard into an owned Arc for the same observed snapshot.
    ///
    /// # Returns
    ///
    /// An Arc owning the allocation protected by this guard.
    #[must_use]
    #[inline]
    pub fn into_arc(self) -> Arc<T> {
        Guard::into_inner(self.inner)
    }
}

impl<T> Deref for SnapshotGuard<T> {
    /// The protected snapshot value.
    type Target = T;

    /// Borrows the value through the original protected Arc.
    #[inline]
    fn deref(&self) -> &Self::Target {
        &self.inner
    }
}

impl<T: fmt::Debug> fmt::Debug for SnapshotGuard<T> {
    /// Formats the protected snapshot value.
    ///
    /// # Parameters
    ///
    /// * `f` - The formatter that receives the protected snapshot's Debug
    ///   representation.
    #[inline]
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Debug::fmt(&**self, f)
    }
}
