// =============================================================================
//    Copyright (c) 2025 - 2026 Haixing Hu.
//
//    SPDX-License-Identifier: Apache-2.0
//
//    Licensed under the Apache License, Version 2.0.
// =============================================================================

//! # Internal Atomic Conditional Update Trait
//!
//! Defines ordered conditional updates for primitive integer backends.

#[cfg(test)]
use std::cell::RefCell;
use std::sync::atomic::AtomicI8;
use std::sync::atomic::AtomicI16;
use std::sync::atomic::AtomicI32;
use std::sync::atomic::AtomicI64;
use std::sync::atomic::AtomicIsize;
use std::sync::atomic::AtomicU8;
use std::sync::atomic::AtomicU16;
use std::sync::atomic::AtomicU32;
use std::sync::atomic::AtomicU64;
use std::sync::atomic::AtomicUsize;
use std::sync::atomic::Ordering;

use portable_atomic::AtomicI128;
use portable_atomic::AtomicU128;

#[cfg(test)]
thread_local! {
    static OBSERVATIONS: RefCell<Option<Vec<(Ordering, Ordering, bool)>>> = const { RefCell::new(None) };
    static CAS_DISPATCHES: RefCell<Option<Vec<(bool, Ordering, Ordering, bool)>>> = const { RefCell::new(None) };
}

#[cfg(test)]
pub(crate) fn record_cas_dispatch(
    strong: bool,
    success: Ordering,
    failure: Ordering,
    committed: bool,
) {
    CAS_DISPATCHES.with(|dispatches| {
        if let Some(dispatches) = dispatches.borrow_mut().as_mut() {
            dispatches.push((strong, success, failure, committed));
        }
    });
}

#[cfg(test)]
fn enable_cas_dispatch_observation() {
    CAS_DISPATCHES.with(|dispatches| {
        let mut dispatches = dispatches.borrow_mut();
        assert!(
            dispatches.is_none(),
            "CAS dispatch observation is already active"
        );
        *dispatches = Some(Vec::new());
    });
}

#[cfg(test)]
fn take_cas_dispatches() -> Vec<(bool, Ordering, Ordering, bool)> {
    CAS_DISPATCHES.with(|dispatches| {
        dispatches
            .borrow_mut()
            .as_mut()
            .map(std::mem::take)
            .unwrap_or_default()
    })
}

#[cfg(test)]
fn disable_cas_dispatch_observation() {
    CAS_DISPATCHES.with(|dispatches| *dispatches.borrow_mut() = None);
}

#[cfg(test)]
fn enable_observation() {
    OBSERVATIONS.with(|observations| {
        let mut observations = observations.borrow_mut();
        assert!(observations.is_none(), "atomic update observation is already active");
        *observations = Some(Vec::new());
    });
}

#[cfg(test)]
fn take_observations() -> Vec<(Ordering, Ordering, bool)> {
    OBSERVATIONS.with(|observations| {
        observations
            .borrow_mut()
            .as_mut()
            .map(std::mem::take)
            .unwrap_or_default()
    })
}

#[cfg(test)]
fn record_observation(set_order: Ordering, fetch_order: Ordering, committed: bool) {
    OBSERVATIONS.with(|observations| {
        if let Some(observations) = observations.borrow_mut().as_mut() {
            observations.push((set_order, fetch_order, committed));
        }
    });
}

#[cfg(test)]
fn disable_observation() {
    OBSERVATIONS.with(|observations| *observations.borrow_mut() = None);
}

/// Runs an ordered conditional update on a primitive integer backend.
///
/// Standard-library atomics delegate to their stable `try_update` method.
/// Portable 128-bit atomics use `portable-atomic`'s equivalent `fetch_update`
/// because the standard library does not provide 128-bit integer atomics.
///
/// # Type Parameters
///
/// * `T` - The primitive integer value stored by the backend atomic.
pub(crate) trait AtomicTryUpdate<T> {
    /// Applies `f` and returns the previous value, or the observed value when
    /// `f` rejects the update.
    ///
    /// # Type Parameters
    ///
    /// * `F` - The closure type used to compute a candidate value.
    ///
    /// # Parameters
    ///
    /// * `set_order` - Memory ordering used when the update succeeds.
    /// * `fetch_order` - Memory ordering used when reading or retrying.
    /// * `f` - The retryable callback; Some(candidate) attempts a commit and
    ///   None rejects the observed value.
    ///
    /// # Returns
    ///
    /// `Ok(previous)` when the closure accepts and commits a replacement;
    /// otherwise `Err(observed)` contains the value at the rejected attempt.
    ///
    /// # Errors
    ///
    /// Returns `Err(observed)` when `f` rejects the update. The atomic remains
    /// unchanged in that case.
    fn try_update_with_ordering<F>(&self, set_order: Ordering, fetch_order: Ordering, f: F) -> Result<T, T>
    where
        F: FnMut(T) -> Option<T>;
}

