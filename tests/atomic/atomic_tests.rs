// =============================================================================
//    Copyright (c) 2025 - 2026 Haixing Hu.
//
//    SPDX-License-Identifier: Apache-2.0
//
//    Licensed under the Apache License, Version 2.0.
// =============================================================================

use std::cell::Cell;
use std::sync::atomic::Ordering;

use qubit_atomic::Atomic;

#[test]
fn test_default_from_debug_display_impls() {
    let bool_default = Atomic::<bool>::default();
    assert!(!bool_default.load());
    let bool_from = Atomic::<bool>::from(true);
    assert_eq!(format!("{bool_from:?}"), "Atomic { value: true }");
    assert_eq!(format!("{bool_from}"), "true");

    let int_default = Atomic::<i32>::default();
    assert_eq!(int_default.load(), 0);
    let int_from = Atomic::<i32>::from(42);
    assert_eq!(format!("{int_from:?}"), "Atomic { value: 42 }");
    assert_eq!(format!("{int_from}"), "42");

    let float_default = Atomic::<f32>::default();
    assert_eq!(float_default.load(), 0.0);
    let float_from = Atomic::<f32>::from(1.5);
    assert_eq!(format!("{float_from:?}"), "Atomic { value: 1.5 }");
    assert_eq!(format!("{float_from}"), "1.5");

    let double_default = Atomic::<f64>::default();
    assert_eq!(double_default.load(), 0.0);
    let double_from = Atomic::<f64>::from(2.5);
    assert_eq!(format!("{double_from:?}"), "Atomic { value: 2.5 }");
    assert_eq!(format!("{double_from}"), "2.5");
}

#[test]
fn test_fetch_update_retry_paths() {
    let bool_atomic = Atomic::<bool>::new(false);
    let bool_raced = Cell::new(false);
    let bool_old = bool_atomic.fetch_update(|current| {
        if !bool_raced.replace(true) {
            bool_atomic.store(!current);
        }
        !current
    });
    assert!(bool_old);
    assert!(!bool_atomic.load());

    let int_atomic = Atomic::<i32>::new(1);
    let int_raced = Cell::new(false);
    let int_old = int_atomic.fetch_update(|current| {
        if !int_raced.replace(true) {
            int_atomic.store(current + 10);
        }
        current * 2
    });
    assert_eq!(int_old, 11);
    assert_eq!(int_atomic.load(), 22);

    let float_atomic = Atomic::<f32>::new(1.0);
    let float_raced = Cell::new(false);
    let float_old = float_atomic.fetch_update(|current| {
        if !float_raced.replace(true) {
            float_atomic.store(current + 10.0);
        }
        current * 2.0
    });
    assert_eq!(float_old, 11.0);
    assert_eq!(float_atomic.load(), 22.0);

    let double_atomic = Atomic::<f64>::new(1.0);
    let double_raced = Cell::new(false);
    let double_old = double_atomic.fetch_update(|current| {
        if !double_raced.replace(true) {
            double_atomic.store(current + 10.0);
        }
        current * 2.0
    });
    assert_eq!(double_old, 11.0);
    assert_eq!(double_atomic.load(), 22.0);
}

#[test]
fn test_update_and_get_retry_paths() {
    let bool_atomic = Atomic::<bool>::new(false);
    let bool_raced = Cell::new(false);
    let bool_new = bool_atomic.update_and_get(|current| {
        if !bool_raced.replace(true) {
            bool_atomic.store(!current);
        }
        !current
    });
    assert!(!bool_new);
    assert!(!bool_atomic.load());

    let int_atomic = Atomic::<i32>::new(1);
    let int_raced = Cell::new(false);
    let int_new = int_atomic.update_and_get(|current| {
        if !int_raced.replace(true) {
            int_atomic.store(current + 10);
        }
        current * 2
    });
    assert_eq!(int_new, 22);
    assert_eq!(int_atomic.load(), 22);

    let float_atomic = Atomic::<f32>::new(1.0);
    let float_raced = Cell::new(false);
    let float_new = float_atomic.update_and_get(|current| {
        if !float_raced.replace(true) {
            float_atomic.store(current + 10.0);
        }
        current * 2.0
    });
    assert_eq!(float_new, 22.0);
    assert_eq!(float_atomic.load(), 22.0);

    let double_atomic = Atomic::<f64>::new(1.0);
    let double_raced = Cell::new(false);
    let double_new = double_atomic.update_and_get(|current| {
        if !double_raced.replace(true) {
            double_atomic.store(current + 10.0);
        }
        current * 2.0
    });
    assert_eq!(double_new, 22.0);
    assert_eq!(double_atomic.load(), 22.0);
}

