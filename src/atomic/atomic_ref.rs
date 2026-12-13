// =============================================================================
//    Copyright (c) 2025 - 2026 Haixing Hu.
//
//    SPDX-License-Identifier: Apache-2.0
//
//    Licensed under the Apache License, Version 2.0.
// =============================================================================

//! An atomic owner of a non-empty `Arc<T>` snapshot.
//!
//! ArcSwap provides protected reads and safe reclamation. This API compares
//! snapshots by allocation identity and does not promise a globally newest
//! read.

use std::fmt;
use std::sync::Arc;

use arc_swap::ArcSwap;
use arc_swap::Guard;

use super::snapshot_guard::SnapshotGuard;

/// Atomically publishes shared snapshots while readers retain stable versions.
///
/// Each read observes one initialized allocation. Replacing it does not destroy
/// a value while an owned Arc or `SnapshotGuard` still holds that snapshot.
///
/// # Type Parameters
///
/// * `T` - The sized snapshot value shared between readers.
///
/// # Examples
///
/// ```rust
/// use qubit_atomic::AtomicRef;
/// use std::sync::Arc;
///
/// let state = AtomicRef::from_value(10);
/// let prior = state.swap(Arc::new(20));
/// assert_eq!(*prior, 10);
/// assert_eq!(*state.load(), 20);
/// ```
pub struct AtomicRef<T> {
    /// ArcSwap storage for protected access and deferred reclamation.
    inner: ArcSwap<T>,
}

impl<T> AtomicRef<T> {
    /// Creates a container from an existing shared snapshot.
    ///
    /// # Parameters
    ///
    /// * `value` - The owned `Arc` snapshot to publish initially.
    ///
    /// # Returns
    ///
    /// An atomic container publishing `value`.
    #[must_use = "use the returned value"]
    #[inline]
    pub fn new(value: Arc<T>) -> Self {
        Self {
            inner: ArcSwap::from(value),
        }
    }

    /// Creates a container by allocating a snapshot from an owned value.
    ///
    /// # Parameters
    ///
    /// * `value` - The snapshot contents to allocate and publish initially.
    ///
    /// # Returns
    ///
    /// An atomic container publishing the allocated value.
    #[must_use = "use the returned value"]
    #[inline]
    pub fn from_value(value: T) -> Self {
        Self::new(Arc::new(value))
    }

    /// Clones an owned Arc to the snapshot observed by this load.
    ///
    /// # Returns
    ///
    /// An Arc keeping the observed snapshot alive independently of the
    /// container.
    #[must_use = "use the returned value"]
    #[inline]
    pub fn load(&self) -> Arc<T> {
        self.inner.load_full()
    }

    /// Loads a protected short-lived view of one snapshot.
    ///
    /// # Returns
    ///
    /// A guard dereferencing to the value and retaining that exact snapshot.
    #[must_use = "use the returned value"]
    #[inline]
    pub fn load_guard(&self) -> SnapshotGuard<T> {
        SnapshotGuard::new(self.inner.load())
    }

    /// Publishes a new snapshot, releasing the container's ownership of the old
    /// one. If release runs the previous snapshot's destructor and it panics,
    /// the new snapshot has already been published.
    ///
    /// # Parameters
    ///
    /// * `value` - The value to publish into the atomic.
    #[inline]
    pub fn store(&self, value: Arc<T>) {
        self.inner.store(value);
    }

    /// Publishes a snapshot and returns an owned Arc to the replaced snapshot.
    ///
    /// # Parameters
    ///
    /// * `value` - The candidate value to install atomically.
    ///
    /// # Returns
    ///
    /// An Arc to the snapshot replaced by this operation.
    #[must_use = "use the returned value"]
    #[inline]
    pub fn swap(&self, value: Arc<T>) -> Arc<T> {
        self.inner.swap(value)
    }

    /// Replaces the snapshot only when the currently published Arc has the same
    /// identity.
    ///
    /// # Parameters
    ///
    /// * `expected` - The value that must still be current for the exchange to
    ///   commit.
    /// * `new` - The candidate value to publish when the expected value
    ///   matches. The candidate is consumed on either outcome.
    ///
    /// # Returns
    ///
    /// The replaced Arc on success, or the Arc observed by the failed
    /// comparison. The returned Arc retains its snapshot until the last owner
    /// releases it. On failure, dropping the candidate can panic before the
    /// observation is returned.
    #[must_use = "use the returned value"]
    pub fn compare_exchange(&self, expected: &Arc<T>, new: Arc<T>) -> Result<Arc<T>, Arc<T>> {
        let observed = Guard::into_inner(self.inner.compare_and_swap(expected, new));
        if Arc::ptr_eq(&observed, expected) {
            Ok(observed)
        } else {
            Err(observed)
        }
    }

