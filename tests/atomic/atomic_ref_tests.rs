// =============================================================================
//    Copyright (c) 2025 - 2026 Haixing Hu.
//
//    SPDX-License-Identifier: Apache-2.0
//
//    Licensed under the Apache License, Version 2.0.
// =============================================================================

use std::cell::Cell;
use std::panic::AssertUnwindSafe;
use std::panic::catch_unwind;
use std::panic::panic_any;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use std::sync::atomic::AtomicUsize;
use std::sync::atomic::Ordering;
use std::sync::mpsc;
use std::thread;
use std::time::Duration;
use std::time::Instant;

use qubit_atomic::AtomicRef;

use super::support::DropTracked;
use super::support::TestData;
use super::support::has_complete_swap_history;

struct DropPanicOnce {
    source: &'static str,
    armed: Arc<AtomicBool>,
}

impl DropPanicOnce {
    fn armed(source: &'static str) -> (Self, Arc<AtomicBool>) {
        let armed = Arc::new(AtomicBool::new(true));
        (
            Self {
                source,
                armed: Arc::clone(&armed),
            },
            armed,
        )
    }

    fn with_arm(source: &'static str, armed: Arc<AtomicBool>) -> Self {
        Self { source, armed }
    }

    fn inert(source: &'static str) -> Self {
        Self {
            source,
            armed: Arc::new(AtomicBool::new(false)),
        }
    }
}

impl Drop for DropPanicOnce {
    fn drop(&mut self) {
        if self.armed.swap(false, Ordering::SeqCst) {
            panic_any(self.source);
        }
    }
}

fn panic_source<T>(result: &Result<T, Box<dyn std::any::Any + Send>>) -> Option<&'static str> {
    result.as_ref().err()?.downcast_ref::<&'static str>().copied()
}

#[test]
fn test_compare_set_candidate_drop_panic_keeps_original_reference() {
    let current = Arc::new(DropPanicOnce::inert("current"));
    let wrong = Arc::new(DropPanicOnce::inert("wrong"));
    let atomic = AtomicRef::new(Arc::clone(&current));
    let (candidate, disarm) = DropPanicOnce::armed("failed candidate");
    let candidate = Arc::new(candidate);

    let result = catch_unwind(AssertUnwindSafe(|| {
        let _ = atomic.compare_set(&wrong, candidate);
    }));

    disarm.store(false, Ordering::SeqCst);
    assert_eq!(panic_source(&result), Some("failed candidate"));
    assert!(Arc::ptr_eq(&atomic.load(), &current));
}

#[test]
fn test_store_old_value_drop_panic_occurs_after_publication() {
    let (old, disarm) = DropPanicOnce::armed("stored old value");
    let old = Arc::new(old);
    let new = Arc::new(DropPanicOnce::inert("stored new value"));
    let atomic = AtomicRef::new(old);

    let result = catch_unwind(AssertUnwindSafe(|| atomic.store(Arc::clone(&new))));

    disarm.store(false, Ordering::SeqCst);
    assert_eq!(panic_source(&result), Some("stored old value"));
    assert!(Arc::ptr_eq(&atomic.load(), &new));
}

#[test]
fn test_update_callback_panic_leaves_candidate_unpublished() {
    let current = Arc::new(DropPanicOnce::inert("current"));
    let candidate = Arc::new(DropPanicOnce::inert("candidate"));
    let atomic = AtomicRef::new(Arc::clone(&current));

    let result = catch_unwind(AssertUnwindSafe(|| {
        let _ = atomic.fetch_update(|_| {
            let _candidate = Arc::clone(&candidate);
            panic_any("update callback");
        });
    }));

    assert_eq!(panic_source(&result), Some("update callback"));
    assert!(Arc::ptr_eq(&atomic.load(), &current));
    assert!(!Arc::ptr_eq(&atomic.load(), &candidate));
}

#[test]
fn test_update_callback_capture_drop_panic_keeps_successful_commit() {
    let initial = Arc::new(1);
    let candidate = Arc::new(2);
    let atomic = AtomicRef::new(Arc::clone(&initial));
    let (capture, disarm) = DropPanicOnce::armed("callback capture");
    let callback_candidate = Arc::clone(&candidate);

    let result = catch_unwind(AssertUnwindSafe(|| {
        let _ = atomic.fetch_update(move |_| {
            let _ = &capture;
            Arc::clone(&callback_candidate)
        });
    }));

    disarm.store(false, Ordering::SeqCst);
    assert_eq!(panic_source(&result), Some("callback capture"));
    assert!(Arc::ptr_eq(&atomic.load(), &candidate));
}

#[test]
fn test_update_callback_capture_drop_panic_after_rejection_keeps_write() {
    let initial = Arc::new(DropPanicOnce::inert("initial"));
    let replacement = Arc::new(DropPanicOnce::inert("replacement"));
    let atomic = AtomicRef::new(Arc::clone(&initial));
    let (capture, disarm) = DropPanicOnce::armed("rejected callback capture");
    let atomic_ref = &atomic;
    let callback_replacement = Arc::clone(&replacement);

    let result = catch_unwind(AssertUnwindSafe(|| {
        let _ = atomic.try_update(move |_| {
            let _ = &capture;
            atomic_ref.store(Arc::clone(&callback_replacement));
            None
        });
    }));

    disarm.store(false, Ordering::SeqCst);
    assert_eq!(panic_source(&result), Some("rejected callback capture"));
    assert!(Arc::ptr_eq(&atomic.load(), &replacement));
}

