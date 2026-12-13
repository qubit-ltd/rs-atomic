// =============================================================================
//    Copyright (c) 2025 - 2026 Haixing Hu.
//
//    SPDX-License-Identifier: Apache-2.0
//
//    Licensed under the Apache License, Version 2.0.
// =============================================================================

//! # Atomic Pointer-Sized Signed Integer
//!
//! Provides an easy-to-use atomic pointer-sized signed integer type with
//! sensible default memory orderings.

use std::sync::atomic::AtomicIsize as StdAtomicIsize;
use std::sync::atomic::Ordering;

impl_atomic_number!(
    AtomicIsizeBackend,
    StdAtomicIsize,
    isize,
    "pointer-sized signed integer"
);

/// Alias for [`crate::Atomic<isize>`].
pub type AtomicIsize = crate::Atomic<isize>;
