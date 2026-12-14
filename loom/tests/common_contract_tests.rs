// =============================================================================
//    Copyright (c) 2025 - 2026 Haixing Hu.
//
//    SPDX-License-Identifier: Apache-2.0
//
//    Licensed under the Apache License, Version 2.0.
// =============================================================================

use qubit_atomic_loom::LoomAtomicUsize;
use qubit_atomic_loom::Ordering;
use qubit_atomic_loom::RmwOrder;

#[test]
fn test_default_explicit_ordering_and_updates_follow_contract() {
    loom::model(|| {
        let value = LoomAtomicUsize::new(4);
        assert_eq!(value.load(), 4);
        value.store_relaxed(4);
        value.store_seq_cst(4);
        assert_eq!(value.load_relaxed(), 4);
        assert_eq!(value.load_seq_cst(), 4);
        for order in [
            RmwOrder::Relaxed,
            RmwOrder::Acquire,
            RmwOrder::Release,
            RmwOrder::AcqRel,
            RmwOrder::SeqCst,
        ] {
            assert_eq!(value.rmw(order).swap(4), 4);
        }
        assert_eq!(value.fetch_update(|x| x + 1), 4);
        assert_eq!(value.update_and_get(|x| x + 1), 6);
        assert_eq!(value.try_fetch_update(|_| None), Err(6));
        assert_eq!(value.try_update_with(|x| Ok::<_, ()>((x + 1, x * 2))), Ok(12));
        assert_eq!(value.load(), 7);
        assert_eq!(value.compare_exchange(7, 8), Ok(7));
        assert_eq!(value.compare_exchange_weak(7, 9), Err(8));
        assert_eq!(value.as_loom_atomic().load(Ordering::Acquire), 8);
    });
}
