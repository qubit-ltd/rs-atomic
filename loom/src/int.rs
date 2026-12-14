// =============================================================================
//    Copyright (c) 2025 - 2026 Haixing Hu.
//
//    SPDX-License-Identifier: Apache-2.0
//
//    Licensed under the Apache License, Version 2.0.
// =============================================================================

//! Integer atomic wrappers and ordered views.

use crate::common::common_atomic;

#[cfg(test)]
std::thread_local! {
    static NATIVE_FETCH_ADD: std::cell::Cell<Option<(crate::Ordering, usize)>> = const { std::cell::Cell::new(None) };
}

#[cfg(test)]
fn record_native_fetch_add(ordering: crate::Ordering) {
    NATIVE_FETCH_ADD.with(|record| {
        if let Some((_, calls)) = record.get() {
            record.set(Some((ordering, calls + 1)));
        }
    });
}

macro_rules! integer_atomic {
    ($name:ident, $loom:ident, $value:ty, $view:ident) => {
        #[doc = concat!(
                                            "A Loom-backed atomic wrapper for `",
                                            stringify!($value),
                                            "` values. Construct it at runtime inside an active `loom::model`.\n\n",
                                            "# Examples\n",
                                            "```\n",
                                            "use qubit_atomic_loom::",
                                            stringify!($name),
                                            ";\n\n",
                                            "loom::model(|| {\n",
                                            "    let value = ",
                                            stringify!($name),
                                            "::new(0 as ",
                                            stringify!($value),
                                            ");\n",
                                            "    assert_eq!(value.load(), 0);\n",
                                            "});\n",
                                            "```"
                                        )]
        pub struct $name {
            inner: loom::sync::atomic::$loom,
        }
        common_atomic!(
            $name,
            $loom,
            $value,
            $view,
            /// Grants exclusive mutable access to the atomic storage.
            pub fn with_mut<R>(&mut self, f: impl FnOnce(&mut $value) -> R) -> R {
                self.inner.with_mut(f)
            }
        );

        impl $name {
            /// Atomically adds `value` and returns the previous value.
            pub fn fetch_add(&self, value: $value) -> $value {
                self.rmw(crate::RmwOrder::AcqRel).fetch_add(value)
            }
            /// Atomically subtracts `value` and returns the previous value.
            pub fn fetch_sub(&self, value: $value) -> $value {
                self.rmw(crate::RmwOrder::AcqRel).fetch_sub(value)
            }
            /// Atomically applies bitwise AND and returns the previous value.
            pub fn fetch_and(&self, value: $value) -> $value {
                self.rmw(crate::RmwOrder::AcqRel).fetch_and(value)
            }
            /// Atomically applies bitwise NAND and returns the previous value.
            pub fn fetch_nand(&self, value: $value) -> $value {
                self.rmw(crate::RmwOrder::AcqRel).fetch_nand(value)
            }
            /// Atomically applies bitwise OR and returns the previous value.
            pub fn fetch_or(&self, value: $value) -> $value {
                self.rmw(crate::RmwOrder::AcqRel).fetch_or(value)
            }
            /// Atomically applies bitwise XOR and returns the previous value.
            pub fn fetch_xor(&self, value: $value) -> $value {
                self.rmw(crate::RmwOrder::AcqRel).fetch_xor(value)
            }
            /// Atomically flips every bit and returns the previous value.
            pub fn fetch_not(&self) -> $value {
                self.rmw(crate::RmwOrder::AcqRel).fetch_not()
            }
            /// Atomically stores the minimum and returns the previous value.
            pub fn fetch_min(&self, value: $value) -> $value {
                self.rmw(crate::RmwOrder::AcqRel).fetch_min(value)
            }
            /// Atomically stores the maximum and returns the previous value.
            pub fn fetch_max(&self, value: $value) -> $value {
                self.rmw(crate::RmwOrder::AcqRel).fetch_max(value)
            }
            /// Adds with wrapping arithmetic and returns the committed value.
            pub fn add_and_get(&self, value: $value) -> $value {
                self.rmw(crate::RmwOrder::AcqRel).add_and_get(value)
            }
            /// Subtracts with wrapping arithmetic and returns the committed value.
            pub fn sub_and_get(&self, value: $value) -> $value {
                self.rmw(crate::RmwOrder::AcqRel).sub_and_get(value)
            }
            /// Increments with wrapping arithmetic and returns the committed value.
            pub fn inc_and_get(&self) -> $value {
                self.rmw(crate::RmwOrder::AcqRel).inc_and_get()
            }
            /// Decrements with wrapping arithmetic and returns the committed value.
            pub fn dec_and_get(&self) -> $value {
                self.rmw(crate::RmwOrder::AcqRel).dec_and_get()
            }
            /// Increments with wrapping arithmetic and returns the previous value.
            pub fn fetch_inc(&self) -> $value {
                self.rmw(crate::RmwOrder::AcqRel).fetch_inc()
            }
            /// Decrements with wrapping arithmetic and returns the previous value.
            pub fn fetch_dec(&self) -> $value {
                self.rmw(crate::RmwOrder::AcqRel).fetch_dec()
            }
            /// Adds if representable and returns the previous value or rejected value.
            pub fn try_fetch_add(&self, value: $value) -> Result<$value, $value> {
                self.rmw(crate::RmwOrder::AcqRel).try_fetch_add(value)
            }
            /// Subtracts if representable and returns the previous value or rejected
            /// value.
            pub fn try_fetch_sub(&self, value: $value) -> Result<$value, $value> {
                self.rmw(crate::RmwOrder::AcqRel).try_fetch_sub(value)
            }
            /// Increments if representable and returns the previous value or rejected
            /// value.
            pub fn try_fetch_inc(&self) -> Result<$value, $value> {
                self.rmw(crate::RmwOrder::AcqRel).try_fetch_inc()
            }
            /// Decrements if representable and returns the previous value or rejected
            /// value.
            pub fn try_fetch_dec(&self) -> Result<$value, $value> {
                self.rmw(crate::RmwOrder::AcqRel).try_fetch_dec()
            }
            /// Adds if representable and returns the committed value or rejected value.
            pub fn try_add_and_get(&self, value: $value) -> Result<$value, $value> {
                self.rmw(crate::RmwOrder::AcqRel).try_add_and_get(value)
            }
            /// Subtracts if representable and returns the committed value or rejected
            /// value.
            pub fn try_sub_and_get(&self, value: $value) -> Result<$value, $value> {
                self.rmw(crate::RmwOrder::AcqRel).try_sub_and_get(value)
            }
            /// Increments if representable and returns the committed value or rejected
            /// value.
            pub fn try_inc_and_get(&self) -> Result<$value, $value> {
                self.rmw(crate::RmwOrder::AcqRel).try_inc_and_get()
            }
            /// Decrements if representable and returns the committed value or rejected
            /// value.
            pub fn try_dec_and_get(&self) -> Result<$value, $value> {
                self.rmw(crate::RmwOrder::AcqRel).try_dec_and_get()
            }
            /// Adds with saturation and returns the previous value.
            pub fn fetch_saturating_add(&self, value: $value) -> $value {
                self.rmw(crate::RmwOrder::AcqRel).fetch_saturating_add(value)
            }
            /// Subtracts with saturation and returns the previous value.
            pub fn fetch_saturating_sub(&self, value: $value) -> $value {
                self.rmw(crate::RmwOrder::AcqRel).fetch_saturating_sub(value)
            }
        }

        impl $view<'_> {
            /// Atomically adds `value` and returns the previous value.
            pub fn fetch_add(self, value: $value) -> $value {
                crate::common::dispatch_swap(self.order, |success| {
                    #[cfg(test)]
                    record_native_fetch_add(success);
                    self.atomic.inner.fetch_add(value, success)
                })
            }
            /// Atomically subtracts `value` and returns the previous value.
            pub fn fetch_sub(self, value: $value) -> $value {
                crate::common::dispatch_swap(self.order, |success| self.atomic.inner.fetch_sub(value, success))
            }
            /// Atomically applies bitwise AND and returns the previous value.
            pub fn fetch_and(self, value: $value) -> $value {
                crate::common::dispatch_swap(self.order, |success| self.atomic.inner.fetch_and(value, success))
            }
            /// Atomically applies bitwise NAND and returns the previous value.
            pub fn fetch_nand(self, value: $value) -> $value {
                crate::common::dispatch_swap(self.order, |success| self.atomic.inner.fetch_nand(value, success))
            }
            /// Atomically applies bitwise OR and returns the previous value.
            pub fn fetch_or(self, value: $value) -> $value {
                crate::common::dispatch_swap(self.order, |success| self.atomic.inner.fetch_or(value, success))
            }
            /// Atomically applies bitwise XOR and returns the previous value.
            pub fn fetch_xor(self, value: $value) -> $value {
                crate::common::dispatch_swap(self.order, |success| self.atomic.inner.fetch_xor(value, success))
            }
            /// Atomically flips every bit and returns the previous value.
            pub fn fetch_not(self) -> $value {
                self.fetch_xor(!0)
            }
            /// Atomically stores the minimum and returns the previous value.
            pub fn fetch_min(self, value: $value) -> $value {
                crate::common::dispatch_swap(self.order, |success| self.atomic.inner.fetch_min(value, success))
            }
            /// Atomically stores the maximum and returns the previous value.
            pub fn fetch_max(self, value: $value) -> $value {
                crate::common::dispatch_swap(self.order, |success| self.atomic.inner.fetch_max(value, success))
            }
            /// Adds with wrapping arithmetic and returns the committed value.
            pub fn add_and_get(self, value: $value) -> $value {
                self.fetch_add(value).wrapping_add(value)
            }
            /// Subtracts with wrapping arithmetic and returns the committed value.
            pub fn sub_and_get(self, value: $value) -> $value {
                self.fetch_sub(value).wrapping_sub(value)
            }
            /// Increments with wrapping arithmetic and returns the committed value.
            pub fn inc_and_get(self) -> $value {
                self.add_and_get(1)
            }
            /// Decrements with wrapping arithmetic and returns the committed value.
            pub fn dec_and_get(self) -> $value {
                self.sub_and_get(1)
            }
            /// Increments with wrapping arithmetic and returns the previous value.
            pub fn fetch_inc(self) -> $value {
                self.fetch_add(1)
            }
            /// Decrements with wrapping arithmetic and returns the previous value.
            pub fn fetch_dec(self) -> $value {
                self.fetch_sub(1)
            }
            /// Adds if representable and returns the previous value or rejected value.
            pub fn try_fetch_add(self, value: $value) -> Result<$value, $value> {
                self.try_fetch_update(|old| old.checked_add(value))
            }
            /// Subtracts if representable and returns the previous value or rejected
            /// value.
            pub fn try_fetch_sub(self, value: $value) -> Result<$value, $value> {
                self.try_fetch_update(|old| old.checked_sub(value))
            }
            /// Increments if representable and returns the previous value or rejected
            /// value.
            pub fn try_fetch_inc(self) -> Result<$value, $value> {
                self.try_fetch_add(1)
            }
            /// Decrements if representable and returns the previous value or rejected
            /// value.
            pub fn try_fetch_dec(self) -> Result<$value, $value> {
                self.try_fetch_sub(1)
            }
            /// Adds if representable and returns the committed value or rejected value.
            pub fn try_add_and_get(self, value: $value) -> Result<$value, $value> {
                self.try_update_and_get(|old| old.checked_add(value))
            }
            /// Subtracts if representable and returns the committed value or rejected
            /// value.
            pub fn try_sub_and_get(self, value: $value) -> Result<$value, $value> {
                self.try_update_and_get(|old| old.checked_sub(value))
            }
            /// Increments if representable and returns the committed value or rejected
            /// value.
            pub fn try_inc_and_get(self) -> Result<$value, $value> {
                self.try_add_and_get(1)
            }
            /// Decrements if representable and returns the committed value or rejected
            /// value.
            pub fn try_dec_and_get(self) -> Result<$value, $value> {
                self.try_sub_and_get(1)
            }
            /// Adds with saturation and returns the previous value.
            pub fn fetch_saturating_add(self, value: $value) -> $value {
                self.fetch_update(|old| old.saturating_add(value))
            }
            /// Subtracts with saturation and returns the previous value.
            pub fn fetch_saturating_sub(self, value: $value) -> $value {
                self.fetch_update(|old| old.saturating_sub(value))
            }
        }
    };
}
integer_atomic!(LoomAtomicU8, AtomicU8, u8, LoomU8Rmw);
integer_atomic!(LoomAtomicU16, AtomicU16, u16, LoomU16Rmw);
integer_atomic!(LoomAtomicU32, AtomicU32, u32, LoomU32Rmw);
#[cfg(target_has_atomic = "64")]
integer_atomic!(LoomAtomicU64, AtomicU64, u64, LoomU64Rmw);
integer_atomic!(LoomAtomicUsize, AtomicUsize, usize, LoomUsizeRmw);
integer_atomic!(LoomAtomicI8, AtomicI8, i8, LoomI8Rmw);
integer_atomic!(LoomAtomicI16, AtomicI16, i16, LoomI16Rmw);
integer_atomic!(LoomAtomicI32, AtomicI32, i32, LoomI32Rmw);
#[cfg(target_has_atomic = "64")]
integer_atomic!(LoomAtomicI64, AtomicI64, i64, LoomI64Rmw);
integer_atomic!(LoomAtomicIsize, AtomicIsize, isize, LoomIsizeRmw);

