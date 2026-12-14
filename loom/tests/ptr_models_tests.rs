// =============================================================================
//    Copyright (c) 2025 - 2026 Haixing Hu.
//
//    SPDX-License-Identifier: Apache-2.0
//
//    Licensed under the Apache License, Version 2.0.
// =============================================================================

use qubit_atomic_loom::{LoomAtomicPtr, Ordering};
use std::ptr;

#[derive(Debug)]
struct Pointee {
    _label: String,
    _payload: Vec<u8>,
}

#[test]
fn test_pointer_wrapper_preserves_addresses_and_slot_contracts() {
    loom::model(|| {
        let mut first = Pointee {
            _label: String::from("first"),
            _payload: vec![1, 2],
        };
        let mut second = Pointee {
            _label: String::from("second"),
            _payload: vec![3, 4],
        };
        let first_ptr = ptr::from_mut(&mut first);
        let second_ptr = ptr::from_mut(&mut second);
        let mut value: LoomAtomicPtr<Pointee> = LoomAtomicPtr::new(ptr::null_mut());

        assert!(value.load().is_null());
        value.store(first_ptr);
        assert!(ptr::eq(value.load(), first_ptr));
        assert!(ptr::eq(value.swap(second_ptr), first_ptr));
        assert!(ptr::eq(value.load(), second_ptr));
        assert_eq!(
            value.compare_exchange(second_ptr, first_ptr),
            Ok(second_ptr)
        );
        assert_eq!(
            value.compare_exchange(second_ptr, ptr::null_mut()),
            Err(first_ptr)
        );
        assert_eq!(value.try_fetch_update(|_| None), Err(first_ptr));
        assert_eq!(
            value.try_update_and_get(|current| {
                if ptr::eq(current, first_ptr) {
                    Some(second_ptr)
                } else {
                    None
                }
            }),
            Ok(second_ptr)
        );
        assert!(ptr::eq(value.load(), second_ptr));

        let raw = value.as_loom_atomic();
        assert!(ptr::eq(raw, value.as_loom_atomic()));
        raw.store(first_ptr, Ordering::Relaxed);
        assert!(ptr::eq(value.load_relaxed(), first_ptr));

        // No modeled thread can access this atomic in this phase, satisfying
        // Loom's unsynchronized-load precondition.
        assert!(ptr::eq(unsafe { value.unsync_load() }, first_ptr));

        value.with_mut(|slot| *slot = second_ptr);
        assert!(ptr::eq(value.load(), second_ptr));
        assert!(ptr::eq(value.into_inner(), second_ptr));
    });
}

#[test]
fn test_raw_loom_pointer_operations_share_wrapper_state() {
    loom::model(|| {
        let mut first = Pointee {
            _label: String::from("raw-first"),
            _payload: vec![5],
        };
        let mut second = Pointee {
            _label: String::from("raw-second"),
            _payload: vec![6],
        };
        let first_ptr = ptr::from_mut(&mut first);
        let second_ptr = ptr::from_mut(&mut second);
        let value: LoomAtomicPtr<Pointee> = LoomAtomicPtr::new(ptr::null_mut());

        let raw = value.as_loom_atomic();
        raw.store(first_ptr, Ordering::Relaxed);
        assert_eq!(
            raw.compare_exchange(first_ptr, second_ptr, Ordering::AcqRel, Ordering::Acquire,),
            Ok(first_ptr)
        );
        assert!(ptr::eq(value.load(), second_ptr));

        #[allow(deprecated)]
        {
            assert!(ptr::eq(
                raw.compare_and_swap(second_ptr, first_ptr, Ordering::AcqRel),
                second_ptr
            ));
        }
        assert!(ptr::eq(value.load(), first_ptr));

        assert_eq!(
            raw.fetch_update(Ordering::AcqRel, Ordering::Acquire, |current| {
                if ptr::eq(current, first_ptr) {
                    Some(second_ptr)
                } else {
                    None
                }
            }),
            Ok(first_ptr)
        );
        assert!(ptr::eq(value.load(), second_ptr));
    });
}