#[test]
fn test_try_update_rejected_snapshot_drop_panic_keeps_callback_write() {
    let (initial, disarm) = DropPanicOnce::armed("rejected try_update snapshot");
    let initial = Arc::new(initial);
    let replacement = Arc::new(DropPanicOnce::inert("replacement"));
    let atomic = AtomicRef::new(initial);

    let result = catch_unwind(AssertUnwindSafe(|| {
        let _ = atomic.try_update(|_| {
            atomic.store(Arc::clone(&replacement));
            None
        });
    }));

    disarm.store(false, Ordering::SeqCst);
    assert_eq!(panic_source(&result), Some("rejected try_update snapshot"));
    assert!(Arc::ptr_eq(&atomic.load(), &replacement));
}

#[test]
fn test_try_update_and_get_rejected_snapshot_drop_panic_keeps_callback_write() {
    let (initial, disarm) = DropPanicOnce::armed("rejected try_update_and_get snapshot");
    let initial = Arc::new(initial);
    let replacement = Arc::new(DropPanicOnce::inert("replacement"));
    let atomic = AtomicRef::new(initial);

    let result = catch_unwind(AssertUnwindSafe(|| {
        let _ = atomic.try_update_and_get(|_| {
            atomic.store(Arc::clone(&replacement));
            None
        });
    }));

    disarm.store(false, Ordering::SeqCst);
    assert_eq!(
        panic_source(&result),
        Some("rejected try_update_and_get snapshot")
    );
    assert!(Arc::ptr_eq(&atomic.load(), &replacement));
}

#[test]
fn test_retry_drop_panics_stop_before_callback_reinvocation() {
    let competing = Arc::new(DropPanicOnce::inert("competing"));

    let candidate_atomic = AtomicRef::new(Arc::new(DropPanicOnce::inert("initial")));
    let candidate_calls = Cell::new(0);
    let candidate_competing = Arc::clone(&competing);
    let candidate_disarm = Arc::new(AtomicBool::new(true));
    let candidate_arm = Arc::clone(&candidate_disarm);
    let candidate_result = catch_unwind(AssertUnwindSafe(|| {
        let _ = candidate_atomic.fetch_update(|_| {
            candidate_calls.set(candidate_calls.get() + 1);
            candidate_atomic.store(Arc::clone(&candidate_competing));
            Arc::new(DropPanicOnce::with_arm("retry candidate", Arc::clone(&candidate_arm)))
        });
    }));

    candidate_disarm.store(false, Ordering::SeqCst);
    assert_eq!(panic_source(&candidate_result), Some("retry candidate"));
    assert_eq!(candidate_calls.get(), 1);
    assert!(Arc::ptr_eq(&candidate_atomic.load(), &competing));

    let (snapshot_initial, snapshot_disarm) = DropPanicOnce::armed("retry snapshot");
    let snapshot_initial = Arc::new(snapshot_initial);
    let snapshot_atomic = AtomicRef::new(snapshot_initial);
    let snapshot_calls = Cell::new(0);
    let snapshot_competing = Arc::clone(&competing);
    let snapshot_result = catch_unwind(AssertUnwindSafe(|| {
        let _ = snapshot_atomic.fetch_update(|_| {
            snapshot_calls.set(snapshot_calls.get() + 1);
            snapshot_atomic.store(Arc::clone(&snapshot_competing));
            Arc::new(DropPanicOnce::inert("discarded candidate"))
        });
    }));

    snapshot_disarm.store(false, Ordering::SeqCst);
    assert_eq!(panic_source(&snapshot_result), Some("retry snapshot"));
    assert_eq!(snapshot_calls.get(), 1);
    assert!(Arc::ptr_eq(&snapshot_atomic.load(), &competing));
}

#[test]
fn test_retained_payload_cleanup_preserves_assertion_panic() {
    let (payload, disarm) = DropPanicOnce::armed("retained payload drop");
    let atomic = AtomicRef::new(Arc::new(payload));
    let snapshot = atomic.load();

    disarm.store(false, Ordering::SeqCst);
    assert!(Arc::ptr_eq(&snapshot, &atomic.load()));
    let result = catch_unwind(AssertUnwindSafe(move || {
        assert_eq!(1, 2, "retained payload cleanup assertion");
        drop((atomic, snapshot));
    }));

    let message = result
        .as_ref()
        .err()
        .and_then(|payload| payload.downcast_ref::<String>());
    assert!(message.is_some_and(|message| message.contains("retained payload cleanup assertion")));
}