macro_rules! impl_std_atomic_try_update {
    ($($atomic:ty => $value:ty),+ $(,)?) => {
        $(
            impl AtomicTryUpdate<$value> for $atomic {
                #[inline]
                fn try_update_with_ordering<F>(
                    &self,
                    set_order: Ordering,
                    fetch_order: Ordering,
                    f: F,
                ) -> Result<$value, $value>
                where
                    F: FnMut($value) -> Option<$value>,
                {
                    let result = self.try_update(set_order, fetch_order, f);
                    #[cfg(test)]
                    record_observation(set_order, fetch_order, result.is_ok());
                    result
                }
            }
        )+
    };
}

impl_std_atomic_try_update!(
    AtomicI8 => i8,
    AtomicI16 => i16,
    AtomicI32 => i32,
    AtomicI64 => i64,
    AtomicIsize => isize,
    AtomicU8 => u8,
    AtomicU16 => u16,
    AtomicU32 => u32,
    AtomicU64 => u64,
    AtomicUsize => usize,
);

macro_rules! impl_portable_atomic_try_update {
    ($($atomic:ty => $value:ty),+ $(,)?) => {
        $(
            impl AtomicTryUpdate<$value> for $atomic {
                #[inline]
                fn try_update_with_ordering<F>(
                    &self,
                    set_order: Ordering,
                    fetch_order: Ordering,
                    f: F,
                ) -> Result<$value, $value>
                where
                    F: FnMut($value) -> Option<$value>,
                {
                    self.fetch_update(set_order, fetch_order, f)
                }
            }
        )+
    };
}

impl_portable_atomic_try_update!(AtomicI128 => i128, AtomicU128 => u128);

#[cfg(test)]
mod tests {
    use std::panic::AssertUnwindSafe;
    use std::sync::atomic::Ordering;

    use super::disable_cas_dispatch_observation;
    use super::disable_observation;
    use super::enable_cas_dispatch_observation;
    use super::enable_observation;
    use super::take_cas_dispatches;
    use super::take_observations;
    use crate::Atomic;
    use crate::AtomicCount;

    struct ObservationGuard;

    struct CasDispatchObservationGuard;

    impl CasDispatchObservationGuard {
        fn enable() -> Self {
            enable_cas_dispatch_observation();
            Self
        }
    }

    impl Drop for CasDispatchObservationGuard {
        fn drop(&mut self) {
            disable_cas_dispatch_observation();
        }
    }

    impl ObservationGuard {
        fn enable() -> Self {
            enable_observation();
            Self
        }
    }

    impl Drop for ObservationGuard {
        fn drop(&mut self) {
            disable_observation();
        }
    }

    #[test]
    fn test_count_try_dec_delegates_with_acq_rel_acquire_and_commits() {
        let _observation = ObservationGuard::enable();
        let count = AtomicCount::new(1);

        assert_eq!(count.try_dec(), Ok(0));
        assert_eq!(count.load(), 0);
        assert_eq!(take_observations(), vec![(Ordering::AcqRel, Ordering::Acquire, true)]);
    }

    #[test]
    fn test_zero_count_try_dec_does_not_successfully_commit() {
        let _observation = ObservationGuard::enable();
        let count = AtomicCount::new(0);

        assert_eq!(count.try_dec(), Err(0));
        assert_eq!(count.load(), 0);
        assert_eq!(take_observations(), vec![(Ordering::AcqRel, Ordering::Acquire, false)]);
    }

