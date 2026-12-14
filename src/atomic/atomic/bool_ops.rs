// =============================================================================
//    Copyright (c) 2025 - 2026 Haixing Hu.
//
//    SPDX-License-Identifier: Apache-2.0
//
//    Licensed under the Apache License, Version 2.0.
// =============================================================================

//! Boolean-specific operations for [`super::Atomic<bool>`].

use std::sync::atomic::AtomicBool;
use std::sync::atomic::Ordering;

use super::super::rmw::Rmw;
use super::super::rmw_order::RmwOrder;
use super::Atomic;

fn dispatch_bool_rmw<F>(atomic: &AtomicBool, order: Ordering, operation: F) -> bool
where
    F: FnOnce(&AtomicBool, Ordering) -> bool,
{
    operation(atomic, order)
}

impl Rmw<'_, bool> {
    /// Atomically ANDs the value with `value` and returns the prior value.
    ///
    /// # Parameters
    ///
    /// * `value` - The operand atomically combined with the current value.
    #[inline]
    pub fn fetch_and(self, value: bool) -> bool {
        let (atomic, order) = self.parts();
        let (success, _) = order.pair();
        dispatch_bool_rmw(atomic.as_std_atomic(), success, |inner, ordering| {
            inner.fetch_and(value, ordering)
        })
    }

    /// Atomically ORs the value with `value` and returns the prior value.
    ///
    /// # Parameters
    ///
    /// * `value` - The operand atomically combined with the current value.
    #[inline]
    pub fn fetch_or(self, value: bool) -> bool {
        let (atomic, order) = self.parts();
        let (success, _) = order.pair();
        dispatch_bool_rmw(atomic.as_std_atomic(), success, |inner, ordering| {
            inner.fetch_or(value, ordering)
        })
    }

    /// Atomically XORs the value with `value` and returns the prior value.
    ///
    /// # Parameters
    ///
    /// * `value` - The operand atomically combined with the current value.
    #[inline]
    pub fn fetch_xor(self, value: bool) -> bool {
        let (atomic, order) = self.parts();
        let (success, _) = order.pair();
        dispatch_bool_rmw(atomic.as_std_atomic(), success, |inner, ordering| {
            inner.fetch_xor(value, ordering)
        })
    }

    /// Atomically flips the value and returns the prior value.
    #[inline]
    pub fn fetch_not(self) -> bool {
        self.fetch_xor(true)
    }

    /// Atomically sets the value to `true` and returns the prior value.
    #[inline]
    pub fn fetch_set(self) -> bool {
        self.swap(true)
    }

    /// Atomically sets the value to `false` and returns the prior value.
    #[inline]
    pub fn fetch_clear(self) -> bool {
        self.swap(false)
    }

    /// Sets the value to `new` only when its current value is `false`.
    ///
    /// Returns `Ok(())` when the compare-exchange succeeds, including when
    /// `new` is also `false`. On mismatch, returns the observed value.
    ///
    /// # Parameters
    ///
    /// * `new` - The value to store when the current value is `false`.
    #[inline]
    pub fn set_if_false(self, new: bool) -> Result<(), bool> {
        self.compare_exchange(false, new).map(|_| ())
    }

    /// Sets the value to `new` only when its current value is `true`.
    ///
    /// Returns `Ok(())` when the compare-exchange succeeds, including when
    /// `new` is also `true`. On mismatch, returns the observed value.
    ///
    /// # Parameters
    ///
    /// * `new` - The value to store when the current value is `true`.
    #[inline]
    pub fn set_if_true(self, new: bool) -> Result<(), bool> {
        self.compare_exchange(true, new).map(|_| ())
    }
}

impl Atomic<bool> {
    /// Sets the value to `true` and returns the previous value.
    #[inline]
    pub fn fetch_set(&self) -> bool {
        self.rmw(RmwOrder::AcqRel).fetch_set()
    }

    /// Sets the value to `false` and returns the previous value.
    #[inline]
    pub fn fetch_clear(&self) -> bool {
        self.rmw(RmwOrder::AcqRel).fetch_clear()
    }

    /// Flips the value and returns the previous value.
    #[inline]
    pub fn fetch_not(&self) -> bool {
        self.rmw(RmwOrder::AcqRel).fetch_not()
    }

    /// Applies logical AND and returns the previous value.
    #[inline]
    pub fn fetch_and(&self, value: bool) -> bool {
        self.rmw(RmwOrder::AcqRel).fetch_and(value)
    }

    /// Applies logical OR and returns the previous value.
    #[inline]
    pub fn fetch_or(&self, value: bool) -> bool {
        self.rmw(RmwOrder::AcqRel).fetch_or(value)
    }

    /// Applies logical XOR and returns the previous value.
    #[inline]
    pub fn fetch_xor(&self, value: bool) -> bool {
        self.rmw(RmwOrder::AcqRel).fetch_xor(value)
    }

    /// Sets the value only if it is currently `false`.
    #[inline]
    pub fn set_if_false(&self, new: bool) -> Result<(), bool> {
        self.rmw(RmwOrder::AcqRel).set_if_false(new)
    }

    /// Sets the value only if it is currently `true`.
    #[inline]
    pub fn set_if_true(&self, new: bool) -> Result<(), bool> {
        self.rmw(RmwOrder::AcqRel).set_if_true(new)
    }
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::AtomicBool;
    use std::sync::atomic::Ordering;

    use super::dispatch_bool_rmw;
    use crate::atomic::RmwOrder;

    #[derive(Debug, PartialEq, Eq)]
    struct Dispatch {
        operation: &'static str,
        operand: bool,
        ordering: Ordering,
    }

    #[test]
    fn test_bool_dispatch_records_single_call_and_order() {
        let atomic = AtomicBool::new(true);
        let mut calls = Vec::new();
        let (_, order) = RmwOrder::Release.pair();
        assert!(dispatch_bool_rmw(&atomic, order, |_, ordering| {
            calls.push(Dispatch {
                operation: "or",
                operand: false,
                ordering,
            });
            true
        }));
        assert_eq!(
            calls,
            [Dispatch {
                operation: "or",
                operand: false,
                ordering: Ordering::Relaxed,
            }]
        );

        calls.clear();
        let (success, failure) = RmwOrder::Release.pair();
        let result = atomic.compare_exchange(true, true, success, failure);
        assert_eq!(result, Ok(true));
        assert_eq!(failure, Ordering::Relaxed);
        assert_eq!(
            atomic.compare_exchange(false, true, success, failure),
            Err(true)
        );
        assert_eq!(failure, Ordering::Relaxed);
    }
}