#[test]
fn test_compare_set_accepts_reinstalled_same_arc() {
    let a = Arc::new(1usize);
    let state = AtomicRef::new(Arc::clone(&a));
    let snapshot = state.load();
    state.store(Arc::new(2));
    state.store(Arc::clone(&a));
    let c = Arc::new(3);
    assert!(state.compare_set(&snapshot, Arc::clone(&c)).is_ok());
    assert!(Arc::ptr_eq(&state.load(), &c));
}

#[test]
fn test_new_loads_initial_value() {
    let data = Arc::new(TestData {
        value: 42,
        name: "test".to_string(),
    });
    let atomic = AtomicRef::new(data.clone());
    assert_eq!(atomic.load().value, 42);
    assert_eq!(atomic.load().name, "test");
}

#[test]
fn test_from_value_loads_initial_value() {
    let atomic = AtomicRef::from_value(TestData {
        value: 42,
        name: "test".to_string(),
    });

    assert_eq!(atomic.load().value, 42);
    assert_eq!(atomic.load().name, "test");
}

#[test]
fn test_store_replaces_loaded_value() {
    let data1 = Arc::new(TestData {
        value: 42,
        name: "first".to_string(),
    });
    let atomic = AtomicRef::new(data1);

    let data2 = Arc::new(TestData {
        value: 100,
        name: "second".to_string(),
    });
    atomic.store(data2);

    let current = atomic.load();
    assert_eq!(current.value, 100);
    assert_eq!(current.name, "second");
}

#[test]
fn test_load_guard_snapshot() {
    let data1 = Arc::new(TestData {
        value: 42,
        name: "first".to_string(),
    });
    let atomic = AtomicRef::new(data1);

    let guard = atomic.load_guard();
    atomic.store(Arc::new(TestData {
        value: 100,
        name: "second".to_string(),
    }));

    assert_eq!(guard.value, 42);
    assert_eq!(guard.name, "first");
    assert_eq!(atomic.load().value, 100);
}

#[test]
fn test_swap_returns_previous_value() {
    let data1 = Arc::new(TestData {
        value: 42,
        name: "first".to_string(),
    });
    let atomic = AtomicRef::new(data1.clone());

    let data2 = Arc::new(TestData {
        value: 100,
        name: "second".to_string(),
    });
    let old = atomic.swap(data2);

    assert_eq!(old.value, 42);
    assert_eq!(old.name, "first");
    assert_eq!(atomic.load().value, 100);
}

#[test]
fn test_compare_and_set_with_struct_success() {
    let data1 = Arc::new(TestData {
        value: 42,
        name: "first".to_string(),
    });
    let atomic = AtomicRef::new(data1.clone());

    let data2 = Arc::new(TestData {
        value: 100,
        name: "second".to_string(),
    });

    let current = atomic.load();
    assert!(atomic.compare_set(&current, data2).is_ok());
    assert_eq!(atomic.load().value, 100);
}

#[test]
fn test_compare_and_set_with_struct_failure() {
    let data1 = Arc::new(TestData {
        value: 42,
        name: "first".to_string(),
    });
    let atomic = AtomicRef::new(data1.clone());

    let data2 = Arc::new(TestData {
        value: 100,
        name: "second".to_string(),
    });

    let wrong_ref = Arc::new(TestData {
        value: 999,
        name: "wrong".to_string(),
    });

    match atomic.compare_set(&wrong_ref, data2) {
        Ok(_) => panic!("compare_set should reject a non-current reference"),
        Err(actual) => {
            assert_eq!(actual.value, 42);
            assert_eq!(actual.name, "first");
        }
    }
    assert_eq!(atomic.load().value, 42);
}

#[test]
fn test_compare_and_exchange_with_struct_returns_previous_value() {
    let data1 = Arc::new(TestData {
        value: 42,
        name: "first".to_string(),
    });
    let atomic = AtomicRef::new(data1.clone());

    let data2 = Arc::new(TestData {
        value: 100,
        name: "second".to_string(),
    });

    let current = atomic.load();
    let prev = atomic.compare_and_exchange(&current, data2);
    assert!(Arc::ptr_eq(&prev, &current));
    assert_eq!(atomic.load().value, 100);
}

#[test]
fn test_fetch_update_returns_old_value_and_stores_new_value() {
    let data = Arc::new(TestData {
        value: 42,
        name: "test".to_string(),
    });
    let candidate = Arc::new(TestData {
        value: 84,
        name: "test_updated".to_string(),
    });
    let atomic = AtomicRef::new(Arc::clone(&data));

    let old = atomic.fetch_update(|_| Arc::clone(&candidate));

    assert!(Arc::ptr_eq(&old, &data));
    assert_eq!(old.value, 42);
    assert_eq!(old.name, "test");
    assert!(Arc::ptr_eq(&atomic.load(), &candidate));
    assert_eq!(atomic.load().value, 84);
    assert_eq!(atomic.load().name, "test_updated");
}

#[test]
fn test_update_and_get_returns_stored_value() {
    let data = Arc::new(TestData {
        value: 42,
        name: "test".to_string(),
    });
    let candidate = Arc::new(TestData {
        value: 84,
        name: "test_updated".to_string(),
    });
    let atomic = AtomicRef::new(Arc::clone(&data));

    let new = atomic.update_and_get(|_| Arc::clone(&candidate));

    assert!(Arc::ptr_eq(&new, &candidate));
    assert_eq!(new.value, 84);
    assert_eq!(new.name, "test_updated");
    assert!(Arc::ptr_eq(&atomic.load(), &candidate));
    assert_eq!(atomic.load().value, 84);
    assert_eq!(atomic.load().name, "test_updated");
}