    #[test]
    fn test_update_with_identity_delegates_once_and_commits() {
        let _observation = ObservationGuard::enable();
        let atomic = Atomic::<u64>::new(7);

        assert_eq!(atomic.try_update_with(|value| Ok::<_, ()>((value, value))), Ok(7));
        assert_eq!(atomic.load(), 7);
        assert_eq!(take_observations(), vec![(Ordering::AcqRel, Ordering::Acquire, true)]);
    }

    #[test]
    fn test_observation_scope_reentry_and_unwind_cleanup() {
        let atomic = Atomic::<u64>::new(7);

        assert!(take_observations().is_empty());
        assert_eq!(atomic.fetch_update(|value| value), 7);
        assert!(take_observations().is_empty());

        {
            let _observation = ObservationGuard::enable();
            assert_eq!(atomic.fetch_update(|value| value), 7);

            let reentry = std::panic::catch_unwind(AssertUnwindSafe(ObservationGuard::enable));
            assert!(reentry.is_err());
            assert_eq!(take_observations(), vec![(Ordering::AcqRel, Ordering::Acquire, true)]);
        }

        {
            let _observation = ObservationGuard::enable();
            assert!(take_observations().is_empty());
        }

        let unwind = std::panic::catch_unwind(AssertUnwindSafe(|| {
            let _observation = ObservationGuard::enable();
            assert_eq!(atomic.fetch_update(|value| value), 7);
            panic!("verify observation cleanup during unwinding");
        }));
        assert!(unwind.is_err());

        let _observation = ObservationGuard::enable();
        assert!(take_observations().is_empty());
    }

    #[test]
    fn test_release_try_fetch_update_observes_delegate_orderings_and_results() {
        let _observation = ObservationGuard::enable();
        let atomic = Atomic::<u64>::new(7);
        let update = atomic.rmw(crate::RmwOrder::Release);

        assert_eq!(update.try_fetch_update(|value| Some(value + 1)), Ok(7));
        assert_eq!(update.try_fetch_update(|_| None), Err(8));
        assert_eq!(atomic.load(), 8);
        assert_eq!(
            take_observations(),
            vec![
                (Ordering::Release, Ordering::Relaxed, true),
                (Ordering::Release, Ordering::Relaxed, false),
            ]
        );
    }

    #[test]
    fn test_strong_cas_dispatch_retries_only_with_strong_compare_exchange() {
        let atomic = Atomic::<u64>::new(7);

        {
            let _dispatches = CasDispatchObservationGuard::enable();
            assert_eq!(
                atomic.try_update_with_strong_cas(|_| Err::<(u64, ()), _>("reject")),
                Err("reject")
            );
            assert_eq!(atomic.load(), 7);
            assert!(take_cas_dispatches().is_empty());
        }

        {
            let _dispatches = CasDispatchObservationGuard::enable();
            let panic = std::panic::catch_unwind(AssertUnwindSafe(|| {
                let _ = atomic
                    .try_update_with_strong_cas::<(), (), _>(|_| panic!("callback panic"));
            }));
            assert!(panic.is_err());
            assert_eq!(atomic.load(), 7);
            assert!(take_cas_dispatches().is_empty());
        }

        {
            let _dispatches = CasDispatchObservationGuard::enable();
            assert_eq!(
                atomic.try_update_with_strong_cas(|value| Ok::<_, ()>((value + 1, value))),
                Ok(7)
            );
            assert_eq!(atomic.load(), 8);
            assert_eq!(
                take_cas_dispatches(),
                vec![(true, Ordering::AcqRel, Ordering::Acquire, true)]
            );
        }

        {
            let _dispatches = CasDispatchObservationGuard::enable();
            let mut first_attempt = true;
            assert_eq!(
                atomic.try_update_with_strong_cas(|value| {
                    if first_attempt {
                        first_attempt = false;
                        atomic.store(value + 1);
                    }
                    Ok::<_, ()>((value + 1, value))
                }),
                Ok(9)
            );
            assert_eq!(atomic.load(), 10);
            assert_eq!(
                take_cas_dispatches(),
                vec![
                    (true, Ordering::AcqRel, Ordering::Acquire, false),
                    (true, Ordering::AcqRel, Ordering::Acquire, true),
                ]
            );
        }
    }
}
