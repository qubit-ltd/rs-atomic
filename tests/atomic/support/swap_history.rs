// =============================================================================
//    Copyright (c) 2025 - 2026 Haixing Hu.
//
//    SPDX-License-Identifier: Apache-2.0
//
//    Licensed under the Apache License, Version 2.0.
// =============================================================================

pub fn has_complete_swap_history(initial: i32, edges: &[(i32, i32)], final_value: i32) -> bool {
    let mut remaining = edges.to_vec();
    let mut current = initial;
    while !remaining.is_empty() {
        let Some(index) = remaining.iter().position(|(old, _)| *old == current) else {
            return false;
        };
        current = remaining.remove(index).1;
    }
    current == final_value
}