macro_rules! unsigned_bounded_ops {
    ($atomic:ident, $view:ident, $value:ty) => {
        impl $atomic {
            /// Increments when the result is at most `limit`.
            pub fn try_fetch_inc_up_to(&self, limit: $value) -> Result<$value, $value> {
                self.rmw(crate::RmwOrder::AcqRel).try_fetch_inc_up_to(limit)
            }
            /// Decrements when the result is at least `floor`.
            pub fn try_fetch_dec_down_to(&self, floor: $value) -> Result<$value, $value> {
                self.rmw(crate::RmwOrder::AcqRel).try_fetch_dec_down_to(floor)
            }
            /// Adds when the checked result is at most `limit`.
            pub fn try_fetch_add_up_to(&self, delta: $value, limit: $value) -> Result<$value, $value> {
                self.rmw(crate::RmwOrder::AcqRel)
                    .try_fetch_add_up_to(delta, limit)
            }
            /// Subtracts when the checked result is at least `floor`.
            pub fn try_fetch_sub_down_to(&self, delta: $value, floor: $value) -> Result<$value, $value> {
                self.rmw(crate::RmwOrder::AcqRel)
                    .try_fetch_sub_down_to(delta, floor)
            }
        }
        impl $view<'_> {
            /// Increments when the result is at most `limit`.
            pub fn try_fetch_inc_up_to(self, limit: $value) -> Result<$value, $value> {
                self.try_fetch_add_up_to(1, limit)
            }
            /// Decrements when the result is at least `floor`.
            pub fn try_fetch_dec_down_to(self, floor: $value) -> Result<$value, $value> {
                self.try_fetch_sub_down_to(1, floor)
            }
            /// Adds when the checked result is at most `limit`.
            pub fn try_fetch_add_up_to(self, delta: $value, limit: $value) -> Result<$value, $value> {
                self.try_fetch_update(|old| old.checked_add(delta).filter(|next| *next <= limit))
            }
            /// Subtracts when the checked result is at least `floor`.
            pub fn try_fetch_sub_down_to(self, delta: $value, floor: $value) -> Result<$value, $value> {
                self.try_fetch_update(|old| old.checked_sub(delta).filter(|next| *next >= floor))
            }
        }
    };
}

