// =============================================================================
//    Copyright (c) 2025 - 2026 Haixing Hu.
//
//    SPDX-License-Identifier: Apache-2.0
//
//    Licensed under the Apache License, Version 2.0.
// =============================================================================

//! # Atomic 64-bit Unsigned Integer
//!
//! Provides an easy-to-use atomic 64-bit unsigned integer type with sensible
//! default memory orderings.

use std::sync::atomic::AtomicU64 as StdAtomicU64;
use std::sync::atomic::Ordering;

impl_atomic_number!(AtomicU64Backend, StdAtomicU64, u64, "64-bit unsigned integer");

/// Alias for [`crate::Atomic<u64>`].
pub type AtomicU64 = crate::Atomic<u64>;
