// =============================================================================
//    Copyright (c) 2025 - 2026 Haixing Hu.
//
//    SPDX-License-Identifier: Apache-2.0
//
//    Licensed under the Apache License, Version 2.0.
// =============================================================================

//! Ordered read-modify-write operations for boolean atomics.

use crate::common::{dispatch_compare_exchange, dispatch_swap};
use crate::{Ordering, RmwOrder};

/// A borrowed boolean atomic view with an explicit read-modify-write ordering.
///
/// Create a view with [`LoomAtomicBool::rmw`](super::LoomAtomicBool::rmw).
///
/// # Examples
///
/// ```
/// use qubit_atomic_loom::{LoomAtomicBool, RmwOrder};
///
/// loom::model(|| {
///     let flag = LoomAtomicBool::new(false);
///     let old = flag.rmw(RmwOrder::Release).fetch_or(true);
///     assert!(!old);
/// });
/// ```
#[must_use = "an ordered view has no effect until an operation is called"]
pub struct LoomBoolRmw<'a> {
    /// Container that owns the atomic value.
    pub(super) atomic: &'a super::LoomAtomicBool,
    /// Ordering policy used by operations on this view.
    pub(super) order: RmwOrder,
}

/// Dispatches one boolean read-modify-write operation with the view's success ordering.
///
/// # Parameters
///
/// * `order` - Ordering policy for the operation.
/// * `operation` - Name of the operation, retained for the recorder test.
/// * `value` - Operand for the operation.
/// * `call` - Function that performs the operation with the selected ordering.
///
/// # Returns
///
/// The value returned by the dispatched operation.
fn dispatch_bool_rmw(
    order: RmwOrder,
    operation: &'static str,
    value: bool,
    call: impl FnOnce(&'static str, bool, Ordering) -> bool,
) -> bool {
    call(operation, value, order.pair().0)
}

/// Dispatches one conditional update with the view's compare-exchange order pair.
///
/// # Parameters
///
/// * `order` - Ordering policy for the operation.
/// * `expected` - Value required for the compare-exchange to succeed.
/// * `new` - Value to store on success.
/// * `call` - Function that performs the compare-exchange.
///
/// # Returns
///
/// The result returned by the dispatched operation.
fn dispatch_bool_cas(
    order: RmwOrder,
    expected: bool,
    new: bool,
    call: impl FnOnce(bool, bool, Ordering, Ordering) -> Result<(), bool>,
) -> Result<(), bool> {
    dispatch_compare_exchange(order, |success, failure| {
        call(expected, new, success, failure)
    })
}

impl LoomBoolRmw<'_> {
    /// Atomically exchanges the value using this view's success ordering.
    ///
    /// # Parameters
    ///
    /// * `value` - New value.
    pub fn swap(self, value: bool) -> bool {
        dispatch_swap(self.order, |success| self.atomic.inner.swap(value, success))
    }

    /// Atomically compares and exchanges using this view's ordering pair.
    ///
    /// # Parameters
    ///
    /// * `expected` - Value to compare against.
    /// * `new` - Value to store when the comparison succeeds.
    pub fn compare_exchange(self, expected: bool, new: bool) -> Result<bool, bool> {
        dispatch_compare_exchange(self.order, |success, failure| {
            self.atomic
                .inner
                .compare_exchange(expected, new, success, failure)
        })
    }

    /// Atomically performs a weak compare-exchange using this view's ordering pair.
    ///
    /// # Parameters
    ///
    /// * `expected` - Value to compare against.
    /// * `new` - Value to store when the comparison succeeds.
    pub fn compare_exchange_weak(self, expected: bool, new: bool) -> Result<bool, bool> {
        dispatch_compare_exchange(self.order, |success, failure| {
            self.atomic
                .inner
                .compare_exchange_weak(expected, new, success, failure)
        })
    }

    /// Atomically ANDs using this view's success ordering and returns the old value.
    ///
    /// # Parameters
    ///
    /// * `value` - Operand for the AND operation.
    pub fn fetch_and(self, value: bool) -> bool {
        dispatch_bool_rmw(self.order, "and", value, |_, value, success| {
            self.atomic.inner.fetch_and(value, success)
        })
    }

    /// Atomically NANDs using this view's success ordering and returns the old value.
    ///
    /// # Parameters
    ///
    /// * `value` - Operand for the NAND operation.
    pub fn fetch_nand(self, value: bool) -> bool {
        dispatch_bool_rmw(self.order, "nand", value, |_, value, success| {
            self.atomic.inner.fetch_nand(value, success)
        })
    }

    /// Atomically ORs using this view's success ordering and returns the old value.
    ///
    /// # Parameters
    ///
    /// * `value` - Operand for the OR operation.
    pub fn fetch_or(self, value: bool) -> bool {
        dispatch_bool_rmw(self.order, "or", value, |_, value, success| {
            self.atomic.inner.fetch_or(value, success)
        })
    }

    /// Atomically XORs using this view's success ordering and returns the old value.
    ///
    /// # Parameters
    ///
    /// * `value` - Operand for the XOR operation.
    pub fn fetch_xor(self, value: bool) -> bool {
        dispatch_bool_rmw(self.order, "xor", value, |_, value, success| {
            self.atomic.inner.fetch_xor(value, success)
        })
    }

    /// Atomically complements using this view's success ordering.
    pub fn fetch_not(self) -> bool {
        self.fetch_xor(true)
    }

    /// Atomically sets the value to true using this view's success ordering.
    pub fn fetch_set(self) -> bool {
        dispatch_swap(self.order, |success| self.atomic.inner.swap(true, success))
    }

    /// Atomically clears the value to false using this view's success ordering.
    pub fn fetch_clear(self) -> bool {
        dispatch_swap(self.order, |success| self.atomic.inner.swap(false, success))
    }

    /// Sets to `new` only when the current value is false.
    ///
    /// # Parameters
    ///
    /// * `new` - Value to store when the current value is false.
    pub fn set_if_false(self, new: bool) -> Result<(), bool> {
        dispatch_bool_cas(self.order, false, new, |expected, new, success, failure| {
            self.atomic
                .inner
                .compare_exchange(expected, new, success, failure)
                .map(|_| ())
        })
    }

    /// Sets to `new` only when the current value is true.
    ///
    /// # Parameters
    ///
    /// * `new` - Value to store when the current value is true.
    pub fn set_if_true(self, new: bool) -> Result<(), bool> {
        dispatch_bool_cas(self.order, true, new, |expected, new, success, failure| {
            self.atomic
                .inner
                .compare_exchange(expected, new, success, failure)
                .map(|_| ())
        })
    }

    /// Applies a total update and returns the old value.
    ///
    /// # Parameters
    ///
    /// * `f` - Function that computes a replacement value.
    pub fn fetch_update(self, mut f: impl FnMut(bool) -> bool) -> bool {
        self.try_fetch_update(|value| Some(f(value)))
            .expect("total update always proposes a value")
    }

    /// Applies a total update and returns the committed new value.
    ///
    /// # Parameters
    ///
    /// * `f` - Function that computes a replacement value.
    pub fn update_and_get(self, mut f: impl FnMut(bool) -> bool) -> bool {
        self.try_update_and_get(|value| Some(f(value)))
            .expect("total update always proposes a value")
    }

    /// Attempts an update and returns the old value or rejected observation.
    ///
    /// # Parameters
    ///
    /// * `f` - Function returning a replacement value, or `None` to reject it.
    pub fn try_fetch_update(self, f: impl FnMut(bool) -> Option<bool>) -> Result<bool, bool> {
        let (success, failure) = self.order.pair();
        self.atomic.inner.fetch_update(success, failure, f)
    }

    /// Attempts an update and returns the committed value or rejected observation.
    ///
    /// # Parameters
    ///
    /// * `f` - Function returning a replacement value, or `None` to reject it.
    pub fn try_update_and_get(self, mut f: impl FnMut(bool) -> Option<bool>) -> Result<bool, bool> {
        self.try_update_with(|old| match f(old) {
            Some(new) => Ok((new, new)),
            None => Err(old),
        })
    }

    /// Attempts an update and returns its associated result.
    ///
    /// # Type Parameters
    ///
    /// * `R` - Type of the result associated with the committed update.
    /// * `E` - Error returned when the update is rejected.
    /// * `F` - Callback type used to propose an update.
    ///
    /// # Parameters
    ///
    /// * `f` - Function returning a replacement and result, or an error to reject it.
    pub fn try_update_with<R, E, F>(self, mut f: F) -> Result<R, E>
    where
        F: FnMut(bool) -> Result<(bool, R), E>,
    {
        let (success, failure) = self.order.pair();
        let mut last = None;
        let _ = self.atomic.inner.fetch_update(success, failure, |current| {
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
        last.expect("Loom invokes the callback before returning")
    }
}

#[cfg(test)]
mod tests {
    use super::{dispatch_bool_cas, dispatch_bool_rmw};
    use crate::{Ordering, RmwOrder};

    #[derive(Debug, PartialEq, Eq)]
    enum Call {
        Rmw(&'static str, bool, Ordering),
        Cas(bool, bool, Ordering, Ordering),
    }

    #[test]
    fn test_boolean_operations_dispatch_once_with_expected_orderings() {
        let policies = [
            (RmwOrder::Relaxed, Ordering::Relaxed, Ordering::Relaxed),
            (RmwOrder::Acquire, Ordering::Acquire, Ordering::Acquire),
            (RmwOrder::Release, Ordering::Release, Ordering::Relaxed),
            (RmwOrder::AcqRel, Ordering::AcqRel, Ordering::Acquire),
            (RmwOrder::SeqCst, Ordering::SeqCst, Ordering::SeqCst),
        ];

        for (order, success, failure) in policies {
            let mut calls = Vec::new();
            let result = dispatch_bool_rmw(order, "and", true, |op, value, actual| {
                calls.push(Call::Rmw(op, value, actual));
                false
            });
            assert!(!result);
            assert_eq!(
                calls,
                [Call::Rmw("and", true, success)],
                "AND must dispatch exactly once"
            );

            calls.clear();
            let result = dispatch_bool_rmw(order, "nand", false, |op, value, actual| {
                calls.push(Call::Rmw(op, value, actual));
                true
            });
            assert!(result);
            assert_eq!(calls, [Call::Rmw("nand", false, success)]);

            calls.clear();
            let result = dispatch_bool_rmw(order, "or", false, |op, value, actual| {
                calls.push(Call::Rmw(op, value, actual));
                false
            });
            assert!(!result);
            assert_eq!(
                calls,
                [Call::Rmw("or", false, success)],
                "same-value OR must still dispatch exactly once"
            );

            calls.clear();
            let result = dispatch_bool_cas(
                order,
                true,
                true,
                |expected, new, actual_success, actual_failure| {
                    calls.push(Call::Cas(expected, new, actual_success, actual_failure));
                    Ok(())
                },
            );
            assert_eq!(result, Ok(()));
            assert_eq!(
                calls,
                [Call::Cas(true, true, success, failure)],
                "same-value CAS must still dispatch exactly once"
            );

            calls.clear();
            let result = dispatch_bool_cas(
                order,
                true,
                false,
                |expected, new, actual_success, actual_failure| {
                    calls.push(Call::Cas(expected, new, actual_success, actual_failure));
                    Err(false)
                },
            );
            assert_eq!(result, Err(false));
            assert_eq!(calls, [Call::Cas(true, false, success, failure)]);
        }
    }
}