#[test]
fn test_try_update_success_and_reject() {
    let data = Arc::new(TestData {
        value: 42,
        name: "test".to_string(),
    });
    let candidate = Arc::new(TestData {
        value: 84,
        name: "test_updated".to_string(),
    });
    let atomic = AtomicRef::new(Arc::clone(&data));

    let old = atomic.try_update(|_| Some(Arc::clone(&candidate)));

    assert!(Arc::ptr_eq(
        old.as_ref().expect("positive value should update"),
        &data
    ));
    assert_eq!(old.expect("positive value should update").value, 42);
    assert!(Arc::ptr_eq(&atomic.load(), &candidate));
    assert_eq!(atomic.load().value, 84);
    assert_eq!(atomic.load().name, "test_updated");

    let rejected = atomic.try_update(|current| {
        (current.value < 0).then_some(Arc::new(TestData {
            value: current.value * 2,
            name: "rejected".to_string(),
        }))
    });

    assert!(rejected.is_none());
    assert_eq!(atomic.load().value, 84);
    assert_eq!(atomic.load().name, "test_updated");
}

#[test]
fn test_try_update_and_get_success_and_reject() {
    let data = Arc::new(TestData {
        value: 42,
        name: "test".to_string(),
    });
    let candidate = Arc::new(TestData {
        value: 84,
        name: "test_updated".to_string(),
    });
    let atomic = AtomicRef::new(Arc::clone(&data));

    let new = atomic.try_update_and_get(|_| Some(Arc::clone(&candidate)));

    let new = new.expect("positive value should update");
    assert!(Arc::ptr_eq(&new, &candidate));
    assert_eq!(new.value, 84);
    assert_eq!(new.name, "test_updated");
    assert!(Arc::ptr_eq(&atomic.load(), &candidate));
    assert_eq!(atomic.load().value, 84);
    assert_eq!(atomic.load().name, "test_updated");

    let rejected = atomic.try_update_and_get(|current| {
        (current.value < 0).then_some(Arc::new(TestData {
            value: current.value * 2,
            name: "rejected".to_string(),
        }))
    });

    assert!(rejected.is_none());
    assert_eq!(atomic.load().value, 84);
    assert_eq!(atomic.load().name, "test_updated");
}

#[test]
fn test_try_update_retry_path() {
    let atomic = AtomicRef::new(Arc::new(1));
    let raced = Cell::new(false);

    let old = atomic.try_update(|current| {
        if !raced.replace(true) {
            atomic.store(Arc::new(**current + 10));
        }
        Some(Arc::new(**current * 2))
    });

    assert_eq!(*old.expect("retry should eventually update"), 11);
    assert_eq!(*atomic.load(), 22);
}

#[test]
fn test_try_update_retries_then_rejects_after_deterministic_race() {
    let atomic = AtomicRef::new(Arc::new(1));
    let calls = Cell::new(0);
    let result = atomic.try_update(|current| {
        calls.set(calls.get() + 1);
        if calls.get() == 1 {
            atomic.store(Arc::new(**current + 10));
            Some(Arc::new(**current + 100))
        } else {
            None
        }
    });

    assert!(result.is_none(), "the retried callback rejects the update");
    assert_eq!(calls.get(), 2, "the store in the first callback forces a retry");
    assert_eq!(*atomic.load(), 11, "the competing publication remains installed");
}

#[test]
fn test_try_update_reference_retries_then_rejects_after_deterministic_race() {
    let initial = Arc::new(1);
    let competing = Arc::new(11);
    let atomic = AtomicRef::new(Arc::clone(&initial));
    let calls = Cell::new(0);

    let result = atomic.try_update(|current| {
        calls.set(calls.get() + 1);
        if calls.get() == 1 {
            atomic.store(Arc::clone(&competing));
            Some(Arc::new(**current + 100))
        } else {
            assert!(Arc::ptr_eq(current, &competing));
            None
        }
    });

    assert!(result.is_none());
    assert_eq!(calls.get(), 2);
    assert!(Arc::ptr_eq(&atomic.load(), &competing));
}

#[test]
fn test_update_and_get_retry_path() {
    let atomic = AtomicRef::new(Arc::new(1));
    let raced = Cell::new(false);

    let new = atomic.update_and_get(|current| {
        if !raced.replace(true) {
            atomic.store(Arc::new(**current + 10));
        }
        Arc::new(**current * 2)
    });

    assert_eq!(*new, 22);
    assert_eq!(*atomic.load(), 22);
}

#[test]
fn test_try_update_and_get_retry_path() {
    let atomic = AtomicRef::new(Arc::new(1));
    let raced = Cell::new(false);

    let new = atomic.try_update_and_get(|current| {
        if !raced.replace(true) {
            atomic.store(Arc::new(**current + 10));
        }
        Some(Arc::new(**current * 2))
    });

    assert_eq!(*new.expect("retry should eventually update"), 22);
    assert_eq!(*atomic.load(), 22);
}