#[test]
fn test_try_update_success_and_reject_paths() {
    let bool_atomic = Atomic::<bool>::new(false);
    assert_eq!(
        bool_atomic.try_update(|current| (!current).then_some(true)),
        Some(false),
    );
    assert!(bool_atomic.load());
    assert_eq!(bool_atomic.try_update(|current| (!current).then_some(true)), None,);
    assert!(bool_atomic.load());

    let int_atomic = Atomic::<i32>::new(3);
    assert_eq!(
        int_atomic.try_update(|current| (current % 2 == 1).then_some(current + 1)),
        Some(3),
    );
    assert_eq!(int_atomic.load(), 4);
    assert_eq!(
        int_atomic.try_update(|current| (current % 2 == 1).then_some(current + 1)),
        None,
    );
    assert_eq!(int_atomic.load(), 4);

    let float_atomic = Atomic::<f32>::new(1.5);
    assert_eq!(
        float_atomic.try_update(|current| (current > 0.0).then_some(current * 2.0)),
        Some(1.5),
    );
    assert_eq!(float_atomic.load(), 3.0);
    assert_eq!(
        float_atomic.try_update(|current| (current < 0.0).then_some(current * 2.0)),
        None,
    );
    assert_eq!(float_atomic.load(), 3.0);

    let double_atomic = Atomic::<f64>::new(1.5);
    assert_eq!(
        double_atomic.try_update(|current| (current > 0.0).then_some(current * 2.0)),
        Some(1.5),
    );
    assert_eq!(double_atomic.load(), 3.0);
    assert_eq!(
        double_atomic.try_update(|current| (current < 0.0).then_some(current * 2.0)),
        None,
    );
    assert_eq!(double_atomic.load(), 3.0);
}

#[test]
fn test_try_update_and_get_success_and_reject_paths() {
    let bool_atomic = Atomic::<bool>::new(false);
    assert_eq!(
        bool_atomic.try_update_and_get(|current| (!current).then_some(true)),
        Some(true),
    );
    assert!(bool_atomic.load());
    assert_eq!(
        bool_atomic.try_update_and_get(|current| (!current).then_some(true)),
        None,
    );
    assert!(bool_atomic.load());

    let int_atomic = Atomic::<i32>::new(3);
    assert_eq!(
        int_atomic.try_update_and_get(|current| (current % 2 == 1).then_some(current + 1)),
        Some(4),
    );
    assert_eq!(int_atomic.load(), 4);
    assert_eq!(
        int_atomic.try_update_and_get(|current| (current % 2 == 1).then_some(current + 1)),
        None,
    );
    assert_eq!(int_atomic.load(), 4);

    let float_atomic = Atomic::<f32>::new(1.5);
    assert_eq!(
        float_atomic.try_update_and_get(|current| (current > 0.0).then_some(current * 2.0)),
        Some(3.0),
    );
    assert_eq!(float_atomic.load(), 3.0);
    assert_eq!(
        float_atomic.try_update_and_get(|current| (current < 0.0).then_some(current * 2.0)),
        None,
    );
    assert_eq!(float_atomic.load(), 3.0);

    let double_atomic = Atomic::<f64>::new(1.5);
    assert_eq!(
        double_atomic.try_update_and_get(|current| (current > 0.0).then_some(current * 2.0)),
        Some(3.0),
    );
    assert_eq!(double_atomic.load(), 3.0);
    assert_eq!(
        double_atomic.try_update_and_get(|current| (current < 0.0).then_some(current * 2.0)),
        None,
    );
    assert_eq!(double_atomic.load(), 3.0);
}

