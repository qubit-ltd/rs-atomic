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

use qubit_atomic::Atomic;

use super::support::DropTracked;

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
        bool_atomic.try_fetch_update(|current| (!current).then_some(true)),
        Ok(false),
    );
    assert!(bool_atomic.load());
    assert_eq!(
        bool_atomic.try_fetch_update(|current| (!current).then_some(true)),
        Err(true),
    );
    assert!(bool_atomic.load());

    let int_atomic = Atomic::<i32>::new(3);
    assert_eq!(
        int_atomic.try_fetch_update(|current| (current % 2 == 1).then_some(current + 1)),
        Ok(3),
    );
    assert_eq!(int_atomic.load(), 4);
    assert_eq!(
        int_atomic.try_fetch_update(|current| (current % 2 == 1).then_some(current + 1)),
        Err(4),
    );
    assert_eq!(int_atomic.load(), 4);

    let float_atomic = Atomic::<f32>::new(1.5);
    assert_eq!(
        float_atomic.try_fetch_update(|current| (current > 0.0).then_some(current * 2.0)),
        Ok(1.5),
    );
    assert_eq!(float_atomic.load(), 3.0);
    assert_eq!(
        float_atomic.try_fetch_update(|current| (current < 0.0).then_some(current * 2.0)),
        Err(3.0),
    );
    assert_eq!(float_atomic.load(), 3.0);

    let double_atomic = Atomic::<f64>::new(1.5);
    assert_eq!(
        double_atomic.try_fetch_update(|current| (current > 0.0).then_some(current * 2.0)),
        Ok(1.5),
    );
    assert_eq!(double_atomic.load(), 3.0);
    assert_eq!(
        double_atomic.try_fetch_update(|current| (current < 0.0).then_some(current * 2.0)),
        Err(3.0),
    );
    assert_eq!(double_atomic.load(), 3.0);
}

#[test]
fn test_try_update_and_get_success_and_reject_paths() {
    let bool_atomic = Atomic::<bool>::new(false);
    assert_eq!(
        bool_atomic.try_update_and_get(|current| (!current).then_some(true)),
        Ok(true),
    );
    assert!(bool_atomic.load());
    assert_eq!(
        bool_atomic.try_update_and_get(|current| (!current).then_some(true)),
        Err(true),
    );
    assert!(bool_atomic.load());

    let int_atomic = Atomic::<i32>::new(3);
    assert_eq!(
        int_atomic.try_update_and_get(|current| (current % 2 == 1).then_some(current + 1)),
        Ok(4),
    );
    assert_eq!(int_atomic.load(), 4);
    assert_eq!(
        int_atomic.try_update_and_get(|current| (current % 2 == 1).then_some(current + 1)),
        Err(4),
    );
    assert_eq!(int_atomic.load(), 4);

    let float_atomic = Atomic::<f32>::new(1.5);
    assert_eq!(
        float_atomic.try_update_and_get(|current| (current > 0.0).then_some(current * 2.0)),
        Ok(3.0),
    );
    assert_eq!(float_atomic.load(), 3.0);
    assert_eq!(
        float_atomic.try_update_and_get(|current| (current < 0.0).then_some(current * 2.0)),
        Err(3.0),
    );
    assert_eq!(float_atomic.load(), 3.0);

    let double_atomic = Atomic::<f64>::new(1.5);
    assert_eq!(
        double_atomic.try_update_and_get(|current| (current > 0.0).then_some(current * 2.0)),
        Ok(3.0),
    );
    assert_eq!(double_atomic.load(), 3.0);
    assert_eq!(
        double_atomic.try_update_and_get(|current| (current < 0.0).then_some(current * 2.0)),
        Err(3.0),
    );
    assert_eq!(double_atomic.load(), 3.0);
}