macro_rules! signed_bounded_ops {
    ($atomic:ident, $view:ident, $value:ty) => {
        impl $atomic {
            /// Increments when the result is at most `limit`.
            pub fn try_fetch_inc_up_to(&self, limit: $value) -> Result<$value, $value> {
                self.rmw(crate::RmwOrder::AcqRel).try_fetch_inc_up_to(limit)
            }
            /// Decrements when the result is at least `floor`.
            pub fn try_fetch_dec_down_to(&self, floor: $value) -> Result<$value, $value> {
                self.rmw(crate::RmwOrder::AcqRel).try_fetch_dec_down_to(floor)
            }
        }
        impl $view<'_> {
            /// Increments when the result is at most `limit`.
            pub fn try_fetch_inc_up_to(self, limit: $value) -> Result<$value, $value> {
                self.try_fetch_update(|old| old.checked_add(1).filter(|next| *next <= limit))
            }
            /// Decrements when the result is at least `floor`.
            pub fn try_fetch_dec_down_to(self, floor: $value) -> Result<$value, $value> {
                self.try_fetch_update(|old| old.checked_sub(1).filter(|next| *next >= floor))
            }
        }
    };
}

signed_bounded_ops!(LoomAtomicI8, LoomI8Rmw, i8);
signed_bounded_ops!(LoomAtomicI16, LoomI16Rmw, i16);
signed_bounded_ops!(LoomAtomicI32, LoomI32Rmw, i32);
#[cfg(target_has_atomic = "64")]
signed_bounded_ops!(LoomAtomicI64, LoomI64Rmw, i64);
signed_bounded_ops!(LoomAtomicIsize, LoomIsizeRmw, isize);

