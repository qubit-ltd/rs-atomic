// =============================================================================
//    Copyright (c) 2025 - 2026 Haixing Hu.
//
//    SPDX-License-Identifier: Apache-2.0
//
//    Licensed under the Apache License, Version 2.0.
// =============================================================================

//! Boolean atomic wrapper and ordered view.

use crate::common::{common_atomic, dispatch_compare_exchange, dispatch_swap};
use crate::{Ordering, RmwOrder};

/// Loom model boolean atomic.
pub struct LoomAtomicBool {
    inner: loom::sync::atomic::AtomicBool,
}
common_atomic!(LoomAtomicBool, AtomicBool, bool, LoomBoolRmw,);

impl LoomAtomicBool {
    /// Atomically ANDs with AcqRel ordering and returns the previous value.
    pub fn fetch_and(&self, value: bool) -> bool {
        self.rmw(RmwOrder::AcqRel).fetch_and(value)
    }

    /// Atomically NANDs with AcqRel ordering and returns the previous value.
    pub fn fetch_nand(&self, value: bool) -> bool {
        self.rmw(RmwOrder::AcqRel).fetch_nand(value)
    }

    /// Atomically ORs with AcqRel ordering and returns the previous value.
    pub fn fetch_or(&self, value: bool) -> bool {
        self.rmw(RmwOrder::AcqRel).fetch_or(value)
    }

    /// Atomically XORs with AcqRel ordering and returns the previous value.
    pub fn fetch_xor(&self, value: bool) -> bool {
        self.rmw(RmwOrder::AcqRel).fetch_xor(value)
    }

    /// Atomically complements with AcqRel ordering and returns the previous value.
    pub fn fetch_not(&self) -> bool {
        self.rmw(RmwOrder::AcqRel).fetch_not()
    }

    /// Atomically sets to true with AcqRel ordering and returns the previous value.
    pub fn fetch_set(&self) -> bool {
        self.rmw(RmwOrder::AcqRel).fetch_set()
    }

    /// Atomically clears to false with AcqRel ordering and returns the previous value.
    pub fn fetch_clear(&self) -> bool {
        self.rmw(RmwOrder::AcqRel).fetch_clear()
    }

    /// Sets the value to `new` only when it is false, using AcqRel ordering.
    pub fn set_if_false(&self, new: bool) -> Result<(), bool> {
        self.rmw(RmwOrder::AcqRel).set_if_false(new)
    }

    /// Sets the value to `new` only when it is true, using AcqRel ordering.
    pub fn set_if_true(&self, new: bool) -> Result<(), bool> {
        self.rmw(RmwOrder::AcqRel).set_if_true(new)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum BoolRmw {
    And,
    Nand,
    Or,
    Xor,
}

fn dispatch_bool_rmw(
    order: RmwOrder,
    operation: BoolRmw,
    value: bool,
    call: impl FnOnce(BoolRmw, bool, Ordering) -> bool,
) -> bool {
    call(operation, value, order.pair().0)
}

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
    /// Atomically ANDs using this view's success ordering.
    pub fn fetch_and(self, value: bool) -> bool {
        dispatch_bool_rmw(self.order, BoolRmw::And, value, |_, value, success| {
            self.atomic.inner.fetch_and(value, success)
        })
    }

    /// Atomically NANDs using this view's success ordering.
    pub fn fetch_nand(self, value: bool) -> bool {
        dispatch_bool_rmw(self.order, BoolRmw::Nand, value, |_, value, success| {
            self.atomic.inner.fetch_nand(value, success)
        })
    }

    /// Atomically ORs using this view's success ordering.
    pub fn fetch_or(self, value: bool) -> bool {
        dispatch_bool_rmw(self.order, BoolRmw::Or, value, |_, value, success| {
            self.atomic.inner.fetch_or(value, success)
        })
    }

    /// Atomically XORs using this view's success ordering.
    pub fn fetch_xor(self, value: bool) -> bool {
        dispatch_bool_rmw(self.order, BoolRmw::Xor, value, |_, value, success| {
            self.atomic.inner.fetch_xor(value, success)
        })
    }

    /// Atomically complements using this view's success ordering.
    pub fn fetch_not(self) -> bool {
        self.fetch_xor(true)
    }

    /// Atomically sets to true using this view's success ordering.
    pub fn fetch_set(self) -> bool {
        dispatch_swap(self.order, |success| self.atomic.inner.swap(true, success))
    }

    /// Atomically clears to false using this view's success ordering.
    pub fn fetch_clear(self) -> bool {
        dispatch_swap(self.order, |success| self.atomic.inner.swap(false, success))
    }

    /// Sets the value to `new` only when it is false.
    pub fn set_if_false(self, new: bool) -> Result<(), bool> {
        dispatch_bool_cas(self.order, false, new, |expected, new, success, failure| {
            self.atomic
                .inner
                .compare_exchange(expected, new, success, failure)
                .map(|_| ())
        })
    }

    /// Sets the value to `new` only when it is true.
    pub fn set_if_true(self, new: bool) -> Result<(), bool> {
        dispatch_bool_cas(self.order, true, new, |expected, new, success, failure| {
            self.atomic
                .inner
                .compare_exchange(expected, new, success, failure)
                .map(|_| ())
        })
    }
}

#[cfg(test)]
mod tests {
    use super::{BoolRmw, dispatch_bool_cas, dispatch_bool_rmw};
    use crate::{Ordering, RmwOrder};

    #[derive(Debug, PartialEq, Eq)]
    enum Call {
        Rmw(BoolRmw, bool, Ordering),
        Cas(bool, bool, Ordering, Ordering),
    }

    #[test]
    fn boolean_operations_dispatch_once_with_expected_orderings() {
        let policies = [
            (RmwOrder::Relaxed, Ordering::Relaxed, Ordering::Relaxed),
            (RmwOrder::Acquire, Ordering::Acquire, Ordering::Acquire),
            (RmwOrder::Release, Ordering::Release, Ordering::Relaxed),
            (RmwOrder::AcqRel, Ordering::AcqRel, Ordering::Acquire),
            (RmwOrder::SeqCst, Ordering::SeqCst, Ordering::SeqCst),
        ];

        for (order, success, failure) in policies {
            let mut calls = Vec::new();
            let result = dispatch_bool_rmw(order, BoolRmw::And, true, |op, value, actual| {
                calls.push(Call::Rmw(op, value, actual));
                false
            });
            assert!(!result);
            assert_eq!(
                calls,
                [Call::Rmw(BoolRmw::And, true, success)],
                "AND must dispatch exactly once"
            );

            calls.clear();
            let result = dispatch_bool_rmw(order, BoolRmw::Nand, false, |op, value, actual| {
                calls.push(Call::Rmw(op, value, actual));
                true
            });
            assert!(result);
            assert_eq!(calls, [Call::Rmw(BoolRmw::Nand, false, success)]);

            calls.clear();
            let result = dispatch_bool_rmw(order, BoolRmw::Or, false, |op, value, actual| {
                calls.push(Call::Rmw(op, value, actual));
                false
            });
            assert!(!result);
            assert_eq!(
                calls,
                [Call::Rmw(BoolRmw::Or, false, success)],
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