#[test]
fn test_try_update_and_get_reference_retries_then_rejects_after_deterministic_race() {
    let initial = Arc::new(1);
    let competing = Arc::new(11);
    let atomic = AtomicRef::new(Arc::clone(&initial));
    let calls = Cell::new(0);

    let result = atomic.try_update_and_get(|current| {
        calls.set(calls.get() + 1);
        if calls.get() == 1 {
            atomic.store(Arc::clone(&competing));
            Some(Arc::new(**current + 100))
        } else {
            assert!(Arc::ptr_eq(current, &competing));
            None
        }
    });

    assert!(result.is_none());
    assert_eq!(calls.get(), 2);
    assert!(Arc::ptr_eq(&atomic.load(), &competing));
}

#[test]
fn test_update_closures_accept_fn_mut() {
    let atomic = AtomicRef::new(Arc::new(1));

    let mut fetch_calls = 0;
    let old = atomic.fetch_update(|current| {
        fetch_calls += 1;
        Arc::new(**current + fetch_calls)
    });
    assert_eq!(*old, 1);
    assert_eq!(*atomic.load(), 2);
    assert_eq!(fetch_calls, 1);

    let mut update_calls = 0;
    let new = atomic.update_and_get(|current| {
        update_calls += 1;
        Arc::new(**current + update_calls)
    });
    assert_eq!(*new, 3);
    assert_eq!(*atomic.load(), 3);
    assert_eq!(update_calls, 1);

    let mut try_update_calls = 0;
    let old = atomic.try_update(|current| {
        try_update_calls += 1;
        Some(Arc::new(**current + try_update_calls))
    });
    assert_eq!(*old.expect("update should be accepted"), 3);
    assert_eq!(*atomic.load(), 4);
    assert_eq!(try_update_calls, 1);

    let mut try_update_and_get_calls = 0;
    let new = atomic.try_update_and_get(|current| {
        try_update_and_get_calls += 1;
        Some(Arc::new(**current + try_update_and_get_calls))
    });
    assert_eq!(*new.expect("update should be accepted"), 5);
    assert_eq!(*atomic.load(), 5);
    assert_eq!(try_update_and_get_calls, 1);
}

#[test]
fn test_fetch_update_applies_all_concurrent_updates() {
    let data = Arc::new(TestData {
        value: 0,
        name: "counter".to_string(),
    });
    let atomic = Arc::new(AtomicRef::new(data));
    let mut handles = vec![];

    for i in 0..10 {
        let atomic = atomic.clone();
        let handle = thread::spawn(move || {
            let _ = atomic.fetch_update(|current| {
                Arc::new(TestData {
                    value: current.value + 1,
                    name: format!("thread_{}", i),
                })
            });
        });
        handles.push(handle);
    }

    for handle in handles {
        handle.join().expect("update thread should complete");
    }

    assert_eq!(atomic.load().value, 10);
}

#[test]
fn test_compare_set_retries_concurrent_updates() {
    let data = Arc::new(0);
    let atomic = Arc::new(AtomicRef::new(data));
    let success_count = Arc::new(AtomicUsize::new(0));
    let mut handles = vec![];

    for _ in 0..10 {
        let atomic = atomic.clone();
        let success_count = success_count.clone();
        let handle = thread::spawn(move || {
            let mut current = atomic.load();
            loop {
                let new = Arc::new(*current + 1);
                match atomic.compare_set(&current, new) {
                    Ok(_) => {
                        success_count.fetch_add(1, Ordering::Relaxed);
                        break;
                    }
                    Err(actual) => current = actual,
                }
            }
        });
        handles.push(handle);
    }

    for handle in handles {
        handle.join().expect("compare-and-set thread should complete");
    }

    assert_eq!(*atomic.load(), 10);
    assert_eq!(success_count.load(Ordering::Relaxed), 10);
}

#[test]
fn test_fork_creates_independent_container() {
    let data = Arc::new(TestData {
        value: 42,
        name: "test".to_string(),
    });
    let atomic1 = AtomicRef::new(data);
    let atomic2 = atomic1.fork();

    assert_eq!(atomic1.load().value, 42);
    assert_eq!(atomic2.load().value, 42);

    // Update atomic1
    atomic1.store(Arc::new(TestData {
        value: 100,
        name: "updated".to_string(),
    }));

    // atomic2 should still have the old value
    assert_eq!(atomic1.load().value, 100);
    assert_eq!(atomic2.load().value, 42);
}

#[test]
fn test_atomic_trait_store_and_swap() {
    fn test_atomic(atomic: &AtomicRef<i32>) {
        atomic.store(Arc::new(42));
        assert_eq!(*atomic.load(), 42);
        let old = atomic.swap(Arc::new(100));
        assert_eq!(*old, 42);
    }

    let atomic = AtomicRef::new(Arc::new(0));
    test_atomic(&atomic);
}

