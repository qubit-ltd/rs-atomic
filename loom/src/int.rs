// =============================================================================
//    Copyright (c) 2025 - 2026 Haixing Hu.
//
//    SPDX-License-Identifier: Apache-2.0
//
//    Licensed under the Apache License, Version 2.0.
// =============================================================================

//! Integer atomic wrappers and ordered views.

use crate::common::common_atomic;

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

#[cfg(test)]
mod tests {
    use crate::{LoomAtomicUsize, RmwOrder};

    #[test]
    fn test_integer_update_adapter_returns_committed_value() {
        loom::model(|| {
            let value = LoomAtomicUsize::new(2);
            assert_eq!(
                value.rmw(RmwOrder::Acquire).update_and_get(|old| old + 3),
                5
            );
            assert_eq!(value.load(), 5);
        });
    }
}
