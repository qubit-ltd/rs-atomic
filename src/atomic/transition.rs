// =============================================================================
//    Copyright (c) 2025 - 2026 Haixing Hu.
//
//    SPDX-License-Identifier: Apache-2.0
//
//    Licensed under the Apache License, Version 2.0.
// =============================================================================

//! Pure integer transitions shared by atomic operations and internal models.

pub(crate) trait TransitionInteger: Copy + PartialOrd {
    fn checked_add(self, delta: Self) -> Option<Self>;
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

/// Returns the checked sum when it does not exceed `limit`.
#[inline]
pub(crate) fn add_up_to<T: TransitionInteger>(x: T, delta: T, limit: T) -> Option<T> {
    x.checked_add(delta).filter(|&next| next <= limit)
}

/// Returns the checked difference when it does not fall below `floor`.
#[inline]
pub(crate) fn sub_down_to<T: TransitionInteger>(x: T, delta: T, floor: T) -> Option<T> {
    x.checked_sub(delta).filter(|&next| next >= floor)
}
