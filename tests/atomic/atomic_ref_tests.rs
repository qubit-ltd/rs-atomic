// =============================================================================
//    Copyright (c) 2025 - 2026 Haixing Hu.
//
//    SPDX-License-Identifier: Apache-2.0
//
//    Licensed under the Apache License, Version 2.0.
// =============================================================================

use std::cell::Cell;
use std::sync::Arc;
use std::sync::atomic::AtomicUsize;
use std::sync::atomic::Ordering;

use qubit_atomic::AtomicRef;

use super::support::DropTracked;

#[test]
fn test_guard_keeps_original_identity() {
    let reference = AtomicRef::from_value(1_u64);
    let guard = reference.load_guard();
    let old = reference.swap(Arc::new(1));
    let observed = reference
        .compare_exchange(guard.as_arc(), Arc::new(2))
        .unwrap_err();

    assert!(Arc::ptr_eq(&observed, &reference.load()));
    assert!(Arc::ptr_eq(&old, &guard.into_arc()));
}

#[test]
fn test_compare_exchange_compares_allocation_identity() {
    let reference = AtomicRef::new(Arc::new(String::from("same")));
    let equal_but_distinct = Arc::new(String::from("same"));
    let observed = reference
        .compare_exchange(&equal_but_distinct, Arc::new(String::from("new")))
        .unwrap_err();

    assert!(Arc::ptr_eq(&observed, &reference.load()));
    assert_eq!(&*observed, "same");
}

#[test]
fn test_guard_into_arc_preserves_snapshot_identity() {
    let original = Arc::new(4);
    let reference = AtomicRef::new(Arc::clone(&original));
    let guard = reference.load_guard();
    reference.store(Arc::new(5));

    assert!(Arc::ptr_eq(&original, &guard.into_arc()));
}

#[test]
fn test_compare_exchange_rejects_stale_guard_and_returns_observation() {
    let reference = AtomicRef::from_value(1);
    let guard = reference.load_guard();
    let published = Arc::new(2);
    reference.store(Arc::clone(&published));

    let observed = reference
        .compare_exchange(guard.as_arc(), Arc::new(3))
        .unwrap_err();
    assert!(Arc::ptr_eq(&observed, &published));
    assert!(Arc::ptr_eq(&observed, &reference.load()));
}

#[test]
fn test_compare_exchange_accepts_reinstalled_same_allocation() {
    let original = Arc::new(1);
    let reference = AtomicRef::new(Arc::clone(&original));
    let snapshot = reference.load();
    reference.store(Arc::new(2));
    reference.store(Arc::clone(&original));
    let replacement = Arc::new(3);

    let previous = reference
        .compare_exchange(&snapshot, Arc::clone(&replacement))
        .unwrap();
    assert!(Arc::ptr_eq(&previous, &original));
    assert!(Arc::ptr_eq(&reference.load(), &replacement));
}

#[test]
fn test_load_guard_retains_retired_value_until_guard_is_consumed() {
    let drops = Arc::new(AtomicUsize::new(0));
    let initial = Arc::new(DropTracked {
        drops: Arc::clone(&drops),
    });
    let reference = AtomicRef::new(Arc::clone(&initial));
    let guard = reference.load_guard();
    reference.store(Arc::new(DropTracked {
        drops: Arc::clone(&drops),
    }));
    drop(initial);

    assert_eq!(drops.load(Ordering::Relaxed), 0);
    drop(guard);
    assert_eq!(drops.load(Ordering::Relaxed), 1);
}

#[test]
fn test_functional_updates_return_committed_snapshots() {
    let reference = AtomicRef::from_value(4);
    let old = reference.fetch_update(|current| Arc::new(**current + 1));
    assert_eq!(*old, 4);

    let new = reference.update_and_get(|current| Arc::new(**current + 1));
    assert_eq!(*new, 6);

    let old = reference
        .try_fetch_update(|current| Some(Arc::new(**current + 1)))
        .unwrap();
    assert_eq!(*old, 6);

    let new = reference
        .try_update_and_get(|current| Some(Arc::new(**current + 1)))
        .unwrap();
    assert_eq!(*new, 8);
    assert_eq!(*reference.load(), 8);
}

#[test]
fn test_try_fetch_update_returns_observed_value_when_rejected() {
    let reference = AtomicRef::from_value(7);
    let observed = reference
        .try_fetch_update(|_| None)
        .expect_err("rejected update must return the observed snapshot");
    assert!(Arc::ptr_eq(&observed, &reference.load()));
}

#[test]
fn test_try_update_with_returns_result_or_custom_error() {
    let reference = AtomicRef::from_value(10);
    let result = reference
        .try_update_with(|current| Ok::<_, &'static str>((Arc::new(**current + 5), "committed")));
    assert_eq!(result, Ok("committed"));
    assert_eq!(*reference.load(), 15);

    let rejected = reference.try_update_with(|_| Err::<(Arc<i32>, ()), _>("no"));
    assert_eq!(rejected, Err("no"));
    assert_eq!(*reference.load(), 15);
}

#[test]
fn test_functional_updates_recompute_after_conflict() {
    let reference = AtomicRef::from_value(1);
    let raced = Cell::new(false);
    let old = reference.fetch_update(|current| {
        if !raced.replace(true) {
            reference.store(Arc::new(10));
        }
        Arc::new(**current + 1)
    });

    assert_eq!(*old, 10);
    assert_eq!(*reference.load(), 11);
}

#[test]
fn test_functional_update_panic_does_not_publish_candidate() {
    let reference = AtomicRef::from_value(1);
    let result = std::panic::catch_unwind(|| {
        let _ = reference.fetch_update(|_| -> Arc<i32> { panic!("candidate failed") });
    });

    assert!(result.is_err());
    assert_eq!(*reference.load(), 1);
}

#[test]
fn test_store_publishes_initialized_snapshot() {
    let reference = Arc::new(AtomicRef::from_value((0, String::new())));
    let writer = Arc::clone(&reference);
    let thread = std::thread::spawn(move || {
        let snapshot = Arc::new((42, String::from("ready")));
        writer.store(snapshot);
    });
    thread.join().expect("writer thread should complete");

    let snapshot = reference.load_guard();
    assert_eq!(snapshot.0, 42);
    assert_eq!(snapshot.1, "ready");
}

#[test]
fn test_none_snapshot_uses_stored_allocation_identity() {
    let reference = AtomicRef::new(Arc::new(None::<u8>));
    let guard = reference.load_guard();
    let unrelated = Arc::new(None::<u8>);
    let observed = reference
        .compare_exchange(&unrelated, Arc::new(Some(1)))
        .unwrap_err();

    assert!(Arc::ptr_eq(&observed, guard.as_arc()));
    assert!(
        reference
            .compare_exchange(guard.as_arc(), Arc::new(Some(2)))
            .is_ok()
    );
}