#[test]
fn test_try_update_retry_paths() {
    let bool_atomic = Atomic::<bool>::new(false);
    let bool_raced = Cell::new(false);
    let bool_old = bool_atomic.try_update(|current| {
        if !bool_raced.replace(true) {
            bool_atomic.store(!current);
        }
        Some(!current)
    });
    assert_eq!(bool_old, Some(true));
    assert!(!bool_atomic.load());

    let int_atomic = Atomic::<i32>::new(1);
    let int_raced = Cell::new(false);
    let int_old = int_atomic.try_update(|current| {
        if !int_raced.replace(true) {
            int_atomic.store(current + 10);
        }
        Some(current * 2)
    });
    assert_eq!(int_old, Some(11));
    assert_eq!(int_atomic.load(), 22);

    let float_atomic = Atomic::<f32>::new(1.0);
    let float_raced = Cell::new(false);
    let float_old = float_atomic.try_update(|current| {
        if !float_raced.replace(true) {
            float_atomic.store(current + 10.0);
        }
        Some(current * 2.0)
    });
    assert_eq!(float_old, Some(11.0));
    assert_eq!(float_atomic.load(), 22.0);

    let double_atomic = Atomic::<f64>::new(1.0);
    let double_raced = Cell::new(false);
    let double_old = double_atomic.try_update(|current| {
        if !double_raced.replace(true) {
            double_atomic.store(current + 10.0);
        }
        Some(current * 2.0)
    });
    assert_eq!(double_old, Some(11.0));
    assert_eq!(double_atomic.load(), 22.0);
}

#[test]
fn test_try_update_and_get_retry_paths() {
    let bool_atomic = Atomic::<bool>::new(false);
    let bool_raced = Cell::new(false);
    let bool_new = bool_atomic.try_update_and_get(|current| {
        if !bool_raced.replace(true) {
            bool_atomic.store(!current);
        }
        Some(!current)
    });
    assert_eq!(bool_new, Some(false));
    assert!(!bool_atomic.load());

    let int_atomic = Atomic::<i32>::new(1);
    let int_raced = Cell::new(false);
    let int_new = int_atomic.try_update_and_get(|current| {
        if !int_raced.replace(true) {
            int_atomic.store(current + 10);
        }
        Some(current * 2)
    });
    assert_eq!(int_new, Some(22));
    assert_eq!(int_atomic.load(), 22);

    let float_atomic = Atomic::<f32>::new(1.0);
    let float_raced = Cell::new(false);
    let float_new = float_atomic.try_update_and_get(|current| {
        if !float_raced.replace(true) {
            float_atomic.store(current + 10.0);
        }
        Some(current * 2.0)
    });
    assert_eq!(float_new, Some(22.0));
    assert_eq!(float_atomic.load(), 22.0);

    let double_atomic = Atomic::<f64>::new(1.0);
    let double_raced = Cell::new(false);
    let double_new = double_atomic.try_update_and_get(|current| {
        if !double_raced.replace(true) {
            double_atomic.store(current + 10.0);
        }
        Some(current * 2.0)
    });
    assert_eq!(double_new, Some(22.0));
    assert_eq!(double_atomic.load(), 22.0);
}

macro_rules! assert_retry_then_reject {
    ($method:ident, $type:ty, $initial:expr, $raced:expr, $candidate:expr) => {{
        let atomic = Atomic::<$type>::new($initial);
        let mut history = Vec::new();
        let result = atomic.$method(|current| {
            history.push(current);
            if history.len() == 1 {
                atomic.store($raced);
                Some($candidate)
            } else {
                None
            }
        });

        assert_eq!(history, [$initial, $raced]);
        assert_eq!(result, None);
        assert_eq!(atomic.load(), $raced);
    }};
}

#[test]
fn test_try_update_retry_then_reject() {
    assert_retry_then_reject!(try_update, i32, 1, 7, 2);
    assert_retry_then_reject!(try_update, u128, 1, 7, 2);
    assert_retry_then_reject!(try_update, bool, false, true, true);
    assert_retry_then_reject!(try_update, f32, 1.0, 7.0, 2.0);
    assert_retry_then_reject!(try_update, f64, 1.0, 7.0, 2.0);
}

#[test]
fn test_try_update_and_get_retry_then_reject() {
    assert_retry_then_reject!(try_update_and_get, i32, 1, 7, 2);
    assert_retry_then_reject!(try_update_and_get, u128, 1, 7, 2);
    assert_retry_then_reject!(try_update_and_get, bool, false, true, true);
    assert_retry_then_reject!(try_update_and_get, f32, 1.0, 7.0, 2.0);
    assert_retry_then_reject!(try_update_and_get, f64, 1.0, 7.0, 2.0);
}