unsigned_bounded_ops!(LoomAtomicU8, LoomU8Rmw, u8);
unsigned_bounded_ops!(LoomAtomicU16, LoomU16Rmw, u16);
unsigned_bounded_ops!(LoomAtomicU32, LoomU32Rmw, u32);
#[cfg(target_has_atomic = "64")]
unsigned_bounded_ops!(LoomAtomicU64, LoomU64Rmw, u64);
unsigned_bounded_ops!(LoomAtomicUsize, LoomUsizeRmw, usize);

#[cfg(test)]
mod tests {
    use crate::LoomAtomicUsize;
    use crate::Ordering;
    use crate::RmwOrder;

    #[test]
    fn test_integer_dispatch_forwards_native_and_update_orderings_once() {
        let policies = [
            (RmwOrder::Relaxed, Ordering::Relaxed, Ordering::Relaxed),
            (RmwOrder::Acquire, Ordering::Acquire, Ordering::Acquire),
            (RmwOrder::Release, Ordering::Release, Ordering::Relaxed),
            (RmwOrder::AcqRel, Ordering::AcqRel, Ordering::Acquire),
            (RmwOrder::SeqCst, Ordering::SeqCst, Ordering::SeqCst),
        ];

        for (order, success, failure) in policies {
            let mut native_calls = 0;
            let returned = crate::common::dispatch_swap(order, |actual| {
                native_calls += 1;
                assert_eq!(actual, success);
                11
            });
            assert_eq!(returned, 11);
            assert_eq!(native_calls, 1);

            let mut update_calls = 0;
            let returned = crate::common::dispatch_update(order, |actual_success, actual_failure| {
                update_calls += 1;
                assert_eq!((actual_success, actual_failure), (success, failure));
                13
            });
            assert_eq!(returned, 13);
            assert_eq!(update_calls, 1);
        }
    }

