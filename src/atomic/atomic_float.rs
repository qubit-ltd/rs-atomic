// =============================================================================
//    Copyright (c) 2025 - 2026 Haixing Hu.
//
//    SPDX-License-Identifier: Apache-2.0
//
//    Licensed under the Apache License, Version 2.0.
// =============================================================================

//! Public capability marker for floating point scalar values.

use super::atomic_number::AtomicNumber;
use super::atomic_number_ops::AtomicNumberOps;

/// Public capability implemented by the supported floating point values.
pub trait AtomicFloat: AtomicNumber
where
    Self::Primitive: AtomicNumberOps<Value = Self>,
{
    // empty
}

impl AtomicFloat for f32 {}
impl AtomicFloat for f64 {}