#[test]
fn test_trait_atomic_compare_set() {
    fn test_atomic(atomic: &AtomicRef<i32>) {
        atomic.store(Arc::new(10));
        let current = atomic.load();
        assert!(atomic.compare_set(&current, Arc::new(20)).is_ok());
        assert_eq!(*atomic.load(), 20);
    }

    let atomic = AtomicRef::new(Arc::new(0));
    test_atomic(&atomic);
}

#[test]
fn test_trait_atomic_compare_exchange() {
    fn test_atomic(atomic: &AtomicRef<i32>) {
        atomic.store(Arc::new(10));
        let current = atomic.load();
        let prev = atomic.compare_and_exchange(&current, Arc::new(20));
        assert!(Arc::ptr_eq(&prev, &current) || *prev == 10);
        assert_eq!(*atomic.load(), 20);
    }

    let atomic = AtomicRef::new(Arc::new(0));
    test_atomic(&atomic);
}

#[test]
fn test_trait_atomic_compare_exchange_failure() {
    fn test_atomic(atomic: &AtomicRef<i32>) {
        let original = Arc::new(10);
        atomic.store(Arc::clone(&original));
        let expected = Arc::new(10);
        let candidate = Arc::new(20);

        let returned = atomic.compare_and_exchange(&expected, Arc::clone(&candidate));
        let current = atomic.load();

        assert!(Arc::ptr_eq(&returned, &original));
        assert!(Arc::ptr_eq(&current, &original));
        assert!(!Arc::ptr_eq(&current, &candidate));
    }

    let atomic = AtomicRef::new(Arc::new(0));
    test_atomic(&atomic);
}

#[test]
fn test_trait_atomic_fetch_update() {
    fn test_atomic(atomic: &AtomicRef<i32>) {
        atomic.store(Arc::new(10));
        let old = atomic.fetch_update(|x| Arc::new(**x * 2));
        assert_eq!(*old, 10);
        assert_eq!(*atomic.load(), 20);
    }

    let atomic = AtomicRef::new(Arc::new(0));
    test_atomic(&atomic);
}

#[test]
fn test_trait_atomic_update_and_get() {
    fn test_atomic(atomic: &AtomicRef<i32>) {
        atomic.store(Arc::new(10));
        let new = atomic.update_and_get(|x| Arc::new(**x * 2));
        assert_eq!(*new, 20);
        assert_eq!(*atomic.load(), 20);
    }

    let atomic = AtomicRef::new(Arc::new(0));
    test_atomic(&atomic);
}

#[test]
fn test_debug_and_display_format_values() {
    let data = Arc::new(42);
    let atomic = AtomicRef::new(data);
    let debug_str = format!("{:?}", atomic);
    assert!(debug_str.contains("42"));
    let display_str = format!("{}", atomic);
    assert_eq!(display_str, "42");
}

#[test]
fn test_load_and_drop_update_arc_reference_counts() {
    let data = Arc::new(TestData {
        value: 42,
        name: "test".to_string(),
    });

    // Initial ref count: 1
    assert_eq!(Arc::strong_count(&data), 1);

    let atomic = AtomicRef::new(data.clone());
    // Ref count: 2 (original + atomic)
    assert_eq!(Arc::strong_count(&data), 2);

    let retrieved = atomic.load();
    // Ref count: 3 (original + atomic + retrieved)
    assert_eq!(Arc::strong_count(&data), 3);

    drop(retrieved);
    // Ref count: 2 (original + atomic)
    assert_eq!(Arc::strong_count(&data), 2);

    drop(atomic);
    // Ref count: 1 (original only)
    assert_eq!(Arc::strong_count(&data), 1);
}

#[test]
fn test_compare_set_success_no_arc_leak() {
    let drops = Arc::new(AtomicUsize::new(0));
    let initial = Arc::new(DropTracked { drops: drops.clone() });
    let atomic = AtomicRef::new(initial.clone());

    const ITERATIONS: usize = 100;
    for _ in 0..ITERATIONS {
        let current = atomic.load();
        let new_value = Arc::new(DropTracked { drops: drops.clone() });
        assert!(atomic.compare_set(&current, new_value).is_ok());
    }

    drop(atomic);
    drop(initial);
    assert_eq!(drops.load(Ordering::Relaxed), ITERATIONS + 1);
}

#[test]
fn test_inner_exposes_underlying_arc_swap() {
    let data = Arc::new(TestData {
        value: 42,
        name: "test".to_string(),
    });
    let atomic = AtomicRef::new(data.clone());

    let snapshot = atomic.inner().load_full();
    assert_eq!(snapshot.value, 42);
    assert_eq!(snapshot.name, "test");

    let new_data = Arc::new(TestData {
        value: 100,
        name: "new".to_string(),
    });
    atomic.inner().store(new_data.clone());

    let retrieved = atomic.load();
    assert_eq!(retrieved.value, 100);
}

#[test]
fn test_new_loads_primitive_value() {
    let atomic = AtomicRef::new(Arc::new(42));
    assert_eq!(*atomic.load(), 42);
}

#[test]
fn test_new_loads_string_value() {
    let atomic = AtomicRef::new(Arc::new("hello".to_string()));
    assert_eq!(*atomic.load(), "hello");
}