    /// Repeatedly applies a candidate function until its identity CAS succeeds.
    ///
    /// The function may run more than once after contention. A callback panic
    /// leaves its attempt uncommitted. A destructor panic while discarding a
    /// failed candidate or releasing a previous observation can stop retries.
    /// A destructor panic after a successful exchange leaves the commit in
    /// place.
    ///
    /// # Type Parameters
    ///
    /// * `T` - The type of each immutable snapshot.
    ///
    /// # Parameters
    ///
    /// * `f` - Builds a replacement snapshot from the observed Arc; contention
    ///   may call it again after CAS failure.
    ///
    /// # Returns
    ///
    /// The snapshot replaced by the successful update.
    #[must_use = "use the returned value"]
    pub fn fetch_update<F>(&self, mut f: F) -> Arc<T>
    where
        F: FnMut(&Arc<T>) -> Arc<T>,
    {
        let mut current = self.load();
        loop {
            let candidate = f(&current);
            match self.compare_exchange(&current, candidate) {
                Ok(previous) => return previous,
                Err(observed) => current = observed,
            }
        }
    }

    /// Applies an update and returns the Arc installed by the successful CAS.
    ///
    /// # Type Parameters
    ///
    /// * `T` - The type of each immutable snapshot.
    ///
    /// # Parameters
    ///
    /// * `f` - Builds a replacement snapshot from the observed Arc; contention
    ///   may call it again after CAS failure.
    ///
    /// # Returns
    ///
    /// The candidate Arc installed by the successful update.
    #[must_use = "use the returned value"]
    pub fn update_and_get<F>(&self, mut f: F) -> Arc<T>
    where
        F: FnMut(&Arc<T>) -> Arc<T>,
    {
        let mut current = self.load();
        loop {
            let candidate = f(&current);
            let returned = Arc::clone(&candidate);
            match self.compare_exchange(&current, candidate) {
                Ok(_) => return returned,
                Err(observed) => current = observed,
            }
        }
    }

    /// Conditionally updates, returning the replaced Arc or the rejected
    /// observation.
    ///
    /// # Type Parameters
    ///
    /// * `T` - The type of each immutable snapshot.
    ///
    /// # Parameters
    ///
    /// * `f` - Produces `Some(candidate)` to attempt publication or `None` to
    ///   reject without writing; contention may retry it.
    ///
    /// # Returns
    ///
    /// `Ok(old)` after a successful update, or `Err(observed)` when the closure
    /// rejects. The error retains the rejected snapshot until its last owner
    /// releases it.
    pub fn try_fetch_update<F>(&self, mut f: F) -> Result<Arc<T>, Arc<T>>
    where
        F: FnMut(&Arc<T>) -> Option<Arc<T>>,
    {
        let mut current = self.load();
        loop {
            let Some(candidate) = f(&current) else {
                return Err(current);
            };
            match self.compare_exchange(&current, candidate) {
                Ok(previous) => return Ok(previous),
                Err(observed) => current = observed,
            }
        }
    }

    /// Conditionally updates and returns the Arc installed by the successful
    /// CAS.
    ///
    /// # Type Parameters
    ///
    /// * `T` - The type of each immutable snapshot.
    ///
    /// # Parameters
    ///
    /// * `f` - Produces `Some(candidate)` to attempt publication or `None` to
    ///   reject without writing; contention may retry it.
    ///
    /// # Returns
    ///
    /// `Ok(new)` after publication, or `Err(observed)` when the closure
    /// rejects. The error retains the rejected snapshot until its last owner
    /// releases it.
    pub fn try_update_and_get<F>(&self, mut f: F) -> Result<Arc<T>, Arc<T>>
    where
        F: FnMut(&Arc<T>) -> Option<Arc<T>>,
    {
        let mut current = self.load();
        loop {
            let Some(candidate) = f(&current) else {
                return Err(current);
            };
            let returned = Arc::clone(&candidate);
            match self.compare_exchange(&current, candidate) {
                Ok(_) => return Ok(returned),
                Err(observed) => current = observed,
            }
        }
    }

    /// Updates with a fallible callback and returns only the accepted result.
    ///
    /// Contention retries the callback against the newly observed Arc. A
    /// callback error rejects that attempt without publishing a candidate.
    ///
    /// # Type Parameters
    ///
    /// * `T` - The type of each immutable snapshot.
    ///
    /// # Parameters
    ///
    /// * `f` - Returns `Ok((candidate, result))` to attempt publication or an
    ///   error to reject without writing; contention may retry it.
    ///
    /// # Returns
    ///
    /// The result from the successful attempt, or its callback error.
    pub fn try_update_with<F, R, E>(&self, mut f: F) -> Result<R, E>
    where
        F: FnMut(&Arc<T>) -> Result<(Arc<T>, R), E>,
    {
        let mut current = self.load();
        loop {
            let (candidate, result) = f(&current)?;
            match self.compare_exchange(&current, candidate) {
                Ok(_) => return Ok(result),
                Err(observed) => current = observed,
            }
        }
    }
}

impl<T: fmt::Debug> fmt::Debug for AtomicRef<T> {
    /// Formats one observed snapshot for diagnostics.
    ///
    /// # Parameters
    ///
    /// * `f` - The formatter that receives this value’s representation.
    #[inline]
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("AtomicRef").field("value", &self.load()).finish()
    }
}

impl<T: fmt::Display> fmt::Display for AtomicRef<T> {
    /// Formats the value in one owned snapshot.
    ///
    /// # Parameters
    ///
    /// * `f` - The formatter that receives this value’s representation.
    #[inline]
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.load())
    }
}
