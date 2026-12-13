// =============================================================================
//    Copyright (c) 2025 - 2026 Haixing Hu.
//
//    SPDX-License-Identifier: Apache-2.0
//
//    Licensed under the Apache License, Version 2.0.
// =============================================================================

//! Integer trait for checked state transitions.

/// Primitive integer operations required to compute checked bounded
/// transitions.
pub(crate) trait TransitionInteger: Copy + PartialOrd {
    /// Adds `delta` if the sum fits in the integer type.
    ///
    /// # Parameters
    ///
    /// * `self` - The value to increase.
    /// * `delta` - The increment to add.
    ///
    /// # Returns
    ///
    /// The checked sum, or `None` if it is outside the integer range.
    fn checked_add(self, delta: Self) -> Option<Self>;
    /// Subtracts `delta` if the difference fits in the integer type.
    ///
    /// # Parameters
    ///
    /// * `self` - The value to decrease.
    /// * `delta` - The decrement to subtract.
    ///
    /// # Returns
    ///
    /// The checked difference, or `None` if it is outside the integer range.
    fn checked_sub(self, delta: Self) -> Option<Self>;
}

macro_rules! impl_transition_integer {
    ($($value_type:ty),+ $(,)?) => {
        $(
            impl TransitionInteger for $value_type {
                #[inline]
                fn checked_add(self, delta: Self) -> Option<Self> {
                    <$value_type>::checked_add(self, delta)
                }

                #[inline]
                fn checked_sub(self, delta: Self) -> Option<Self> {
                    <$value_type>::checked_sub(self, delta)
                }
            }
        )+
    };
}

impl_transition_integer!(i8, i16, i32, i64, i128, isize, u8, u16, u32, u64, u128, usize);