#[test]
fn test_swap_same_value() {
    let data = Arc::new(42);
    let atomic = AtomicRef::new(data.clone());

    let old = atomic.swap(data.clone());
    assert_eq!(*old, 42);
    assert_eq!(*atomic.load(), 42);
}

#[test]
fn test_load_observes_shared_value_concurrently() {
    let data = Arc::new(TestData {
        value: 42,
        name: "shared".to_string(),
    });
    let atomic = Arc::new(AtomicRef::new(data));
    let mut handles = vec![];

    for _ in 0..10 {
        let atomic = atomic.clone();
        let handle = thread::spawn(move || {
            for _ in 0..100 {
                let value = atomic.load();
                assert_eq!(value.value, 42);
            }
        });
        handles.push(handle);
    }

    for handle in handles {
        handle.join().expect("load thread should complete");
    }
}

#[test]
fn test_load_guard_observes_one_published_snapshot() {
    let initial = Arc::new(TestData {
        value: 0,
        name: "version-0".to_string(),
    });
    let atomic = Arc::new(AtomicRef::new(initial));
    let (ready_sender, ready_receiver) = mpsc::channel();
    let reader_atomic = Arc::clone(&atomic);
    let reader = thread::spawn(move || {
        let initial_snapshot = reader_atomic.load_guard();
        assert_eq!(initial_snapshot.value, 0);
        assert_eq!(initial_snapshot.name, "version-0");
        drop(initial_snapshot);
        if ready_sender.send(()).is_err() {
            return None;
        }
        let deadline = Instant::now() + Duration::from_secs(5);
        loop {
            let snapshot = reader_atomic.load_guard();
            assert_eq!(snapshot.name, format!("version-{}", snapshot.value));
            if snapshot.value == 7 {
                return Some(snapshot.value);
            }
            assert_eq!(snapshot.value, 0, "the single publication has only two versions");
            if Instant::now() >= deadline {
                panic!(
                    "reader did not observe version-7 before deadline; last observed value/name: {}/{}",
                    snapshot.value, snapshot.name
                );
            }
            thread::yield_now();
        }
    });

    match ready_receiver.recv_timeout(Duration::from_secs(5)) {
        Ok(()) => {}
        Err(mpsc::RecvTimeoutError::Disconnected) => {
            drop(ready_receiver);
            let reader_result = reader.join();
            assert!(
                reader_result.is_ok(),
                "snapshot reader disconnected before signaling readiness; reader panicked before sending"
            );
            panic!("snapshot reader disconnected before signaling readiness");
        }
        Err(mpsc::RecvTimeoutError::Timeout) => {
            drop(ready_receiver);
            reader.join().expect("snapshot reader should complete");
            panic!("snapshot reader did not signal readiness before deadline");
        }
    }
    atomic.store(Arc::new(TestData {
        value: 7,
        name: "version-7".to_string(),
    }));
    assert_eq!(reader.join().expect("snapshot reader should complete"), Some(7));
}

#[test]
fn test_swap_updates_value_concurrently() {
    const WRITES: usize = 10;
    let values = (0..=WRITES as i32).map(Arc::new).collect::<Vec<_>>();
    let atomic = Arc::new(AtomicRef::new(Arc::clone(&values[0])));
    let mut handles = vec![];

    for value in values.iter().skip(1) {
        let atomic = atomic.clone();
        let new_value = Arc::clone(value);
        let handle = thread::spawn(move || {
            let old_value = atomic.swap(Arc::clone(&new_value));
            (old_value, new_value)
        });
        handles.push(handle);
    }

    let mut edges = Vec::with_capacity(WRITES);
    for handle in handles {
        let (old, new) = handle.join().expect("swap thread should complete");
        let old_index = *old as usize;
        let new_index = *new as usize;
        assert!(Arc::ptr_eq(&old, &values[old_index]));
        assert!(Arc::ptr_eq(&new, &values[new_index]));
        edges.push((*old, *new));
    }

    let final_value = atomic.load();
    assert!(Arc::ptr_eq(&final_value, &values[*final_value as usize]));
    assert!(has_complete_swap_history(0, &edges, *final_value));
}

#[test]
fn test_swap_history_rejects_disconnected_edges() {
    assert!(!has_complete_swap_history(0, &[(0, 1), (2, 2)], 1));
}

#[test]
fn test_fetch_update_applies_closure_results() {
    let data = Arc::new(10);
    let atomic = AtomicRef::new(data);

    let old = atomic.fetch_update(|current| Arc::new(**current * 2));
    assert_eq!(*old, 10);
    assert_eq!(*atomic.load(), 20);

    // fetch_update returns old value, not new
    let old2 = atomic.fetch_update(|current| Arc::new(**current + 5));
    assert_eq!(*old2, 20); // old value before update
    assert_eq!(*atomic.load(), 25); // new value after update
}

#[test]
fn test_compare_and_set_in_loop() {
    let data = Arc::new(0);
    let atomic = AtomicRef::new(data);

    let mut current = atomic.load();
    for i in 0..10 {
        loop {
            let new_data = Arc::new(i + 1);
            match atomic.compare_set(&current, new_data) {
                Ok(_) => break,
                Err(actual) => current = actual,
            }
        }
        current = Arc::new(i + 1);
    }
    assert_eq!(*atomic.load(), 10);
}

