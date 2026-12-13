// =============================================================================
//    Copyright (c) 2025 - 2026 Haixing Hu.
//
//    SPDX-License-Identifier: Apache-2.0
//
//    Licensed under the Apache License, Version 2.0.
// =============================================================================

//! Boolean-specific operations for [`super::Atomic<bool>`].

use super::Atomic;

impl Atomic<bool> {
    /// Sets the value to `true` and returns the previous value.
    #[inline]
    pub fn fetch_set(&self) -> bool {
        self.swap(true)
    }

    /// Sets the value to `false` and returns the previous value.
    #[inline]
    pub fn fetch_clear(&self) -> bool {
        self.swap(false)
    }

    /// Flips the value and returns the previous value.
    #[inline]
    pub fn fetch_not(&self) -> bool {
        self.primitive.fetch_xor(true)
    }

    ///
    /// Applies logical AND and returns the previous value.
    /// # Parameters
    ///
    /// * `value` - The boolean operand combined with the observed value using
    ///   AND.
    #[inline]
    pub fn fetch_and(&self, value: bool) -> bool {
        self.primitive.fetch_and(value)
    }

    ///
    /// Applies logical OR and returns the previous value.
    /// # Parameters
    ///
    /// * `value` - The boolean operand combined with the observed value using
    ///   OR.
    #[inline]
    pub fn fetch_or(&self, value: bool) -> bool {
        self.primitive.fetch_or(value)
    }

    ///
    /// Applies logical XOR and returns the previous value.
    /// # Parameters
    ///
    /// * `value` - The boolean operand combined with the observed value using
    ///   XOR.
    #[inline]
    pub fn fetch_xor(&self, value: bool) -> bool {
        self.primitive.fetch_xor(value)
    }

    ///
    /// Sets the value only if it is currently `false`.
    /// # Parameters
    ///
    /// * `new` - The candidate value to publish when the expected value
    ///   matches.
    #[inline]
    pub fn set_if_false(&self, new: bool) -> Result<(), bool> {
        self.compare_set(false, new)
    }

    ///
    /// Sets the value only if it is currently `true`.
    /// # Parameters
    ///
    /// * `new` - The candidate value to publish when the expected value
    ///   matches.
    #[inline]
    pub fn set_if_true(&self, new: bool) -> Result<(), bool> {
        self.compare_set(true, new)
    }
}
