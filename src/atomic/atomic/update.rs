// =============================================================================
//    Copyright (c) 2025 - 2026 Haixing Hu.
//
//    SPDX-License-Identifier: Apache-2.0
//
//    Licensed under the Apache License, Version 2.0.
// =============================================================================

//! Conditional scalar update methods.

use std::sync::atomic::Ordering;

use super::super::atomic_ops::AtomicOps;
use super::super::atomic_value::AtomicValue;
use super::super::rmw::Rmw;
use super::Atomic;

impl<T: AtomicValue> Atomic<T> {
    /// Conditionally updates the value, returning the previous value on
    /// success or the observed value when the closure rejects the update.
    ///
    /// The closure receives each attempt's current value and returns `Some`
    /// with a candidate or `None` to reject it. Contention can cause repeated
    /// calls after failed CASes, so avoid externally visible side effects and
    /// assumptions about call count. A rejection is linearized by the read
    /// that supplied the rejected value; success is linearized by its CAS.
    /// This method uses AcqRel ordering for successful updates and Acquire
    /// ordering for reads and failed CASes.
    ///
    /// # Type Parameters
    ///
    /// * `F` - An `FnMut(T) -> Option<T>` predicate and candidate function.
    ///
    /// # Parameters
    ///
    /// * `f` - Returns `Some(next)` to attempt a commit or `None` to reject.
    ///
    /// # Returns
    ///
    /// Returns `Ok(previous)` after a successful commit, or `Err(observed)`
    /// when `f` rejects the observed value. The rejected value may be stale
    /// when this method returns.
    ///
    /// # Errors
    ///
    /// Returns `Err(observed)` when `f` returns `None`; the rejected attempt
    /// performs no write.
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
    #[must_use = "use the returned value"]
    pub fn try_fetch_update<F>(&self, f: F) -> Result<T, T>
    where
        F: FnMut(T) -> Option<T>,
    {
        self.primitive
            .try_update_with_ordering(Ordering::AcqRel, Ordering::Acquire, f)
    }

    /// Conditionally updates the value and returns its committed candidate or
    /// the value observed when the closure rejects the update.
    ///
    /// The closure receives each attempt's current value and returns `Some`
    /// with a candidate or `None` to reject it. Contention can cause repeated
    /// calls after failed CASes, so avoid externally visible side effects and
    /// assumptions about call count. Rejection is linearized by the read that
    /// supplied the rejected value; success is linearized by its CAS. The
    /// returned value is the committed candidate, without a subsequent load.
    /// This method uses AcqRel ordering for successful updates and Acquire
    /// ordering for reads and failed CASes.
    ///
    /// # Type Parameters
    ///
    /// * `F` - An `FnMut(T) -> Option<T>` predicate and candidate function.
    ///
    /// # Parameters
    ///
    /// * `f` - Returns `Some(next)` to attempt a commit or `None` to reject.
    ///
    /// # Returns
    ///
    /// Returns `Ok(committed)` after a successful update, or `Err(observed)`
    /// when `f` rejects the observed value. The rejected value may be stale
    /// when this method returns.
    ///
    /// # Errors
    ///
    /// Returns `Err(observed)` when `f` returns `None`; the rejected attempt
    /// performs no write.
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
    #[must_use = "use the returned value"]
    pub fn try_update_and_get<F>(&self, mut f: F) -> Result<T, T>
    where
        F: FnMut(T) -> Option<T>,
    {
        let mut updated = None;
        let result = self
            .primitive
            .try_update_with_ordering(Ordering::AcqRel, Ordering::Acquire, |current| {
                f(current).inspect(|next| updated = Some(*next))
            });
        result.map(|_| updated.expect("accepted update commits its candidate"))
    }

