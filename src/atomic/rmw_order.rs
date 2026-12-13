// =============================================================================
//    Copyright (c) 2025 - 2026 Haixing Hu.
//
//    SPDX-License-Identifier: Apache-2.0
//
//    Licensed under the Apache License, Version 2.0.
// =============================================================================

//! Memory ordering choices for read-modify-write operations.

use std::sync::atomic::Ordering;

/// Memory ordering used by an atomic read-modify-write operation.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum RmwOrder {
    /// Relaxed ordering on success and failure.
    Relaxed,
    /// Acquire ordering on success and failure.
    Acquire,
    /// Release ordering on success and relaxed ordering on failure.
    Release,
    /// AcqRel on success and Acquire on failure.
    AcqRel,
    /// Sequentially consistent ordering on success and failure.
    SeqCst,
}

impl RmwOrder {
    /// Maps this policy to valid success and failure orderings for
    /// compare-exchange.
    pub(crate) const fn pair(self) -> (Ordering, Ordering) {
        match self {
            Self::Relaxed => (Ordering::Relaxed, Ordering::Relaxed),
            Self::Acquire => (Ordering::Acquire, Ordering::Acquire),
            Self::Release => (Ordering::Release, Ordering::Relaxed),
            Self::AcqRel => (Ordering::AcqRel, Ordering::Acquire),
            Self::SeqCst => (Ordering::SeqCst, Ordering::SeqCst),
        }
    }
}
