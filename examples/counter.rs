// =============================================================================
//    Copyright (c) 2025 - 2026 Haixing Hu.
//
//    SPDX-License-Identifier: Apache-2.0
//
//    Licensed under the Apache License, Version 2.0.
// =============================================================================
//! Allocates bounded, non-overlapping ranges from a shared counter.

use qubit_atomic::Atomic;

fn main() {
    let next = Atomic::new(1_u64);
    assert_eq!(next.relaxed().try_fetch_add_up_to(3, 5), Ok(1));
    assert_eq!(next.relaxed().try_fetch_add_up_to(2, 5), Err(4));
    assert_eq!(next.load_relaxed(), 4);
}
