// =============================================================================
//    Copyright (c) 2025 - 2026 Haixing Hu.
//
//    SPDX-License-Identifier: Apache-2.0
//
//    Licensed under the Apache License, Version 2.0.
// =============================================================================

//! Shared generation for Loom atomic containers and ordered views.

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
            /// Reads without synchronization; the caller must guarantee no concurrent access.
            ///
            /// # Safety
            /// No other thread may access this atomic while the returned value is read.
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

        #[must_use = "an ordered view has no effect until an operation is called"]
        pub struct $view<'a> { pub(super) atomic: &'a $atomic, pub(super) order: crate::RmwOrder }

        impl $view<'_> {
            /// Exchanges the value using this view's success ordering.
            pub fn swap(self, value: $value) -> $value { self.atomic.inner.swap(value, self.order.pair().0) }
            /// Performs a strong compare-exchange using this view's ordering pair.
            pub fn compare_exchange(self, expected: $value, new: $value) -> Result<$value, $value> { let (s, f) = self.order.pair(); self.atomic.inner.compare_exchange(expected, new, s, f) }
            /// Performs a weak compare-exchange using this view's ordering pair.
            pub fn compare_exchange_weak(self, expected: $value, new: $value) -> Result<$value, $value> { let (s, f) = self.order.pair(); self.atomic.inner.compare_exchange_weak(expected, new, s, f) }
            /// Applies a total update and returns the old value.
            pub fn fetch_update(self, mut f: impl FnMut($value) -> $value) -> $value { self.try_fetch_update(|v| Some(f(v))).expect("total update always proposes a value") }
            /// Applies a total update and returns the committed new value.
            pub fn update_and_get(self, mut f: impl FnMut($value) -> $value) -> $value { self.try_update_and_get(|v| Some(f(v))).expect("total update always proposes a value") }
            /// Attempts an update and returns the old value or rejected observation.
            pub fn try_fetch_update(self, f: impl FnMut($value) -> Option<$value>) -> Result<$value, $value> { let (s, fail) = self.order.pair(); self.atomic.inner.fetch_update(s, fail, f) }
            /// Attempts an update and returns the committed value or rejected observation.
            pub fn try_update_and_get(self, mut f: impl FnMut($value) -> Option<$value>) -> Result<$value, $value> { self.try_update_with(|old| match f(old) { Some(next) => Ok((next, next)), None => Err(old) }) }
            /// Attempts an update and returns its final associated result.
            pub fn try_update_with<R, E, F>(self, mut f: F) -> Result<R, E> where F: FnMut($value) -> Result<($value, R), E> {
                let (success, failure) = self.order.pair();
                let mut last = None;
                let _ = self.atomic.inner.fetch_update(success, failure, |current| {
                    drop(last.take());
                    match f(current) { Ok((next, result)) => { last = Some(Ok(result)); Some(next) }, Err(error) => { last = Some(Err(error)); None } }
                });
                last.expect("Loom invokes the callback before returning")
            }
        }
    };
}
pub(crate) use common_atomic;

#[cfg(test)]
mod tests {
    use crate::{LoomAtomicUsize, RmwOrder};

    #[test]
    fn update_adapter_returns_committed_associated_result() {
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
