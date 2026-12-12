// =============================================================================
//    Copyright (c) 2025 - 2026 Haixing Hu.
//
//    SPDX-License-Identifier: Apache-2.0
//
//    Licensed under the Apache License, Version 2.0.
// =============================================================================

//! Public capability marker for supported integer scalar values.

use super::atomic_integer_value::AtomicIntegerValue;
use super::atomic_number::AtomicNumber;
use super::atomic_number_ops::AtomicNumberOps;

/// Public capability implemented by supported integer scalar values.
pub trait AtomicInteger: AtomicNumber
where
    Self: AtomicIntegerValue,
    Self::Primitive: AtomicNumberOps<Value = Self>,
{
    // empty
}

impl<T> AtomicInteger for T
where
    T: AtomicIntegerValue + AtomicNumber,
    T::Primitive: AtomicNumberOps<Value = T>,
{
}
