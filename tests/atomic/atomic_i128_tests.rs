// =============================================================================
//    Copyright (c) 2025 - 2026 Haixing Hu.
//
//    SPDX-License-Identifier: Apache-2.0
//
//    Licensed under the Apache License, Version 2.0.
// =============================================================================

test_atomic_integer!(i128, atomic_i128_tests);

#[test]
fn test_128_bit_backend_lock_free_expectation() {
    let Ok(expected) = std::env::var("QUBIT_ATOMIC_EXPECT_I128_LOCK_FREE") else {
        return;
    };

    assert!(expected == "true" || expected == "false");
    assert_eq!(
        portable_atomic::AtomicI128::is_lock_free(),
        expected == "true",
        "portable-atomic selected an unexpected 128-bit backend"
    );
}