#[test]
fn test_try_update_retry_paths() {
    let bool_atomic = Atomic::<bool>::new(false);
    let bool_raced = Cell::new(false);
    let bool_old = bool_atomic.try_fetch_update(|current| {
        if !bool_raced.replace(true) {
            bool_atomic.store(!current);
        }
        Some(!current)
    });
    assert_eq!(bool_old, Ok(true));
    assert!(!bool_atomic.load());

    let int_atomic = Atomic::<i32>::new(1);
    let int_raced = Cell::new(false);
    let int_old = int_atomic.try_fetch_update(|current| {
        if !int_raced.replace(true) {
            int_atomic.store(current + 10);
        }
        Some(current * 2)
    });
    assert_eq!(int_old, Ok(11));
    assert_eq!(int_atomic.load(), 22);

    let float_atomic = Atomic::<f32>::new(1.0);
    let float_raced = Cell::new(false);
    let float_old = float_atomic.try_fetch_update(|current| {
        if !float_raced.replace(true) {
            float_atomic.store(current + 10.0);
        }
        Some(current * 2.0)
    });
    assert_eq!(float_old, Ok(11.0));
    assert_eq!(float_atomic.load(), 22.0);

    let double_atomic = Atomic::<f64>::new(1.0);
    let double_raced = Cell::new(false);
    let double_old = double_atomic.try_fetch_update(|current| {
        if !double_raced.replace(true) {
            double_atomic.store(current + 10.0);
        }
        Some(current * 2.0)
    });
    assert_eq!(double_old, Ok(11.0));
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
    assert_eq!(bool_new, Ok(false));
    assert!(!bool_atomic.load());

    let int_atomic = Atomic::<i32>::new(1);
    let int_raced = Cell::new(false);
    let int_new = int_atomic.try_update_and_get(|current| {
        if !int_raced.replace(true) {
            int_atomic.store(current + 10);
        }
        Some(current * 2)
    });
    assert_eq!(int_new, Ok(22));
    assert_eq!(int_atomic.load(), 22);

    let float_atomic = Atomic::<f32>::new(1.0);
    let float_raced = Cell::new(false);
    let float_new = float_atomic.try_update_and_get(|current| {
        if !float_raced.replace(true) {
            float_atomic.store(current + 10.0);
        }
        Some(current * 2.0)
    });
    assert_eq!(float_new, Ok(22.0));
    assert_eq!(float_atomic.load(), 22.0);

    let double_atomic = Atomic::<f64>::new(1.0);
    let double_raced = Cell::new(false);
    let double_new = double_atomic.try_update_and_get(|current| {
        if !double_raced.replace(true) {
            double_atomic.store(current + 10.0);
        }
        Some(current * 2.0)
    });
    assert_eq!(double_new, Ok(22.0));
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
        assert_eq!(result, Err($raced));
        assert_eq!(atomic.load(), $raced);
    }};
}

