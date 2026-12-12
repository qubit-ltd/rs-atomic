// =============================================================================
//    Copyright (c) 2025 - 2026 Haixing Hu.
//
//    SPDX-License-Identifier: Apache-2.0
//
//    Licensed under the Apache License, Version 2.0.
// =============================================================================

//! Checked, saturating, and bounded integer operations.

use super::super::rmw::Rmw;
use super::Atomic;

macro_rules! impl_checked_integer_ops {
    ($($value_type:ty),+ $(,)?) => {
        $(
            impl Atomic<$value_type> {
                /// Adds `delta` if the result is representable and returns the old value.
                #[inline]
                pub fn try_fetch_add(&self, delta: $value_type) -> Result<$value_type, $value_type> {
                    self.try_fetch_update(|x| x.checked_add(delta))
                }

                /// Subtracts `delta` if the result is representable and returns the old value.
                #[inline]
                pub fn try_fetch_sub(&self, delta: $value_type) -> Result<$value_type, $value_type> {
                    self.try_fetch_update(|x| x.checked_sub(delta))
                }

                /// Increments if representable and returns the old value.
                #[inline]
                pub fn try_fetch_inc(&self) -> Result<$value_type, $value_type> {
                    self.try_fetch_add(1)
                }

                /// Decrements if representable and returns the old value.
                #[inline]
                pub fn try_fetch_dec(&self) -> Result<$value_type, $value_type> {
                    self.try_fetch_sub(1)
                }

                /// Adds `delta` if representable and returns the committed value.
                #[inline]
                pub fn try_add_and_get(&self, delta: $value_type) -> Result<$value_type, $value_type> {
                    self.try_update_and_get(|x| x.checked_add(delta))
                }

                /// Subtracts `delta` if representable and returns the committed value.
                #[inline]
                pub fn try_sub_and_get(&self, delta: $value_type) -> Result<$value_type, $value_type> {
                    self.try_update_and_get(|x| x.checked_sub(delta))
                }

                /// Increments if representable and returns the committed value.
                #[inline]
                pub fn try_inc_and_get(&self) -> Result<$value_type, $value_type> {
                    self.try_add_and_get(1)
                }

                /// Decrements if representable and returns the committed value.
                #[inline]
                pub fn try_dec_and_get(&self) -> Result<$value_type, $value_type> {
                    self.try_sub_and_get(1)
                }

                /// Adds with saturation and returns the old value.
                #[inline]
                pub fn fetch_saturating_add(&self, delta: $value_type) -> $value_type {
                    self.try_fetch_update(|x| Some(x.saturating_add(delta)))
                        .unwrap_or_else(|old| old)
                }

                /// Subtracts with saturation and returns the old value.
                #[inline]
                pub fn fetch_saturating_sub(&self, delta: $value_type) -> $value_type {
                    self.try_fetch_update(|x| Some(x.saturating_sub(delta)))
                        .unwrap_or_else(|old| old)
                }
            }

            impl<'a> Rmw<'a, $value_type> {
                /// Adds `delta` if representable and returns the old value.
                #[inline]
                pub fn try_fetch_add(self, delta: $value_type) -> Result<$value_type, $value_type> {
                    self.try_fetch_update(|x| x.checked_add(delta))
                }

                /// Subtracts `delta` if representable and returns the old value.
                #[inline]
                pub fn try_fetch_sub(self, delta: $value_type) -> Result<$value_type, $value_type> {
                    self.try_fetch_update(|x| x.checked_sub(delta))
                }

                /// Increments if representable and returns the old value.
                #[inline]
                pub fn try_fetch_inc(self) -> Result<$value_type, $value_type> {
                    self.try_fetch_add(1)
                }

                /// Decrements if representable and returns the old value.
                #[inline]
                pub fn try_fetch_dec(self) -> Result<$value_type, $value_type> {
                    self.try_fetch_sub(1)
                }

                /// Adds `delta` if representable and returns the committed value.
                #[inline]
                pub fn try_add_and_get(self, delta: $value_type) -> Result<$value_type, $value_type> {
                    self.try_update_and_get(|x| x.checked_add(delta))
                }

                /// Subtracts `delta` if representable and returns the committed value.
                #[inline]
                pub fn try_sub_and_get(self, delta: $value_type) -> Result<$value_type, $value_type> {
                    self.try_update_and_get(|x| x.checked_sub(delta))
                }

                /// Increments if representable and returns the committed value.
                #[inline]
                pub fn try_inc_and_get(self) -> Result<$value_type, $value_type> {
                    self.try_add_and_get(1)
                }

                /// Decrements if representable and returns the committed value.
                #[inline]
                pub fn try_dec_and_get(self) -> Result<$value_type, $value_type> {
                    self.try_sub_and_get(1)
                }

                /// Adds with saturation and returns the old value.
                #[inline]
                pub fn fetch_saturating_add(self, delta: $value_type) -> $value_type {
                    self.try_fetch_update(|x| Some(x.saturating_add(delta)))
                        .unwrap_or_else(|old| old)
                }

                /// Subtracts with saturation and returns the old value.
                #[inline]
                pub fn fetch_saturating_sub(self, delta: $value_type) -> $value_type {
                    self.try_fetch_update(|x| Some(x.saturating_sub(delta)))
                        .unwrap_or_else(|old| old)
                }
            }
        )+
    };
}

