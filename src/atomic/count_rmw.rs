// =============================================================================
//    Copyright (c) 2025 - 2026 Haixing Hu.
//
//    SPDX-License-Identifier: Apache-2.0
// =============================================================================

//! Restricted read-modify-write views for state counters.

use super::atomic_value::AtomicValue;
use super::rmw::Rmw;

/// A borrowed counter view exposing only checked counter mutations.
#[must_use]
#[derive(Clone, Copy)]
pub struct CountRmw<'a, T: AtomicValue> {
    value: Rmw<'a, T>,
}

impl<'a, T: AtomicValue> CountRmw<'a, T> {
    pub(super) const fn new(value: Rmw<'a, T>) -> Self {
        Self { value }
    }
}

macro_rules! impl_count_rmw {
    ($ty:ty) => {
        impl CountRmw<'_, $ty> {
            /// Increments and returns the committed value, panicking on overflow.
            pub fn inc(self) -> $ty {
                self.try_inc()
                    .unwrap_or_else(|v| panic!("counter overflow at {v}"))
            }
            /// Decrements and returns the committed value, panicking on underflow.
            pub fn dec(self) -> $ty {
                self.try_dec()
                    .unwrap_or_else(|v| panic!("counter underflow at {v}"))
            }
            /// Adds `delta` and returns the committed value, panicking on overflow.
            pub fn add(self, delta: $ty) -> $ty {
                self.try_add(delta)
                    .unwrap_or_else(|v| panic!("counter addition out of range at {v}"))
            }
            /// Subtracts `delta` and returns the committed value, panicking on overflow.
            pub fn sub(self, delta: $ty) -> $ty {
                self.try_sub(delta)
                    .unwrap_or_else(|v| panic!("counter subtraction out of range at {v}"))
            }
            /// Tries to increment and returns the new value or rejected observation.
            pub fn try_inc(self) -> Result<$ty, $ty> {
                self.value.try_inc_and_get()
            }
            /// Tries to decrement and returns the new value or rejected observation.
            pub fn try_dec(self) -> Result<$ty, $ty> {
                self.value.try_dec_and_get()
            }
            /// Tries to add `delta` and returns the new value or rejected observation.
            pub fn try_add(self, delta: $ty) -> Result<$ty, $ty> {
                self.value.try_add_and_get(delta)
            }
            /// Tries to subtract `delta` and returns the new value or rejected observation.
            pub fn try_sub(self, delta: $ty) -> Result<$ty, $ty> {
                self.value.try_sub_and_get(delta)
            }
        }
    };
}

impl_count_rmw!(usize);
impl_count_rmw!(isize);

impl CountRmw<'_, usize> {
    /// Increments if the new value is at most `limit`.
    pub fn try_inc_up_to(self, limit: usize) -> Result<usize, usize> {
        self.try_add_up_to(1, limit)
    }
    /// Decrements if the new value is at least `floor`.
    pub fn try_dec_down_to(self, floor: usize) -> Result<usize, usize> {
        self.try_sub_down_to(1, floor)
    }
    /// Adds `delta` if the new value is at most `limit`.
    pub fn try_add_up_to(self, delta: usize, limit: usize) -> Result<usize, usize> {
        self.value
            .try_fetch_update(|old| old.checked_add(delta).filter(|&new| new <= limit))
            .map(|old| old + delta)
    }
    /// Subtracts `delta` if the new value is at least `floor`.
    pub fn try_sub_down_to(self, delta: usize, floor: usize) -> Result<usize, usize> {
        self.value
            .try_fetch_update(|old| old.checked_sub(delta).filter(|&new| new >= floor))
            .map(|old| old - delta)
    }
}
