// =============================================================================
//    Copyright (c) 2025 - 2026 Haixing Hu.
//
//    SPDX-License-Identifier: Apache-2.0
//
//    Licensed under the Apache License, Version 2.0.
// =============================================================================

use std::cell::Cell;
use std::cell::RefCell;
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

struct DropCounter {
    drops: Arc<AtomicUsize>,
}

impl Drop for DropCounter {
    fn drop(&mut self) {
        self.drops.fetch_add(1, Ordering::Relaxed);
    }
}

struct TrackedSnapshot {
    value: usize,
    drops: Arc<AtomicUsize>,
}

impl Drop for TrackedSnapshot {
    fn drop(&mut self) {
        self.drops.fetch_add(1, Ordering::Relaxed);
    }
}

#[test]
fn test_guard_keeps_original_identity() {
    let reference = AtomicRef::from_value(1_u64);
    let guard = reference.load_guard();
    let old = reference.swap(Arc::new(1));
    let observed = reference.compare_exchange(guard.as_arc(), Arc::new(2)).unwrap_err();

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
fn test_guard_debug_formats_retained_snapshot_after_replacement() {
    let reference = AtomicRef::from_value(TestData {
        value: 4,
        name: "version-4".to_string(),
    });
    let guard = reference.load_guard();
    reference.store(Arc::new(TestData {
        value: 5,
        name: "version-5".to_string(),
    }));

    assert_eq!(format!("{guard:?}"), "TestData { value: 4, name: \"version-4\" }");
    assert_eq!(reference.load().value, 5);
}

#[test]
fn test_compare_exchange_rejects_stale_guard_and_returns_observation() {
    let reference = AtomicRef::from_value(1);
    let guard = reference.load_guard();
    let published = Arc::new(2);
    reference.store(Arc::clone(&published));

    let observed = reference.compare_exchange(guard.as_arc(), Arc::new(3)).unwrap_err();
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

    let previous = reference.compare_exchange(&snapshot, Arc::clone(&replacement)).unwrap();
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
    let result = reference.try_update_with(|current| Ok::<_, &'static str>((Arc::new(**current + 5), "committed")));
    assert_eq!(result, Ok("committed"));
    assert_eq!(*reference.load(), 15);

    let rejected = reference.try_update_with(|_| Err::<(Arc<i32>, ()), _>("no"));
    assert_eq!(rejected, Err("no"));
    assert_eq!(*reference.load(), 15);
}

#[test]
fn test_try_update_with_rejection_releases_retired_snapshot() {
    let drops = Arc::new(AtomicUsize::new(0));
    let initial = Arc::new(TrackedSnapshot {
        value: 1,
        drops: Arc::clone(&drops),
    });
    let initial_weak = Arc::downgrade(&initial);
    let atomic = AtomicRef::new(Arc::clone(&initial));
    drop(initial);

    let replacement = Arc::new(TrackedSnapshot {
        value: 2,
        drops: Arc::clone(&drops),
    });
    let result = atomic.try_update_with(|current| {
        assert_eq!(current.value, 1);
        assert!(
            initial_weak
                .upgrade()
                .is_some_and(|snapshot| Arc::ptr_eq(current, &snapshot))
        );

        atomic.store(Arc::clone(&replacement));
        assert!(Arc::ptr_eq(&atomic.load(), &replacement));
        assert_eq!(drops.load(Ordering::Relaxed), 0);

        Err::<(Arc<TrackedSnapshot>, ()), _>("rejected after replacement")
    });

    assert_eq!(result, Err("rejected after replacement"));
    assert!(Arc::ptr_eq(&atomic.load(), &replacement));
    assert!(initial_weak.upgrade().is_none());
    assert_eq!(drops.load(Ordering::Relaxed), 1);
}

#[test]
fn test_try_update_with_drops_failed_round_and_returns_committed_result() {
    let snapshot_drops = Arc::new(AtomicUsize::new(0));
    let initial = Arc::new(TrackedSnapshot {
        value: 1,
        drops: Arc::clone(&snapshot_drops),
    });
    let competing = Arc::new(TrackedSnapshot {
        value: 11,
        drops: Arc::clone(&snapshot_drops),
    });
    let atomic = AtomicRef::new(Arc::clone(&initial));
    drop(initial);
    let calls = Cell::new(0);
    let failed_result_drops = Arc::new(AtomicUsize::new(0));
    let successful_result_drops = Arc::new(AtomicUsize::new(0));
    let failed_candidate_drops = Arc::new(AtomicUsize::new(0));
    let failed_candidate_weak = RefCell::new(None);
    let successful_candidate = Arc::new(TrackedSnapshot {
        value: 12,
        drops: Arc::clone(&snapshot_drops),
    });
    let successful_candidate_weak = Arc::downgrade(&successful_candidate);
    let returned = atomic.try_update_with(|current| {
        calls.set(calls.get() + 1);
        if calls.get() == 1 {
            atomic.store(Arc::clone(&competing));
            let result = Arc::new(DropCounter {
                drops: Arc::clone(&failed_result_drops),
            });
            let candidate = Arc::new(TrackedSnapshot {
                value: 12,
                drops: Arc::clone(&failed_candidate_drops),
            });
            *failed_candidate_weak.borrow_mut() = Some(Arc::downgrade(&candidate));
            Ok::<_, ()>((candidate, result))
        } else {
            assert!(Arc::ptr_eq(current, &competing));
            assert!(
                failed_candidate_weak
                    .borrow()
                    .as_ref()
                    .expect("first round stores failed candidate identity")
                    .upgrade()
                    .is_none()
            );
            assert_eq!(failed_candidate_drops.load(Ordering::Relaxed), 1);
            assert_eq!(failed_result_drops.load(Ordering::Relaxed), 1);
            assert_eq!(snapshot_drops.load(Ordering::Relaxed), 1);
            let result = Arc::new(DropCounter {
                drops: Arc::clone(&successful_result_drops),
            });
            Ok((Arc::clone(&successful_candidate), result))
        }
    });

    assert_eq!(calls.get(), 2);
    let returned = returned.expect("second callback commits");
    assert_eq!(failed_result_drops.load(Ordering::Relaxed), 1);
    assert_eq!(successful_result_drops.load(Ordering::Relaxed), 0);
    assert!(successful_candidate_weak.upgrade().is_some());
    assert!(Arc::ptr_eq(&atomic.load(), &successful_candidate));
    assert_eq!(atomic.load().value, 12);
    drop(returned);
    assert_eq!(successful_result_drops.load(Ordering::Relaxed), 1);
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
    let observed = reference.compare_exchange(&unrelated, Arc::new(Some(1))).unwrap_err();

    assert!(Arc::ptr_eq(&observed, guard.as_arc()));
    assert!(reference.compare_exchange(guard.as_arc(), Arc::new(Some(2))).is_ok());
}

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
fn test_compare_exchange_candidate_drop_panic_keeps_original_reference() {
    let current = Arc::new(DropPanicOnce::inert("current"));
    let wrong = Arc::new(DropPanicOnce::inert("wrong"));
    let atomic = AtomicRef::new(Arc::clone(&current));
    let (candidate, disarm) = DropPanicOnce::armed("failed candidate");
    let candidate = Arc::new(candidate);

    let result = catch_unwind(AssertUnwindSafe(|| {
        let _ = atomic.compare_exchange(&wrong, candidate);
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
fn test_successful_updates_unwind_when_retired_snapshot_drop_panics() {
    type Update = fn(&AtomicRef<DropPanicOnce>, &Arc<DropPanicOnce>);
    let updates: [(&str, Update); 3] = [
        ("update_and_get", |atomic, candidate| {
            let _ = atomic.update_and_get(|_| Arc::clone(candidate));
        }),
        ("try_update_and_get", |atomic, candidate| {
            let _ = atomic.try_update_and_get(|_| Some(Arc::clone(candidate)));
        }),
        ("try_update_with", |atomic, candidate| {
            let _ = atomic.try_update_with(|_| Ok::<_, ()>((Arc::clone(candidate), "committed")));
        }),
    ];

    for (name, update) in updates {
        let (old, disarm) = DropPanicOnce::armed("retired snapshot");
        let atomic = AtomicRef::from_value(old);
        let candidate = Arc::new(DropPanicOnce::inert("candidate"));
        let result = catch_unwind(AssertUnwindSafe(|| update(&atomic, &candidate)));

        disarm.store(false, Ordering::SeqCst);
        assert_eq!(panic_source(&result), Some("retired snapshot"), "{name}");
        assert!(Arc::ptr_eq(&atomic.load(), &candidate), "{name}");
    }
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
        let _ = atomic.try_fetch_update(move |_| {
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
fn test_try_update_rejected_snapshot_retains_old_value_until_error_is_dropped() {
    let (initial, disarm) = DropPanicOnce::armed("rejected try_update snapshot");
    let initial = Arc::new(initial);
    let replacement = Arc::new(DropPanicOnce::inert("replacement"));
    let atomic = AtomicRef::new(initial);

    let result = catch_unwind(AssertUnwindSafe(|| {
        let observed = atomic
            .try_fetch_update(|_| {
                atomic.store(Arc::clone(&replacement));
                None
            })
            .err()
            .expect("rejection returns the snapshot");
        assert!(disarm.load(Ordering::SeqCst));
        assert_eq!(observed.source, "rejected try_update snapshot");
        drop(observed);
    }));

    disarm.store(false, Ordering::SeqCst);
    assert_eq!(panic_source(&result), Some("rejected try_update snapshot"));
    assert!(Arc::ptr_eq(&atomic.load(), &replacement));
}

#[test]
fn test_try_update_and_get_rejected_snapshot_retains_old_value_until_error_is_dropped() {
    let (initial, disarm) = DropPanicOnce::armed("rejected try_update_and_get snapshot");
    let initial = Arc::new(initial);
    let replacement = Arc::new(DropPanicOnce::inert("replacement"));
    let atomic = AtomicRef::new(initial);

    let result = catch_unwind(AssertUnwindSafe(|| {
        let observed = atomic
            .try_update_and_get(|_| {
                atomic.store(Arc::clone(&replacement));
                None
            })
            .err()
            .expect("rejection returns the snapshot");
        assert!(disarm.load(Ordering::SeqCst));
        assert_eq!(observed.source, "rejected try_update_and_get snapshot");
        drop(observed);
    }));

    disarm.store(false, Ordering::SeqCst);
    assert_eq!(panic_source(&result), Some("rejected try_update_and_get snapshot"));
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
fn test_try_update_retries_then_rejects_after_deterministic_race() {
    let atomic = AtomicRef::new(Arc::new(1));
    let calls = Cell::new(0);
    let result = atomic.try_fetch_update(|current| {
        calls.set(calls.get() + 1);
        if calls.get() == 1 {
            atomic.store(Arc::new(**current + 10));
            Some(Arc::new(**current + 100))
        } else {
            None
        }
    });

    assert!(result.is_err(), "the retried callback rejects the update");
    assert_eq!(calls.get(), 2, "the store in the first callback forces a retry");
    assert_eq!(*atomic.load(), 11, "the competing publication remains installed");
}

#[test]
fn test_try_update_reference_retries_then_rejects_after_deterministic_race() {
    let initial = Arc::new(1);
    let competing = Arc::new(11);
    let atomic = AtomicRef::new(Arc::clone(&initial));
    let calls = Cell::new(0);

    let result = atomic.try_fetch_update(|current| {
        calls.set(calls.get() + 1);
        if calls.get() == 1 {
            atomic.store(Arc::clone(&competing));
            Some(Arc::new(**current + 100))
        } else {
            assert!(Arc::ptr_eq(current, &competing));
            None
        }
    });

    assert!(result.is_err());
    assert_eq!(calls.get(), 2);
    assert!(matches!(&result, Err(observed) if Arc::ptr_eq(observed, &competing)));
    assert!(Arc::ptr_eq(&atomic.load(), &competing));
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

    assert!(result.is_err());
    assert_eq!(calls.get(), 2);
    assert!(matches!(&result, Err(observed) if Arc::ptr_eq(observed, &competing)));
    assert!(Arc::ptr_eq(&atomic.load(), &competing));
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

    let result = atomic.compare_exchange(&wrong, candidate);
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
