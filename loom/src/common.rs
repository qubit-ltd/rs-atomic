// =============================================================================
//    Copyright (c) 2025 - 2026 Haixing Hu.
//
//    SPDX-License-Identifier: Apache-2.0
//
//    Licensed under the Apache License, Version 2.0.
// =============================================================================

//! Shared generation for Loom atomic containers and ordered views.

use crate::Ordering;
use crate::RmwOrder;

/// Passes the success ordering to a native operation without adding retries.
///
/// # Type Parameters
/// - `R`: operation result.
///
/// # Parameters
/// - `order`: RMW ordering policy; only its success ordering is used.
/// - `call`: native operation that receives that success ordering.
///
/// # Returns
/// The value returned by `call`.
pub(crate) fn dispatch_swap<R>(order: RmwOrder, call: impl FnOnce(Ordering) -> R) -> R {
    call(order.pair().0)
}

/// Passes both orderings to a compare-exchange operation.
///
/// # Type Parameters
/// - `R`: operation result.
///
/// # Parameters
/// - `order`: RMW ordering policy.
/// - `call`: native CAS operation that receives success and failure orderings.
///
/// # Returns
/// The value returned by `call`.
pub(crate) fn dispatch_compare_exchange<R>(order: RmwOrder, call: impl FnOnce(Ordering, Ordering) -> R) -> R {
    let (success, failure) = order.pair();
    call(success, failure)
}

/// Passes both orderings to Loom's retrying update operation.
///
/// # Type Parameters
/// - `R`: operation result.
///
/// # Parameters
/// - `order`: RMW ordering policy.
/// - `call`: Loom update operation that receives success and failure orderings.
///
/// # Returns
/// The value returned by `call`.
pub(crate) fn dispatch_update<R>(order: RmwOrder, call: impl FnOnce(Ordering, Ordering) -> R) -> R {
    let (success, failure) = order.pair();
    call(success, failure)
}