#[test]
fn test_update_closures_accept_fn_mut() {
    {
        let atomic = Atomic::<i32>::new(1);
        let mut calls = 0;
        let old = atomic.fetch_update(|current| {
            calls += 1;
            current + 1
        });
        assert_eq!(old, 1, "fetch_update must return the documented value");
        assert_eq!(atomic.load(), 2, "fetch_update must commit the candidate");
        assert!(calls >= 1, "fetch_update must invoke the FnMut closure");
    }
    {
        let atomic = Atomic::<i32>::new(1);
        let mut calls = 0;
        let new = atomic.update_and_get(|current| {
            calls += 1;
            current + 1
        });
        assert_eq!(new, 2, "update_and_get must return the documented value");
        assert_eq!(atomic.load(), 2, "update_and_get must commit the candidate");
        assert!(calls >= 1, "update_and_get must invoke the FnMut closure");
    }
    {
        let atomic = Atomic::<i32>::new(1);
        let mut calls = 0;
        let old = atomic.try_update(|current| {
            calls += 1;
            Some(current + 1)
        });
        assert_eq!(old, Some(1), "try_update must return the documented value");
        assert_eq!(atomic.load(), 2, "try_update must commit the candidate");
        assert!(calls >= 1, "try_update must invoke the FnMut closure");
    }
    {
        let atomic = Atomic::<i32>::new(1);
        let mut calls = 0;
        let new = atomic.try_update_and_get(|current| {
            calls += 1;
            Some(current + 1)
        });
        assert_eq!(new, Some(2), "try_update_and_get must return the documented value");
        assert_eq!(atomic.load(), 2, "try_update_and_get must commit the candidate");
        assert!(calls >= 1, "try_update_and_get must invoke the FnMut closure");
    }
    {
        let atomic = Atomic::<i32>::new(1);
        let mut calls = 0;
        let old = atomic.fetch_accumulate(2, |current, value| {
            calls += 1;
            current + value
        });
        assert_eq!(old, 1, "fetch_accumulate must return the documented value");
        assert_eq!(atomic.load(), 3, "fetch_accumulate must commit the candidate");
        assert!(calls >= 1, "fetch_accumulate must invoke the FnMut closure");
    }
    {
        let atomic = Atomic::<i32>::new(1);
        let mut calls = 0;
        let new = atomic.accumulate_and_get(2, |current, value| {
            calls += 1;
            current + value
        });
        assert_eq!(new, 3, "accumulate_and_get must return the documented value");
        assert_eq!(atomic.load(), 3, "accumulate_and_get must commit the candidate");
        assert!(calls >= 1, "accumulate_and_get must invoke the FnMut closure");
    }
}

#[test]
fn test_f32_compare_exchange_uses_raw_bits() {
    let atomic = Atomic::<f32>::new(-0.0);

    assert_ne!(0.0f32.to_bits(), (-0.0f32).to_bits());
    assert!(atomic.compare_set(0.0, 1.0).is_err());

    let prev = atomic.compare_and_exchange(0.0, 1.0);
    assert_eq!(prev, 0.0);
    assert_eq!(prev.to_bits(), (-0.0f32).to_bits());
    assert_eq!(atomic.load().to_bits(), (-0.0f32).to_bits());
}

#[test]
fn test_f64_compare_exchange_uses_raw_bits() {
    let atomic = Atomic::<f64>::new(-0.0);

    assert_ne!(0.0f64.to_bits(), (-0.0f64).to_bits());
    assert!(atomic.compare_set(0.0, 1.0).is_err());

    let prev = atomic.compare_and_exchange(0.0, 1.0);
    assert_eq!(prev, 0.0);
    assert_eq!(prev.to_bits(), (-0.0f64).to_bits());
    assert_eq!(atomic.load().to_bits(), (-0.0f64).to_bits());
}

#[test]
fn test_inner_backends() {
    let flag = Atomic::<bool>::new(false);
    assert!(!flag.inner().load(Ordering::Acquire));

    let number = Atomic::<i32>::new(42);
    assert_eq!(number.inner().load(Ordering::Acquire), 42);
}
