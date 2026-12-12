// =============================================================================
//    Copyright (c) 2025 - 2026 Haixing Hu.
//
//    SPDX-License-Identifier: Apache-2.0
//
//    Licensed under the Apache License, Version 2.0.
// =============================================================================

//! Public capability marker for supported unsigned integer scalar values.

use super::atomic_integer::AtomicInteger;
use super::atomic_number_ops::AtomicNumberOps;

/// Public capability implemented by supported unsigned integer values.
pub trait AtomicUnsignedInteger: AtomicInteger
where
    Self::Primitive: AtomicNumberOps<Value = Self>,
{
    // empty
}

impl AtomicUnsignedInteger for u8 {}
impl AtomicUnsignedInteger for u16 {}
impl AtomicUnsignedInteger for u32 {}
impl AtomicUnsignedInteger for u64 {}
impl AtomicUnsignedInteger for u128 {}
impl AtomicUnsignedInteger for usize {}