impl_checked_integer_ops!(i8, i16, i32, i64, i128, isize, u8, u16, u32, u64, u128, usize);

macro_rules! impl_bounded_unsigned_ops {
    ($($value_type:ty),+ $(,)?) => {
        $(
            impl Atomic<$value_type> {
                /// Increments when the result does not exceed `limit`.
                #[inline]
                pub fn try_fetch_inc_up_to(&self, limit: $value_type) -> Result<$value_type, $value_type> {
                    self.try_fetch_add_up_to(1, limit)
                }

                /// Decrements when the result does not fall below `floor`.
                #[inline]
                pub fn try_fetch_dec_down_to(&self, floor: $value_type) -> Result<$value_type, $value_type> {
                    self.try_fetch_sub_down_to(1, floor)
                }

                /// Adds only when the checked result is at most `limit`.
                #[inline]
                pub fn try_fetch_add_up_to(&self, delta: $value_type, limit: $value_type) -> Result<$value_type, $value_type> {
                    self.try_fetch_update(|x| super::super::transition::add_up_to(x, delta, limit))
                }

                /// Subtracts only when the checked result is at least `floor`.
                #[inline]
                pub fn try_fetch_sub_down_to(&self, delta: $value_type, floor: $value_type) -> Result<$value_type, $value_type> {
                    self.try_fetch_update(|x| super::super::transition::sub_down_to(x, delta, floor))
                }
            }

            impl<'a> Rmw<'a, $value_type> {
                /// Increments when the result does not exceed `limit`.
                #[inline]
                pub fn try_fetch_inc_up_to(self, limit: $value_type) -> Result<$value_type, $value_type> {
                    self.try_fetch_add_up_to(1, limit)
                }

                /// Decrements when the result does not fall below `floor`.
                #[inline]
                pub fn try_fetch_dec_down_to(self, floor: $value_type) -> Result<$value_type, $value_type> {
                    self.try_fetch_sub_down_to(1, floor)
                }

                /// Adds only when the checked result is at most `limit`.
                #[inline]
                pub fn try_fetch_add_up_to(self, delta: $value_type, limit: $value_type) -> Result<$value_type, $value_type> {
                    self.try_fetch_update(|x| super::super::transition::add_up_to(x, delta, limit))
                }

                /// Subtracts only when the checked result is at least `floor`.
                #[inline]
                pub fn try_fetch_sub_down_to(self, delta: $value_type, floor: $value_type) -> Result<$value_type, $value_type> {
                    self.try_fetch_update(|x| super::super::transition::sub_down_to(x, delta, floor))
                }
            }
        )+
    };
}

impl_bounded_unsigned_ops!(u8, u16, u32, u64, u128, usize);

macro_rules! impl_bounded_signed_ops {
    ($($value_type:ty),+ $(,)?) => {
        $(
            impl Atomic<$value_type> {
                /// Increments when the result does not exceed `limit`.
                #[inline]
                pub fn try_fetch_inc_up_to(&self, limit: $value_type) -> Result<$value_type, $value_type> {
                    self.try_fetch_update(|x| x.checked_add(1).filter(|&next| next <= limit))
                }

                /// Decrements when the result does not fall below `floor`.
                #[inline]
                pub fn try_fetch_dec_down_to(&self, floor: $value_type) -> Result<$value_type, $value_type> {
                    self.try_fetch_update(|x| x.checked_sub(1).filter(|&next| next >= floor))
                }
            }

            impl<'a> Rmw<'a, $value_type> {
                /// Increments when the result does not exceed `limit`.
                #[inline]
                pub fn try_fetch_inc_up_to(self, limit: $value_type) -> Result<$value_type, $value_type> {
                    self.try_fetch_update(|x| x.checked_add(1).filter(|&next| next <= limit))
                }

                /// Decrements when the result does not fall below `floor`.
                #[inline]
                pub fn try_fetch_dec_down_to(self, floor: $value_type) -> Result<$value_type, $value_type> {
                    self.try_fetch_update(|x| x.checked_sub(1).filter(|&next| next >= floor))
                }
            }
        )+
    };
}

impl_bounded_signed_ops!(i8, i16, i32, i64, i128, isize);