#[test]
fn test_inner_compare_exchange_updates_value() {
    let data = Arc::new(42);
    let atomic = AtomicRef::new(data.clone());

    let current = atomic.inner().load_full();
    let new_data = Arc::new(100);
    let prev = atomic.inner().compare_and_swap(&current, new_data.clone());
    assert!(Arc::ptr_eq(&prev, &current));
    assert_eq!(*atomic.load(), 100);
}

#[test]
fn test_compare_and_set_same_value() {
    let data = Arc::new(42);
    let atomic = AtomicRef::new(data.clone());

    let current = atomic.load();
    assert!(atomic.compare_set(&current, data.clone()).is_ok());
    assert_eq!(*atomic.load(), 42);
}

#[test]
fn test_compare_and_exchange_same_value() {
    let data = Arc::new(42);
    let atomic = AtomicRef::new(data.clone());

    let current = atomic.load();
    let prev = atomic.compare_and_exchange(&current, data.clone());
    assert!(Arc::ptr_eq(&prev, &current));
}

#[test]
fn test_compare_and_set_failure_path() {
    let data1 = Arc::new(42);
    let data2 = Arc::new(100);
    let wrong = Arc::new(999);
    let atomic = AtomicRef::new(data1);

    match atomic.compare_set(&wrong, data2) {
        Ok(_) => panic!("compare_set should reject a non-current reference"),
        Err(actual) => assert_eq!(*actual, 42),
    }
    assert_eq!(*atomic.load(), 42);
}

#[test]
fn test_compare_set_rejects_equal_value_with_different_arc_identity() {
    let stored = Arc::new(42);
    let same_value_but_different_arc = Arc::new(42);
    assert_eq!(*stored, *same_value_but_different_arc);
    assert!(!Arc::ptr_eq(&stored, &same_value_but_different_arc));
    let atomic = AtomicRef::new(Arc::clone(&stored));
    let result = atomic.compare_set(&same_value_but_different_arc, Arc::new(100));
    let returned = result.expect_err("equal contents do not make the Arc identities equal");
    assert!(Arc::ptr_eq(&returned, &stored));
    assert!(Arc::ptr_eq(&atomic.load(), &stored));
}

#[test]
fn test_rejected_candidate_and_guarded_old_value_drop_at_last_release() {
    let old_drops = Arc::new(AtomicUsize::new(0));
    let old = Arc::new(DropTracked {
        drops: Arc::clone(&old_drops),
    });
    let atomic = AtomicRef::new(Arc::clone(&old));
    let guard = atomic.load_guard();
    let wrong = Arc::new(DropTracked {
        drops: Arc::new(AtomicUsize::new(0)),
    });
    let candidate_drops = Arc::new(AtomicUsize::new(0));
    let candidate = Arc::new(DropTracked {
        drops: Arc::clone(&candidate_drops),
    });

    let result = atomic.compare_set(&wrong, candidate);
    let returned_old = result.expect_err("wrong identity must reject the candidate");
    assert_eq!(candidate_drops.load(Ordering::Relaxed), 1);
    assert_eq!(old_drops.load(Ordering::Relaxed), 0);

    atomic.store(Arc::new(DropTracked {
        drops: Arc::new(AtomicUsize::new(0)),
    }));
    drop(old);
    drop(returned_old);
    assert_eq!(old_drops.load(Ordering::Relaxed), 0, "the guard retains the old value");
    drop(guard);
    assert_eq!(old_drops.load(Ordering::Relaxed), 1);
}

#[test]
fn test_inner_compare_exchange_failure() {
    let data = Arc::new(42);
    let atomic = AtomicRef::new(data.clone());

    let wrong = Arc::new(999);
    let new_data = Arc::new(100);
    let prev = atomic.inner().compare_and_swap(&wrong, new_data);
    assert_eq!(**prev, 42);
    assert_eq!(*atomic.load(), 42);
}

#[test]
fn test_compare_and_exchange_success_path() {
    let data1 = Arc::new(42);
    let atomic = AtomicRef::new(data1.clone());

    let current = atomic.load();
    let data2 = Arc::new(100);
    let prev = atomic.compare_and_exchange(&current, data2);

    assert!(Arc::ptr_eq(&prev, &current));
    assert_eq!(*atomic.load(), 100);
}

#[test]
fn test_concurrent_get_and_update_high_contention() {
    let atomic = Arc::new(AtomicRef::new(Arc::new(0)));
    let mut handles = vec![];

    for _ in 0..20 {
        let atomic = atomic.clone();
        let handle = thread::spawn(move || {
            for _ in 0..10 {
                let _ = atomic.fetch_update(|current| Arc::new(**current + 1));
            }
        });
        handles.push(handle);
    }

    for handle in handles {
        handle.join().expect("update thread should complete");
    }

    // Result should be 20 * 10 = 200
    assert_eq!(*atomic.load(), 200);
}
