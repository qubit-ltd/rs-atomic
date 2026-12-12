// =============================================================================
//    Copyright (c) 2025 - 2026 Haixing Hu.
//
//    SPDX-License-Identifier: Apache-2.0
//
//    Licensed under the Apache License, Version 2.0.
// =============================================================================

//! Pure integer transitions shared by atomic operations and internal models.

use super::transition_integer::TransitionInteger;

/// Returns the checked sum when it does not exceed `limit`.
///
/// # Type Parameters
///
/// * `T` - An integer type with checked addition.
///
/// # Parameters
///
/// * `x` - The value observed before the transition.
/// * `delta` - The increment to add.
/// * `limit` - The inclusive maximum value allowed after the update.
///
/// # Returns
///
/// The new value when checked addition succeeds and remains within `limit`.
#[inline]
pub(crate) fn add_up_to<T: TransitionInteger>(x: T, delta: T, limit: T) -> Option<T> {
    x.checked_add(delta).filter(|&next| next <= limit)
}

/// Returns the checked difference when it does not fall below `floor`.
///
/// # Type Parameters
///
/// * `T` - An integer type with checked subtraction.
///
/// # Parameters
///
/// * `x` - The value observed before the transition.
/// * `delta` - The decrement to subtract.
/// * `floor` - The inclusive minimum value allowed after the update.
///
/// # Returns
///
/// The new value when checked subtraction succeeds and remains above `floor`.
#[inline]
pub(crate) fn sub_down_to<T: TransitionInteger>(x: T, delta: T, floor: T) -> Option<T> {
    x.checked_sub(delta).filter(|&next| next >= floor)
}
