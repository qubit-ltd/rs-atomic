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

/// Dispatches one boolean read-modify-write operation with its success ordering.
///
/// The operation closure is called exactly once with the underlying standard
/// boolean atomic and the selected ordering, then its previous value is
/// returned.
///
/// # Type Parameters
///
/// * `F` - The single-call operation applied to the underlying atomic.
///
/// # Parameters
///
/// * `atomic` - The standard boolean atomic that receives the operation.
/// * `_operation_name` - The operation label recorded by unit-test builds.
/// * `_operand` - The operand recorded by unit-test builds.
/// * `order` - The success ordering for the read-modify-write operation.
/// * `operation` - The standard atomic operation to invoke once.
///
/// # Returns
///
/// The value observed before the operation is applied.
fn dispatch_bool_rmw<F>(
    atomic: &AtomicBool,
    _operation_name: &'static str,
    _operand: bool,
    order: Ordering,
    operation: F,
) -> bool
where
    F: FnOnce(&AtomicBool, Ordering) -> bool,
{
    #[cfg(test)]
    record_dispatch(_operation_name, None, _operand, order, None);
    operation(atomic, order)
}

#[cfg(test)]
#[derive(Debug, PartialEq, Eq)]
struct Dispatch {
    operation: &'static str,
    expected: Option<bool>,
    operand: bool,
    success: Ordering,
    failure: Option<Ordering>,
}

#[cfg(test)]
thread_local! {
    static DISPATCHES: std::cell::RefCell<Vec<Dispatch>> = const {
        std::cell::RefCell::new(Vec::new())
    };
}

#[cfg(test)]
fn record_dispatch(
    operation: &'static str,
    expected: Option<bool>,
    operand: bool,
    success: Ordering,
    failure: Option<Ordering>,
) {
    DISPATCHES.with_borrow_mut(|dispatches| {
        dispatches.push(Dispatch {
            operation,
            expected,
            operand,
            success,
            failure,
        });
    });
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
        dispatch_bool_rmw(
            atomic.as_std_atomic(),
            "and",
            value,
            success,
            |inner, ordering| inner.fetch_and(value, ordering),
        )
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
        dispatch_bool_rmw(
            atomic.as_std_atomic(),
            "or",
            value,
            success,
            |inner, ordering| inner.fetch_or(value, ordering),
        )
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
        dispatch_bool_rmw(
            atomic.as_std_atomic(),
            "xor",
            value,
            success,
            |inner, ordering| inner.fetch_xor(value, ordering),
        )
    }

    /// Atomically flips the value and returns the prior value.
    #[inline]
    pub fn fetch_not(self) -> bool {
        self.fetch_xor(true)
    }

    /// Atomically sets the value to `true` and returns the prior value.
    #[inline]
    pub fn fetch_set(self) -> bool {
        #[cfg(test)]
        {
            let (_, order) = self.parts();
            let (success, _) = order.pair();
            record_dispatch("swap", None, true, success, None);
        }
        self.swap(true)
    }

    /// Atomically sets the value to `false` and returns the prior value.
    #[inline]
    pub fn fetch_clear(self) -> bool {
        #[cfg(test)]
        {
            let (_, order) = self.parts();
            let (success, _) = order.pair();
            record_dispatch("swap", None, false, success, None);
        }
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
        #[cfg(test)]
        {
            let (_, order) = self.parts();
            let (success, failure) = order.pair();
            record_dispatch("compare_exchange", Some(false), new, success, Some(failure));
        }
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
        #[cfg(test)]
        {
            let (_, order) = self.parts();
            let (success, failure) = order.pair();
            record_dispatch("compare_exchange", Some(true), new, success, Some(failure));
        }
        self.compare_exchange(true, new).map(|_| ())
    }
}

/// Default-order boolean operations forwarded to an AcqRel read-modify-write view.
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
    ///
    /// # Parameters
    ///
    /// * `value` - The operand atomically combined with the current value.
    #[inline]
    pub fn fetch_and(&self, value: bool) -> bool {
        self.rmw(RmwOrder::AcqRel).fetch_and(value)
    }

    /// Applies logical OR and returns the previous value.
    ///
    /// # Parameters
    ///
    /// * `value` - The operand atomically combined with the current value.
    #[inline]
    pub fn fetch_or(&self, value: bool) -> bool {
        self.rmw(RmwOrder::AcqRel).fetch_or(value)
    }

    /// Applies logical XOR and returns the previous value.
    ///
    /// # Parameters
    ///
    /// * `value` - The operand atomically combined with the current value.
    #[inline]
    pub fn fetch_xor(&self, value: bool) -> bool {
        self.rmw(RmwOrder::AcqRel).fetch_xor(value)
    }

    /// Sets the value only if it is currently `false`.
    ///
    /// # Parameters
    ///
    /// * `new` - The value to store when the current value is `false`.
    #[inline]
    pub fn set_if_false(&self, new: bool) -> Result<(), bool> {
        self.rmw(RmwOrder::AcqRel).set_if_false(new)
    }

    /// Sets the value only if it is currently `true`.
    ///
    /// # Parameters
    ///
    /// * `new` - The value to store when the current value is `true`.
    #[inline]
    pub fn set_if_true(&self, new: bool) -> Result<(), bool> {
        self.rmw(RmwOrder::AcqRel).set_if_true(new)
    }
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::Ordering;

    use super::DISPATCHES;
    use super::Dispatch;
    use crate::Atomic;
    use crate::atomic::RmwOrder;

    fn take_dispatches() -> Vec<Dispatch> {
        DISPATCHES.with_borrow_mut(std::mem::take)
    }

    #[test]
    fn test_bool_dispatch_records_actual_view_operations_and_order() {
        let atomic = Atomic::new(true);
        assert!(atomic.rmw(RmwOrder::Release).fetch_or(false));
        assert!(atomic.load());
        assert_eq!(
            take_dispatches(),
            [Dispatch {
                operation: "or",
                expected: None,
                operand: false,
                success: Ordering::Release,
                failure: None,
            }]
        );

        assert_eq!(atomic.rmw(RmwOrder::Release).set_if_true(true), Ok(()));
        assert!(atomic.load());
        assert_eq!(
            take_dispatches(),
            [Dispatch {
                operation: "compare_exchange",
                expected: Some(true),
                operand: true,
                success: Ordering::Release,
                failure: Some(Ordering::Relaxed),
            }]
        );

        atomic.store(false);
        assert_eq!(atomic.rmw(RmwOrder::Release).set_if_true(true), Err(false));
        assert!(!atomic.load());
        assert_eq!(
            take_dispatches(),
            [Dispatch {
                operation: "compare_exchange",
                expected: Some(true),
                operand: true,
                success: Ordering::Release,
                failure: Some(Ordering::Relaxed),
            }]
        );
    }
}
