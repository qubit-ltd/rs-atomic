// =============================================================================
//    Copyright (c) 2025 - 2026 Haixing Hu.
//
//    SPDX-License-Identifier: Apache-2.0
//
//    Licensed under the Apache License, Version 2.0.
// =============================================================================

//! # Atomic 32-bit Signed Integer
//!
//! Provides an easy-to-use atomic 32-bit signed integer type with sensible
//! default memory orderings.

use std::sync::atomic::AtomicI32 as StdAtomicI32;
use std::sync::atomic::Ordering;

impl_atomic_number!(AtomicI32Backend, StdAtomicI32, i32, "32-bit signed integer");

/// Alias for [`crate::Atomic<i32>`].
pub type AtomicI32 = crate::Atomic<i32>;