    /// Computes a candidate and a result together, returning the result from
    /// the attempt whose candidate commits or the error from a rejected
    /// attempt.
    ///
    /// The closure receives each attempt's current value. `Ok((next, result))`
    /// proposes a candidate and associates a result with that attempt;
    /// `Err(error)` rejects it. After CAS failure, that attempt's candidate
    /// and temporary result are dropped before the closure runs again with the
    /// newly observed value. The closure and temporary values may therefore
    /// run or drop repeatedly. Do not perform externally visible side effects
    /// or depend on exact call counts in the closure. Success linearizes at
    /// the committing CAS; rejection linearizes at the read supplying its
    /// input. This method uses AcqRel ordering for successful updates and
    /// Acquire ordering for reads and failed CASes.
    /// This method follows the backend's existing weak-CAS update path, so a
    /// spurious failure may cause `f` to run again. Call
    /// [`Atomic::try_update_with_strong_cas`] when the closure should be
    /// retried only after a value mismatch.
    ///
    /// # Type Parameters
    ///
    /// * `R` - The result derived from the attempt that commits.
    /// * `E` - The business error returned when an attempt rejects.
    /// * `F` - An `FnMut(T) -> Result<(T, R), E>` update closure.
    ///
    /// # Parameters
    ///
    /// * `f` - Returns a candidate and associated result, or an error to reject
    ///   the observed value.
    ///
    /// # Returns
    ///
    /// Returns `Ok(result)` from the committed attempt or the `E` from the
    /// attempt that rejects its input. Rejected observations may be stale on
    /// return.
    ///
    /// # Errors
    ///
    /// Returns the error produced by the rejecting attempt, which performs no
    /// write.
    ///
    /// # Panics
    ///
    /// Panics if `f`, a candidate or temporary result destructor, or a
    /// by-value value captured by `f` panics during destruction. If the
    /// callback body panics before its candidate commits, that attempt performs
    /// no update; writes made by the closure or other threads are not rolled
    /// back. A captured-value destructor can instead panic after a normal
    /// callback return and successful commit, so the panic does not reveal
    /// whether the atomic was updated. The regression test
    /// `test_update_callback_capture_drop_panic_keeps_successful_commit` covers
    /// this case.
    pub fn try_update_with<R, E, F>(&self, mut f: F) -> Result<R, E>
    where
        F: FnMut(T) -> Result<(T, R), E>,
    {
        let mut last = None;
        let _observed = self
            .primitive
            .try_update_with_ordering(Ordering::AcqRel, Ordering::Acquire, |current| {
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
            });
        last.expect("conditional update invokes the callback before returning")
    }

    /// Computes and conditionally commits a candidate using strong
    /// compare-exchange, returning the result associated with the committed
    /// attempt.
    ///
    /// The closure receives the current value. `Ok((next, result))` proposes
    /// a candidate and result; `Err(error)` rejects the update immediately.
    /// A failed strong compare-exchange means the value changed, so the
    /// closure is retried with the observation returned by that operation.
    /// The closure has no retry limit or fairness guarantee. Even when
    /// `next == current`, a compare-exchange is performed. The initial load
    /// uses Acquire ordering; compare-exchange uses AcqRel on success and
    /// Acquire on failure.
    ///
    /// # Type Parameters
    ///
    /// * `R` - The result derived from the attempt whose candidate commits.
    /// * `E` - The business error returned when an attempt rejects.
    /// * `F` - An `FnMut(T) -> Result<(T, R), E>` update closure.
    ///
    /// # Parameters
    ///
    /// * `f` - Returns a candidate and result, or an error to reject without
    ///   attempting a write.
    ///
    /// # Returns
    ///
    /// Returns the result associated with the successful compare-exchange,
    /// or the error from the first rejecting attempt.
    ///
    /// # Errors
    ///
    /// Returns the closure's error immediately. That attempt performs no
    /// compare-exchange or write.
    ///
    /// # Panics
    ///
    /// Propagates a panic from `f`; that attempt's candidate is not committed.
    pub fn try_update_with_strong_cas<R, E, F>(&self, mut f: F) -> Result<R, E>
    where
        F: FnMut(T) -> Result<(T, R), E>,
    {
        let mut current = self.primitive.load_with_ordering(Ordering::Acquire);
        loop {
            let (next, result) = f(current)?;
            match self
                .primitive
                .compare_exchange_with_ordering(current, next, Ordering::AcqRel, Ordering::Acquire)
            {
                Ok(_) => return Ok(result),
                Err(observed) => current = observed,
            }
        }
    }
}

