// =============================================================================
//    Copyright (c) 2025 - 2026 Haixing Hu.
//
//    SPDX-License-Identifier: Apache-2.0
//
//    Licensed under the Apache License, Version 2.0.
// =============================================================================

//! Integer bitwise and min/max operations for [`super::Atomic<T>`].

use super::super::atomic_integer_value::AtomicIntegerValue;
use super::Atomic;

impl<T> Atomic<T>
where
    T: AtomicIntegerValue,
{
    /// Applies bitwise AND and returns the previous value.
    #[inline]
    pub fn fetch_and(&self, mask: T) -> T {
        T::fetch_and(&self.primitive, mask)
    }

    /// Applies bitwise OR and returns the previous value.
    #[inline]
    pub fn fetch_or(&self, mask: T) -> T {
        T::fetch_or(&self.primitive, mask)
    }

    /// Applies bitwise XOR and returns the previous value.
    #[inline]
    pub fn fetch_xor(&self, mask: T) -> T {
        T::fetch_xor(&self.primitive, mask)
    }

    /// Flips every bit and returns the previous value.
    #[inline]
    pub fn fetch_not(&self) -> T {
        T::fetch_not(&self.primitive)
    }

    /// Replaces the value with its maximum against `value`, returning the old value.
    #[inline]
    pub fn fetch_max(&self, value: T) -> T {
        T::fetch_max(&self.primitive, value)
    }

    /// Replaces the value with its minimum against `value`, returning the old value.
    #[inline]
    pub fn fetch_min(&self, value: T) -> T {
        T::fetch_min(&self.primitive, value)
    }
}