/// Generates the common accessors and update methods for one Loom atomic type.
macro_rules! common_atomic {
    ($atomic:ident, $loom_atomic:ident, $value:ty, $view:ident, $($with_mut:item)*) => {
        impl $atomic {
            /// Creates an atomic value inside an active Loom model.
            pub fn new(value: $value) -> Self { Self { inner: loom::sync::atomic::$loom_atomic::new(value) } }
            /// Consumes the wrapper and returns its stored value.
            pub fn into_inner(self) -> $value { self.inner.into_inner() }
            /// Borrows the underlying Loom atomic for native operations.
            pub fn as_loom_atomic(&self) -> &loom::sync::atomic::$loom_atomic { &self.inner }
            /// Reads without synchronization through the wrapped Loom backend.
            ///
            /// # Safety
            /// No other thread may access this atomic during the read, and all
            /// accesses to it must obey Rust's synchronization requirements. A
            /// prior unsynchronized access can invalidate this read even when the
            /// accesses are separated by scheduling; separation alone does not
            /// establish a happens-before relationship.
            pub unsafe fn unsync_load(&self) -> $value { unsafe { self.inner.unsync_load() } }
            /// Loads using Acquire ordering.
            pub fn load(&self) -> $value { self.inner.load(crate::Ordering::Acquire) }
            /// Loads using Relaxed ordering.
            pub fn load_relaxed(&self) -> $value { self.inner.load(crate::Ordering::Relaxed) }
            /// Loads using SeqCst ordering.
            pub fn load_seq_cst(&self) -> $value { self.inner.load(crate::Ordering::SeqCst) }
            /// Stores using Release ordering.
            pub fn store(&self, value: $value) { self.inner.store(value, crate::Ordering::Release) }
            /// Stores using Relaxed ordering.
            pub fn store_relaxed(&self, value: $value) { self.inner.store(value, crate::Ordering::Relaxed) }
            /// Stores using SeqCst ordering.
            pub fn store_seq_cst(&self, value: $value) { self.inner.store(value, crate::Ordering::SeqCst) }
            /// Creates an ordered read-modify-write view.
            pub fn rmw(&self, order: crate::RmwOrder) -> $view<'_> { $view { atomic: self, order } }
            /// Creates a Relaxed read-modify-write view.
            pub fn relaxed(&self) -> $view<'_> { self.rmw(crate::RmwOrder::Relaxed) }
            /// Creates a SeqCst read-modify-write view.
            pub fn seq_cst(&self) -> $view<'_> { self.rmw(crate::RmwOrder::SeqCst) }
            $($with_mut)*
            /// Exchanges the value with AcqRel ordering and returns the old value.
            pub fn swap(&self, value: $value) -> $value { self.rmw(crate::RmwOrder::AcqRel).swap(value) }
            /// Performs a strong AcqRel compare-exchange.
            pub fn compare_exchange(&self, expected: $value, new: $value) -> Result<$value, $value> { self.rmw(crate::RmwOrder::AcqRel).compare_exchange(expected, new) }
            /// Performs a weak AcqRel compare-exchange.
            pub fn compare_exchange_weak(&self, expected: $value, new: $value) -> Result<$value, $value> { self.rmw(crate::RmwOrder::AcqRel).compare_exchange_weak(expected, new) }
            /// Applies a total update and returns the value observed before commit.
            pub fn fetch_update(&self, f: impl FnMut($value) -> $value) -> $value { self.rmw(crate::RmwOrder::AcqRel).fetch_update(f) }
            /// Applies an update and returns the committed value.
            pub fn update_and_get(&self, f: impl FnMut($value) -> $value) -> $value { self.rmw(crate::RmwOrder::AcqRel).update_and_get(f) }
            /// Attempts an update, returning the old value or the rejected observation.
            pub fn try_fetch_update(&self, f: impl FnMut($value) -> Option<$value>) -> Result<$value, $value> { self.rmw(crate::RmwOrder::AcqRel).try_fetch_update(f) }
            /// Attempts an update and returns the new value or rejected observation.
            pub fn try_update_and_get(&self, f: impl FnMut($value) -> Option<$value>) -> Result<$value, $value> { self.rmw(crate::RmwOrder::AcqRel).try_update_and_get(f) }
            /// Runs an update that returns a value alongside the proposed new atomic value.
            pub fn try_update_with<R, E, F>(&self, f: F) -> Result<R, E> where F: FnMut($value) -> Result<($value, R), E> { self.rmw(crate::RmwOrder::AcqRel).try_update_with(f) }
        }

        #[doc = concat!(
            "An ordered read-modify-write view for `",
            stringify!($value),
            "` Loom atomics. Obtain a view from a container's `rmw`, `relaxed`, or `seq_cst` method.\n\n",
            "# Type Parameters\n",
            "- `'a`: lifetime of the borrowed atomic container.\n\n",
            "# Examples\n",
            "```\n",
            "use qubit_atomic_loom::{",
            stringify!($atomic),
            ", RmwOrder};\n\n",
            "loom::model(|| {\n",
            "    let value = ",
            stringify!($atomic),
            "::new(Default::default());\n",
            "    assert_eq!(value.rmw(RmwOrder::AcqRel).swap(Default::default()), Default::default());\n",
            "});\n",
            "```"
        )]
        #[must_use = "an ordered view has no effect until an operation is called"]
        pub struct $view<'a> { pub(super) atomic: &'a $atomic, pub(super) order: crate::RmwOrder }

        impl $view<'_> {
            /// Exchanges the value using this view's success ordering.
            pub fn swap(self, value: $value) -> $value { crate::common::dispatch_swap(self.order, |success| self.atomic.inner.swap(value, success)) }
            /// Performs a strong compare-exchange using this view's ordering pair.
            pub fn compare_exchange(self, expected: $value, new: $value) -> Result<$value, $value> { crate::common::dispatch_compare_exchange(self.order, |success, failure| self.atomic.inner.compare_exchange(expected, new, success, failure)) }
            /// Performs a weak compare-exchange using this view's ordering pair.
            pub fn compare_exchange_weak(self, expected: $value, new: $value) -> Result<$value, $value> { crate::common::dispatch_compare_exchange(self.order, |success, failure| self.atomic.inner.compare_exchange_weak(expected, new, success, failure)) }
            /// Applies a total update and returns the old value.
            pub fn fetch_update(self, mut f: impl FnMut($value) -> $value) -> $value { self.try_fetch_update(|v| Some(f(v))).expect("total update always proposes a value") }
            /// Applies a total update and returns the committed new value.
            pub fn update_and_get(self, mut f: impl FnMut($value) -> $value) -> $value { self.try_update_and_get(|v| Some(f(v))).expect("total update always proposes a value") }
            /// Attempts an update and returns the old value or rejected observation.
            pub fn try_fetch_update(self, f: impl FnMut($value) -> Option<$value>) -> Result<$value, $value> { crate::common::dispatch_update(self.order, |success, failure| self.atomic.inner.fetch_update(success, failure, f)) }
            /// Attempts an update and returns the committed value or rejected observation.
            pub fn try_update_and_get(self, mut f: impl FnMut($value) -> Option<$value>) -> Result<$value, $value> { self.try_update_with(|old| match f(old) { Some(next) => Ok((next, next)), None => Err(old) }) }
            /// Attempts an update and returns its final associated result.
            pub fn try_update_with<R, E, F>(self, mut f: F) -> Result<R, E> where F: FnMut($value) -> Result<($value, R), E> {
                let mut last = None;
                let _ = crate::common::dispatch_update(self.order, |success, failure| self.atomic.inner.fetch_update(success, failure, |current| {
                    drop(last.take());
                    match f(current) { Ok((next, result)) => { last = Some(Ok(result)); Some(next) }, Err(error) => { last = Some(Err(error)); None } }
                }));
                last.expect("Loom invokes the callback before returning")
            }
        }
    };
}
pub(crate) use common_atomic;

