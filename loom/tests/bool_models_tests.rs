// =============================================================================
//    Copyright (c) 2025 - 2026 Haixing Hu.
//
//    SPDX-License-Identifier: Apache-2.0
//
//    Licensed under the Apache License, Version 2.0.
// =============================================================================

use loom::sync::Arc;
use loom::thread;
use qubit_atomic_loom::LoomAtomicBool;
use qubit_atomic_loom::LoomAtomicUsize;
use qubit_atomic_loom::RmwOrder;

#[test]
fn test_release_or_and_clear_claim_notification_once() {
    loom::model(|| {
        let flag = Arc::new(LoomAtomicBool::new(false));
        let producer_flag = Arc::clone(&flag);
        let producer = thread::spawn(move || producer_flag.rmw(RmwOrder::Release).fetch_or(true));
        let mut consumers = Vec::new();
        for _ in 0..2 {
            let consumer_flag = Arc::clone(&flag);
            consumers.push(thread::spawn(move || consumer_flag.fetch_clear()));
        }

        producer.join().unwrap();
        let mut claimed = 0;
        for consumer in consumers {
            claimed += usize::from(consumer.join().unwrap());
        }
        claimed += usize::from(flag.fetch_clear());
        assert_eq!(claimed, 1);
    });
}

#[test]
fn test_overlapping_release_publications_are_coalesced() {
    loom::model(|| {
        let flag = Arc::new(LoomAtomicBool::new(false));
        let first_flag = Arc::clone(&flag);
        let first = thread::spawn(move || first_flag.rmw(RmwOrder::Release).fetch_or(true));
        let second_flag = Arc::clone(&flag);
        let second = thread::spawn(move || second_flag.rmw(RmwOrder::Release).fetch_or(true));

        let mut prior = [first.join().unwrap(), second.join().unwrap()];
        prior.sort();
        assert_eq!(prior, [false, true]);
        assert!(flag.fetch_clear());
        assert!(!flag.fetch_clear());
    });
}

#[test]
fn test_acquire_load_observes_release_or_payload() {
    loom::model(|| {
        let flag = Arc::new(LoomAtomicBool::new(false));
        let payload = Arc::new(loom::sync::atomic::AtomicUsize::new(0));
        let publisher_flag = Arc::clone(&flag);
        let publisher_payload = Arc::clone(&payload);
        let publisher = thread::spawn(move || {
            publisher_payload.store(1, loom::sync::atomic::Ordering::Relaxed);
            publisher_flag.rmw(RmwOrder::Release).fetch_or(true);
        });
        let consumer_flag = Arc::clone(&flag);
        let consumer_payload = Arc::clone(&payload);
        let consumer = thread::spawn(move || {
            if consumer_flag.load() {
                assert_eq!(consumer_payload.load(loom::sync::atomic::Ordering::Relaxed), 1);
            }
        });

        consumer.join().unwrap();
        publisher.join().unwrap();
    });
}

#[test]
fn test_acqrel_clear_observes_release_or_payload() {
    loom::model(|| {
        let flag = Arc::new(LoomAtomicBool::new(false));
        let payload = Arc::new(loom::sync::atomic::AtomicUsize::new(0));
        let publisher_flag = Arc::clone(&flag);
        let publisher_payload = Arc::clone(&payload);
        let publisher = thread::spawn(move || {
            publisher_payload.store(1, loom::sync::atomic::Ordering::Relaxed);
            publisher_flag.rmw(RmwOrder::Release).fetch_or(true);
        });
        let consumer_flag = Arc::clone(&flag);
        let consumer_payload = Arc::clone(&payload);
        let consumer = thread::spawn(move || {
            if consumer_flag.fetch_clear() {
                assert_eq!(consumer_payload.load(loom::sync::atomic::Ordering::Relaxed), 1);
            }
        });

        consumer.join().unwrap();
        publisher.join().unwrap();
    });
}

#[test]
fn test_conditional_set_has_one_winner() {
    loom::model(|| {
        let flag = Arc::new(LoomAtomicBool::new(false));
        let first_flag = Arc::clone(&flag);
        let first = thread::spawn(move || first_flag.set_if_false(true));
        let second_flag = Arc::clone(&flag);
        let second = thread::spawn(move || second_flag.set_if_false(true));

        let mut results = [first.join().unwrap(), second.join().unwrap()];
        results.sort_by_key(|result| result.is_err());
        assert_eq!(results, [Ok(()), Err(true)]);
        assert!(flag.load());
    });
}

#[test]
fn test_nand_returns_old_value_and_stores_complement_of_conjunction() {
    loom::model(|| {
        for old in [false, true] {
            for value in [false, true] {
                let flag = LoomAtomicBool::new(old);
                assert_eq!(flag.rmw(RmwOrder::Relaxed).fetch_nand(value), old);
                assert_eq!(flag.load(), !(old & value));
            }
        }
    });
}

#[test]
fn test_release_or_and_clear_compose_expected_boolean_state() {
    loom::model(|| {
        let ready = LoomAtomicBool::new(false);
        let count = LoomAtomicUsize::new(0);
        assert_eq!(count.fetch_add(1), 0);
        assert_eq!(count.load(), 1);
        assert!(!ready.rmw(RmwOrder::Release).fetch_or(true));
        assert!(ready.fetch_clear());
        assert!(!ready.load());
    });
}