impl<T: AtomicValue> Rmw<'_, T> {
    /// Applies an infallible transformation using this view's ordering and
    /// returns the previous value.
    ///
    /// The closure receives the value for each attempt and returns a
    /// replacement. Contention or a spurious backend failure may invoke it
    /// repeatedly, so it must avoid externally visible side effects and
    /// assumptions about call count. Success linearizes at the CAS. The
    /// success and failure orderings come from this view's
    /// `RmwOrder::pair()`.
    ///
    /// # Type Parameters
    ///
    /// * `F` - An `FnMut(T) -> T` transformation that may run more than once.
    ///
    /// # Parameters
    ///
    /// * `f` - The callback applied to each observed value; contention may
    ///   invoke it again after a failed compare-exchange.
    ///
    /// # Returns
    ///
    /// Returns the value observed before the successful update.
    ///
    /// # Panics
    ///
    /// Panics if `f` or a by-value captured value panics. A callback-body panic
    /// before commit leaves that attempt uncommitted. A captured-value
    /// destructor can panic after a normal callback return and successful
    /// commit; the panic then does not reveal whether the atomic was updated.
    /// The regression test
    /// `test_update_callback_capture_drop_panic_keeps_successful_commit` covers
    /// this behavior. Prior writes by the closure or other threads remain.
    pub fn fetch_update<F>(self, mut f: F) -> T
    where
        F: FnMut(T) -> T,
    {
        let (atomic, order) = self.parts();
        let (success, failure) = order.pair();
        match atomic
            .primitive
            .try_update_with_ordering(success, failure, |value| Some(f(value)))
        {
            Ok(old) => old,
            Err(_) => unreachable!("infallible update always accepts"),
        }
    }

    /// Applies an infallible transformation using this view's ordering and
    /// returns its committed candidate.
    ///
    /// The closure receives the value for each attempt and returns a
    /// replacement. Contention or a spurious backend failure may invoke it
    /// repeatedly, so it must avoid externally visible side effects and
    /// assumptions about call count. Success linearizes at the CAS; this
    /// method returns that candidate without loading again. The success and
    /// failure orderings come from this view's `RmwOrder::pair()`.
    ///
    /// # Type Parameters
    ///
    /// * `F` - An `FnMut(T) -> T` transformation that may run more than once.
    ///
    /// # Parameters
    ///
    /// * `f` - The callback applied to each observed value; contention may
    ///   invoke it again after a failed compare-exchange.
    ///
    /// # Returns
    ///
    /// Returns the candidate committed by the successful update.
    ///
    /// # Panics
    ///
    /// Panics if `f` or a by-value captured value panics. A callback-body panic
    /// before commit leaves that attempt uncommitted. A captured-value
    /// destructor can panic after a normal callback return and successful
    /// commit; the panic then does not reveal whether the atomic was updated.
    /// The regression test
    /// `test_update_callback_capture_drop_panic_keeps_successful_commit` covers
    /// this behavior. Prior writes by the closure or other threads remain.
    pub fn update_and_get<F>(self, mut f: F) -> T
    where
        F: FnMut(T) -> T,
    {
        let (atomic, order) = self.parts();
        let (success, failure) = order.pair();
        let mut updated = None;
        match atomic.primitive.try_update_with_ordering(success, failure, |value| {
            let next = f(value);
            updated = Some(next);
            Some(next)
        }) {
            Ok(_) => updated.expect("accepted update commits its candidate"),
            Err(_) => unreachable!("infallible update always accepts"),
        }
    }

    /// Conditionally updates the value using this view's ordering, returning
    /// the previous value on success or the rejected observation.
    ///
    /// The closure receives each observed value and returns `Some(next)` to
    /// propose a replacement or `None` to reject it. It may run repeatedly on
    /// CAS contention; avoid externally visible side effects and assumptions
    /// about invocation count. Rejection linearizes at the read supplying its
    /// value; success linearizes at the commit CAS. The success and failure
    /// orderings come from this view's `RmwOrder::pair()`.
    ///
    /// # Type Parameters
    ///
    /// * `F` - An `FnMut(T) -> Option<T>` predicate and candidate function.
    ///
    /// # Parameters
    ///
    /// * `f` - Returns `Some(next)` to attempt a commit or `None` to reject.
    ///
    /// # Returns
    ///
    /// Returns `Ok(previous)` on success or `Err(observed)` on rejection;
    /// the rejected observation may be stale when returned.
    ///
    /// # Errors
    ///
    /// Returns `Err(observed)` when `f` returns `None`; that attempt performs
    /// no write.
    ///
    /// # Panics
    ///
    /// Panics if `f` or a by-value captured value panics. A callback-body panic
    /// before commit leaves that attempt uncommitted. A captured-value
    /// destructor can panic after a normal callback return and successful
    /// commit; the panic then does not reveal whether the atomic was updated.
    /// The regression test
    /// `test_update_callback_capture_drop_panic_keeps_successful_commit` covers
    /// this behavior. Prior writes by the closure or other threads remain.
    pub fn try_fetch_update<F>(self, f: F) -> Result<T, T>
    where
        F: FnMut(T) -> Option<T>,
    {
        let (atomic, order) = self.parts();
        let (success, failure) = order.pair();
        atomic.primitive.try_update_with_ordering(success, failure, f)
    }

    /// Conditionally updates the value using this view's ordering and returns
    /// its committed candidate or the rejected observation.
    ///
    /// The closure receives each observed value and returns `Some(next)` to
    /// propose a replacement or `None` to reject it. It may run repeatedly on
    /// CAS contention; avoid externally visible side effects and assumptions
    /// about invocation count. Rejection linearizes at the read supplying its
    /// value; success linearizes at the commit CAS. The returned value is the
    /// committed candidate, not a later load. The success and failure
    /// orderings come from this view's `RmwOrder::pair()`.
    ///
    /// # Type Parameters
    ///
    /// * `F` - An `FnMut(T) -> Option<T>` predicate and candidate function.
    ///
    /// # Parameters
    ///
    /// * `f` - Returns `Some(next)` to attempt a commit or `None` to reject.
    ///
    /// # Returns
    ///
    /// Returns `Ok(committed)` on success or `Err(observed)` on rejection;
    /// the rejected observation may be stale when returned.
    ///
    /// # Errors
    ///
    /// Returns `Err(observed)` when `f` returns `None`; that attempt performs
    /// no write.
    ///
    /// # Panics
    ///
    /// Panics if `f` or a by-value captured value panics. A callback-body panic
    /// before commit leaves that attempt uncommitted. A captured-value
    /// destructor can panic after a normal callback return and successful
    /// commit; the panic then does not reveal whether the atomic was updated.
    /// The regression test
    /// `test_update_callback_capture_drop_panic_keeps_successful_commit` covers
    /// this behavior. Prior writes by the closure or other threads remain.
    pub fn try_update_and_get<F>(self, mut f: F) -> Result<T, T>
    where
        F: FnMut(T) -> Option<T>,
    {
        let (atomic, order) = self.parts();
        let (success, failure) = order.pair();
        let mut updated = None;
        let result = atomic
            .primitive
            .try_update_with_ordering(success, failure, |value| f(value).inspect(|next| updated = Some(*next)));
        result.map(|_| updated.expect("accepted update commits its candidate"))
    }

    /// Computes a candidate and result together using this view's ordering.
    /// Returns the result from the attempt whose candidate commits, or the
    /// error from an attempt that rejects its input.
    ///
    /// The closure receives each observed value. `Ok((next, result))` proposes
    /// a candidate and associates a result with it; `Err(error)` rejects the
    /// value. After CAS failure, that attempt's candidate and temporary result
    /// are dropped before the closure runs again with the newly observed
    /// value. The closure and temporary values may therefore run or drop
    /// repeatedly. Do not perform externally visible side effects or depend on
    /// exact call counts. Success linearizes at the committing CAS; rejection
    /// linearizes at the read supplying its input. Success and failure
    /// orderings come from this view's `RmwOrder::pair()`.
    ///
    /// # Type Parameters
    ///
    /// * `R` - The result derived from the attempt that commits.
    /// * `E` - The business error returned when an attempt rejects.
    /// * `F` - An `FnMut(T) -> Result<(T, R), E>` update closure.
    ///
    /// # Parameters
    ///
    /// * `f` - Returns a candidate and result, or an error to reject the value.
    ///
    /// # Returns
    ///
    /// Returns `Ok(result)` from the committed attempt or the `E` from the
    /// rejecting attempt.
    ///
    /// # Errors
    ///
    /// Returns the error from the attempt that rejects its input without
    /// writing a value in that attempt.
    ///
    /// # Panics
    ///
    /// Panics if `f`, a candidate or temporary result destructor, or a
    /// by-value value captured by `f` panics during destruction. A callback
    /// body panic before commit leaves that attempt uncommitted. A
    /// captured-value destructor can panic after the callback returns normally
    /// and the update commits; the panic then does not reveal whether the
    /// atomic was updated. The regression test
    /// `test_update_callback_capture_drop_panic_keeps_successful_commit` covers
    /// this case.
    pub fn try_update_with<R, E, F>(self, mut f: F) -> Result<R, E>
    where
        F: FnMut(T) -> Result<(T, R), E>,
    {
        let (atomic, order) = self.parts();
        let (success, failure) = order.pair();
        let mut last = None;
        let _observed = atomic.primitive.try_update_with_ordering(success, failure, |current| {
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
        });
        last.expect("conditional update invokes the callback before returning")
    }
}