    #[test]
    fn test_zero_add_methods_issue_one_native_rmw_with_success_order() {
        let policies = [
            (RmwOrder::Relaxed, Ordering::Relaxed),
            (RmwOrder::Acquire, Ordering::Acquire),
            (RmwOrder::Release, Ordering::Release),
            (RmwOrder::AcqRel, Ordering::AcqRel),
            (RmwOrder::SeqCst, Ordering::SeqCst),
        ];

        for (order, success) in policies {
            for derived in [false, true] {
                loom::model(move || {
                    let value = LoomAtomicUsize::new(7);
                    assert_eq!(value.load(), 7);
                    super::NATIVE_FETCH_ADD.with(|record| record.set(Some((success, 0))));

                    if derived {
                        assert_eq!(value.rmw(order).add_and_get(0), 7);
                    } else {
                        assert_eq!(value.rmw(order).fetch_add(0), 7);
                    }

                    let actual = super::NATIVE_FETCH_ADD.with(|record| record.take());
                    assert_eq!(actual, Some((success, 1)));
                    assert_eq!(value.load(), 7);
                });
            }
        }
    }

    #[test]
    fn test_integer_update_adapter_returns_committed_value() {
        loom::model(|| {
            let value = LoomAtomicUsize::new(2);
            assert_eq!(value.rmw(RmwOrder::Acquire).update_and_get(|old| old + 3), 5);
            assert_eq!(value.load(), 5);
        });
    }
}
