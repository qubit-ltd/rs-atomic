// =============================================================================
//    Copyright (c) 2025 - 2026 Haixing Hu.
//
//    SPDX-License-Identifier: Apache-2.0
//
//    Licensed under the Apache License, Version 2.0.
// =============================================================================

//! Conditional scalar update methods.

use super::super::atomic_try_update::try_update_with_ordering;
use super::super::atomic_value::AtomicValue;
use super::super::rmw::Rmw;
use super::Atomic;
use std::sync::atomic::Ordering;

impl<T: AtomicValue> Atomic<T> {
    /// Conditionally updates the value, returning the previous value or the
    /// value observed when the closure rejects the update.
    #[must_use]
    pub fn try_fetch_update<F>(&self, f: F) -> Result<T, T>
    where
        F: FnMut(T) -> Option<T>,
    {
        try_update_with_ordering(&self.primitive, Ordering::AcqRel, Ordering::Acquire, f)
    }

    /// Conditionally updates the value, returning the committed value or the
    /// value observed when the closure rejects the update.
    #[must_use]
    pub fn try_update_and_get<F>(&self, mut f: F) -> Result<T, T>
    where
        F: FnMut(T) -> Option<T>,
    {
        let mut updated = None;
        let result = try_update_with_ordering(
            &self.primitive,
            Ordering::AcqRel,
            Ordering::Acquire,
            |current| f(current).inspect(|next| updated = Some(*next)),
        );
        result.map(|_| updated.expect("accepted update commits its candidate"))
    }

    /// Conditionally updates the value and returns a result derived from the
    /// attempt that committed.
    pub fn try_update_with<R, E, F>(&self, mut f: F) -> Result<R, E>
    where
        F: FnMut(T) -> Result<(T, R), E>,
    {
        let mut last = None;
        let _observed = try_update_with_ordering(
            &self.primitive,
            Ordering::AcqRel,
            Ordering::Acquire,
            |current| {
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
            },
        );
        last.expect("conditional update invokes the callback before returning")
    }
}

impl<T: AtomicValue> Rmw<'_, T> {
    /// Updates the value with this view's ordering and returns the old value.
    pub fn fetch_update<F>(self, mut f: F) -> T
    where
        F: FnMut(T) -> T,
    {
        let (atomic, order) = self.parts();
        let (success, failure) = order.pair();
        match try_update_with_ordering(&atomic.primitive, success, failure, |value| Some(f(value)))
        {
            Ok(old) => old,
            Err(_) => unreachable!("infallible update always accepts"),
        }
    }

    /// Updates the value with this view's ordering and returns the new value.
    pub fn update_and_get<F>(self, mut f: F) -> T
    where
        F: FnMut(T) -> T,
    {
        let (atomic, order) = self.parts();
        let (success, failure) = order.pair();
        let mut updated = None;
        match try_update_with_ordering(&atomic.primitive, success, failure, |value| {
            let next = f(value);
            updated = Some(next);
            Some(next)
        }) {
            Ok(_) => updated.expect("accepted update commits its candidate"),
            Err(_) => unreachable!("infallible update always accepts"),
        }
    }

    /// Conditionally updates the value with this view's ordering and returns
    /// the previous value or the rejected observation.
    pub fn try_fetch_update<F>(self, f: F) -> Result<T, T>
    where
        F: FnMut(T) -> Option<T>,
    {
        let (atomic, order) = self.parts();
        let (success, failure) = order.pair();
        try_update_with_ordering(&atomic.primitive, success, failure, f)
    }

    /// Conditionally updates the value with this view's ordering and returns
    /// the committed value or rejected observation.
    pub fn try_update_and_get<F>(self, mut f: F) -> Result<T, T>
    where
        F: FnMut(T) -> Option<T>,
    {
        let (atomic, order) = self.parts();
        let (success, failure) = order.pair();
        let mut updated = None;
        let result = try_update_with_ordering(&atomic.primitive, success, failure, |value| {
            f(value).inspect(|next| updated = Some(*next))
        });
        result.map(|_| updated.expect("accepted update commits its candidate"))
    }

    /// Conditionally updates the value with this view's ordering and returns
    /// a result derived from the attempt that committed.
    pub fn try_update_with<R, E, F>(self, mut f: F) -> Result<R, E>
    where
        F: FnMut(T) -> Result<(T, R), E>,
    {
        let (atomic, order) = self.parts();
        let (success, failure) = order.pair();
        let mut last = None;
        let _observed = try_update_with_ordering(&atomic.primitive, success, failure, |current| {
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