#[cfg(test)]
mod tests {
    use crate::LoomAtomicUsize;
    use crate::Ordering;
    use crate::RmwOrder;

    #[derive(Debug, PartialEq)]
    enum DispatchCall {
        Swap(Ordering),
        CompareExchange(Ordering, Ordering),
        CompareExchangeWeak(Ordering, Ordering),
        Update(Ordering, Ordering),
    }

    #[test]
    fn test_shared_dispatch_helpers_forward_all_five_order_pairs() {
        let policies = [
            (RmwOrder::Relaxed, (Ordering::Relaxed, Ordering::Relaxed)),
            (RmwOrder::Acquire, (Ordering::Acquire, Ordering::Acquire)),
            (RmwOrder::Release, (Ordering::Release, Ordering::Relaxed)),
            (RmwOrder::AcqRel, (Ordering::AcqRel, Ordering::Acquire)),
            (RmwOrder::SeqCst, (Ordering::SeqCst, Ordering::SeqCst)),
        ];

        for (order, (success, failure)) in policies {
            let mut calls = Vec::new();
            let swapped = super::dispatch_swap(order, |actual_success| {
                calls.push(DispatchCall::Swap(actual_success));
                actual_success
            });
            assert_eq!(swapped, success);

            let strong = super::dispatch_compare_exchange(order, |actual_success, actual_failure| {
                calls.push(DispatchCall::CompareExchange(actual_success, actual_failure));
                // Equal expected and new values still dispatch a successful
                // CAS.
                Ok::<_, usize>(7)
            });
            assert_eq!(strong, Ok(7));

            let weak = super::dispatch_compare_exchange(order, |actual_success, actual_failure| {
                calls.push(DispatchCall::CompareExchangeWeak(actual_success, actual_failure));
                // A mismatched expected value preserves the observed value.
                Err::<usize, _>(9)
            });
            assert_eq!(weak, Err(9));

            for update in [Some(4), None] {
                let result = super::dispatch_update(order, |actual_success, actual_failure| {
                    calls.push(DispatchCall::Update(actual_success, actual_failure));
                    update
                });
                assert_eq!(result, update);
            }

            assert_eq!(
                calls,
                [
                    DispatchCall::Swap(success),
                    DispatchCall::CompareExchange(success, failure),
                    DispatchCall::CompareExchangeWeak(success, failure),
                    DispatchCall::Update(success, failure),
                    DispatchCall::Update(success, failure),
                ]
            );
        }
    }

    #[test]
    fn test_update_adapter_returns_committed_associated_result() {
        loom::model(|| {
            let value = LoomAtomicUsize::new(4);
            let result = value
                .rmw(RmwOrder::Release)
                .try_update_with(|current| Ok::<_, ()>((current + 1, current * 2)));
            assert_eq!(result, Ok(8));
            assert_eq!(value.load(), 5);
        });
    }
}