#[test]
fn test_try_update_retry_then_reject() {
    assert_retry_then_reject!(try_fetch_update, i32, 1, 7, 2);
    assert_retry_then_reject!(try_fetch_update, u128, 1, 7, 2);
    assert_retry_then_reject!(try_fetch_update, bool, false, true, true);
    assert_retry_then_reject!(try_fetch_update, f32, 1.0, 7.0, 2.0);
    assert_retry_then_reject!(try_fetch_update, f64, 1.0, 7.0, 2.0);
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
        let old = atomic.try_fetch_update(|current| {
            calls += 1;
            Some(current + 1)
        });
        assert_eq!(old, Ok(1), "try_fetch_update must return the documented value");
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
        assert_eq!(new, Ok(2), "try_update_and_get must return the documented value");
        assert_eq!(atomic.load(), 2, "try_update_and_get must commit the candidate");
        assert!(calls >= 1, "try_update_and_get must invoke the FnMut closure");
    }
    {
        let atomic = Atomic::<i32>::new(1);
        let mut calls = 0;
        let old = atomic.fetch_update(|current| {
            calls += 1;
            current + 2
        });
        assert_eq!(old, 1, "fetch_accumulate must return the documented value");
        assert_eq!(atomic.load(), 3, "fetch_accumulate must commit the candidate");
        assert!(calls >= 1, "fetch_accumulate must invoke the FnMut closure");
    }
    {
        let atomic = Atomic::<i32>::new(1);
        let mut calls = 0;
        let new = atomic.update_and_get(|current| {
            calls += 1;
            current + 2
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
    assert!(!flag.as_std_atomic().load(std::sync::atomic::Ordering::Acquire));

    let number = Atomic::<i32>::new(42);
    assert_eq!(number.as_std_atomic().load(std::sync::atomic::Ordering::Acquire), 42);
}

#[test]
fn test_update_returns_only_committed_result() {
    let atomic = Atomic::new(3_u64);
    let drops = Arc::new(AtomicUsize::new(0));
    let mut calls = 0;
    let mut first = true;
    let result = atomic.try_update_with(|previous| {
        assert_eq!(drops.load(Ordering::Relaxed), calls);
        calls += 1;
        if first {
            first = false;
            assert_eq!(previous, 3);
            atomic.store(8);
        }
        Ok::<_, ()>((
            previous + 1,
            (
                previous..previous + 1,
                DropTracked {
                    drops: Arc::clone(&drops),
                },
            ),
        ))
    });
    assert!(calls >= 2);
    let (range, marker) = result.unwrap();
    assert_eq!(range, 8..9);
    assert_eq!(atomic.load(), 9);
    assert_eq!(atomic.try_fetch_update(|_| None), Err(9));
    assert_eq!(atomic.try_update_and_get(|v| v.checked_add(1)), Ok(10));
    assert_eq!(drops.load(Ordering::Relaxed), calls - 1);
    drop(marker);
    assert_eq!(drops.load(Ordering::Relaxed), calls);

    let atomic = Atomic::new(3_u64);
    let drops = Arc::new(AtomicUsize::new(0));
    let mut calls = 0;
    let mut first = true;
    let result = atomic.rmw(qubit_atomic::RmwOrder::Release).try_update_with(|previous| {
        assert_eq!(drops.load(Ordering::Relaxed), calls);
        calls += 1;
        if first {
            first = false;
            assert_eq!(previous, 3);
            atomic.store(8);
        }
        Ok::<_, ()>((
            previous + 1,
            (
                previous..previous + 1,
                DropTracked {
                    drops: Arc::clone(&drops),
                },
            ),
        ))
    });
    assert!(calls >= 2);
    let (range, marker) = result.unwrap();
    assert_eq!(range, 8..9);
    assert_eq!(atomic.load(), 9);
    assert_eq!(drops.load(Ordering::Relaxed), calls - 1);
    drop(marker);
    assert_eq!(drops.load(Ordering::Relaxed), calls);
}

#[test]
fn test_update_with_rejects_without_committing() {
    let atomic = Atomic::<u64>::new(5);
    let result = atomic.try_update_with(|value| Err::<(u64, String), _>(format!("rejected {value}")));
    assert_eq!(result, Err("rejected 5".to_owned()));
    assert_eq!(atomic.load(), 5);
}

#[test]
fn test_update_with_returns_non_copy_result_and_error() {
    let atomic = Atomic::<u64>::new(5);
    let result = atomic.try_update_with(|value| Ok::<_, String>((value + 1, vec![value, value + 1])));
    assert_eq!(result, Ok(vec![5, 6]));
    assert_eq!(atomic.load(), 6);

    let error = atomic.try_update_with(|value| Err::<(u64, Vec<u64>), _>(vec![value]));
    assert_eq!(error, Err(vec![6]));
    assert_eq!(atomic.load(), 6);
}

#[test]
fn test_update_with_commits_equal_candidate() {
    let atomic = Atomic::<u64>::new(7);
    let result = atomic.try_update_with(|value| Ok::<_, ()>((value, value.to_string())));
    assert_eq!(result, Ok("7".to_owned()));
    assert_eq!(atomic.load(), 7);
}

#[test]
fn test_update_with_panic_does_not_commit_candidate() {
    let atomic = Atomic::<u64>::new(7);
    let panic = std::panic::catch_unwind(|| {
        let _ = atomic.try_update_with(|_| -> Result<(u64, ()), ()> { panic!("callback panic") });
    });
    assert!(panic.is_err());
    assert_eq!(atomic.load(), 7);
}

#[test]
fn test_strong_cas_update_recomputes_after_conflict_and_returns_committed_output() {
    let atomic = Atomic::<u64>::new(7);
    let calls = Cell::new(0);
    let mut conflict = false;

    let result = atomic.try_update_with_strong_cas(|value| {
        calls.set(calls.get() + 1);
        if !conflict {
            conflict = true;
            atomic.store(20);
        }
        Ok::<_, ()>((value + 1, value * 10))
    });

    assert_eq!(calls.get(), 2);
    assert_eq!(result, Ok(200));
    assert_eq!(atomic.load(), 21);
}

#[test]
fn test_strong_cas_update_rejects_immediately_without_writing() {
    let atomic = Atomic::<u64>::new(7);
    let calls = Cell::new(0);

    let result = atomic.try_update_with_strong_cas(|value| {
        calls.set(calls.get() + 1);
        Err::<(u64, ()), _>(format!("rejected {value}"))
    });

    assert_eq!(calls.get(), 1);
    assert_eq!(result, Err("rejected 7".to_owned()));
    assert_eq!(atomic.load(), 7);
}

#[test]
fn test_strong_cas_update_panic_does_not_commit_candidate() {
    let atomic = Atomic::<u64>::new(7);
    let panic = std::panic::catch_unwind(|| {
        let _ = atomic.try_update_with_strong_cas(|_| -> Result<(u64, ()), ()> {
            panic!("callback panic")
        });
    });

    assert!(panic.is_err());
    assert_eq!(atomic.load(), 7);
}

#[test]
fn test_update_with_preserves_committed_float_bits() {
    let atomic = Atomic::<f64>::new(1.0);
    let candidate = f64::from_bits(0x7ff8_0000_0000_0042);
    let result = atomic.try_update_with(|value| Ok::<_, ()>((candidate, value.to_bits())));
    assert_eq!(result, Ok(1.0f64.to_bits()));
    assert_eq!(atomic.load().to_bits(), candidate.to_bits());
}

#[test]
fn test_rmw_update_methods_use_view_ordering() {
    let atomic = Atomic::<u64>::new(1);
    assert_eq!(atomic.relaxed().fetch_update(|value| value + 1), 1);
    assert_eq!(atomic.seq_cst().update_and_get(|value| value + 1), 3);
    assert_eq!(atomic.rmw(qubit_atomic::RmwOrder::AcqRel).try_fetch_update(Some), Ok(3));
    assert_eq!(atomic.relaxed().try_update_and_get(|value| Some(value + 1)), Ok(4));
    assert_eq!(
        atomic
            .seq_cst()
            .try_update_with(|value| Ok::<_, ()>((value + 1, value))),
        Ok(4)
    );
    assert_eq!(atomic.load(), 5);
}
