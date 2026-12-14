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
    /// Returns the success and failure orderings for this policy, in that order.
    pub const fn pair(self) -> (Ordering, Ordering) {
        match self {
            Self::Relaxed => (Ordering::Relaxed, Ordering::Relaxed),
            Self::Acquire => (Ordering::Acquire, Ordering::Acquire),
            Self::Release => (Ordering::Release, Ordering::Relaxed),
            Self::AcqRel => (Ordering::AcqRel, Ordering::Acquire),
            Self::SeqCst => (Ordering::SeqCst, Ordering::SeqCst),
        }
    }
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::Ordering;

    use super::RmwOrder;

    #[test]
    fn pair_matches_policy() {
        let cases = [
            (
                RmwOrder::Relaxed,
                (Ordering::Relaxed, Ordering::Relaxed),
            ),
            (
                RmwOrder::Acquire,
                (Ordering::Acquire, Ordering::Acquire),
            ),
            (
                RmwOrder::Release,
                (Ordering::Release, Ordering::Relaxed),
            ),
            (
                RmwOrder::AcqRel,
                (Ordering::AcqRel, Ordering::Acquire),
            ),
            (
                RmwOrder::SeqCst,
                (Ordering::SeqCst, Ordering::SeqCst),
            ),
        ];

        for (policy, expected) in cases {
            assert_eq!(policy.pair(), expected);
        }
    }
}
