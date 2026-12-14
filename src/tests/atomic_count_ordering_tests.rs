// =============================================================================
//    Copyright (c) 2025 - 2026 Haixing Hu.
//
//    SPDX-License-Identifier: Apache-2.0
//
//    Licensed under the Apache License, Version 2.0.
// =============================================================================

use std::cell::Cell;
use std::sync::atomic::Ordering;

use crate::RmwOrder;

// Reference implementation of the retry loop and ordering policy. This does
// not exercise the production count entrypoint or its backend delegation.
fn reference_try_update_atomic_count_with_ordering<T, L, C, F>(
    mut load: L,
    mut compare_exchange_weak: C,
    mut update: F,
) -> Option<T>
where
    T: Copy,
    L: FnMut(Ordering) -> T,
    C: FnMut(T, T, Ordering, Ordering) -> Result<T, T>,
    F: FnMut(T) -> Option<T>,
{
    let (success, failure) = RmwOrder::AcqRel.pair();
    let mut current = load(failure);
    loop {
        let next = update(current)?;
        match compare_exchange_weak(current, next, success, failure) {
            Ok(_) => return Some(next),
            Err(actual) => current = actual,
        }
    }
}

#[test]
fn test_reference_count_loop_uses_acquire_load_and_acqrel_success_acquire_failure() {
    let loaded = Cell::new(false);
    let result = reference_try_update_atomic_count_with_ordering(
        |ordering| {
            assert_eq!(ordering, Ordering::Acquire);
            loaded.set(true);
            4_usize
        },
        |current, next, success, failure| {
            assert!(loaded.get(), "CAS must follow the initial load");
            assert_eq!((current, next), (4, 5));
            assert_eq!(success, Ordering::AcqRel);
            assert_eq!(failure, Ordering::Acquire);
            Ok(current)
        },
        |current| current.checked_add(1),
    );

    assert_eq!(result, Some(5));
}

#[test]
fn test_reference_count_loop_rejection_does_not_compare_exchange() {
    let mut cas_calls = 0;
    let result = reference_try_update_atomic_count_with_ordering(
        |_| 0_usize,
        |_, _, _, _| {
            cas_calls += 1;
            Err(0)
        },
        |current| current.checked_sub(1),
    );

    assert_eq!(result, None);
    assert_eq!(cas_calls, 0, "rejected updates must not attempt CAS");
}

// The injected same-value failure checks reference-loop retry behavior; it is
// not evidence that the production backend generated a spurious weak-CAS
// failure.
#[test]
fn test_reference_count_loop_recomputes_same_input_after_injected_failure() {
    let mut update_inputs = Vec::new();
    let mut cas_calls = 0;
    let result = reference_try_update_atomic_count_with_ordering(
        |ordering| {
            assert_eq!(ordering, Ordering::Acquire);
            1_usize
        },
        |current, next, success, failure| {
            cas_calls += 1;
            assert_eq!((current, next), (1, 2));
            assert_eq!(success, Ordering::AcqRel);
            assert_eq!(failure, Ordering::Acquire);
            if cas_calls == 1 { Err(current) } else { Ok(current) }
        },
        |current| {
            update_inputs.push(current);
            current.checked_add(1)
        },
    );

    assert_eq!(update_inputs, [1, 1]);
    assert_eq!(cas_calls, 2);
    assert_eq!(result, Some(2));
}
