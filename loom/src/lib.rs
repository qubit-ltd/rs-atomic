// =============================================================================
//    Copyright (c) 2025 - 2026 Haixing Hu.
//
//    SPDX-License-Identifier: Apache-2.0
//
//    Licensed under the Apache License, Version 2.0.
// =============================================================================

//! Loom-backed counterparts to the crate's atomic types.
//!
//! Atoms must be constructed inside `loom::model`; this crate offers runtime
//! construction and follows Loom's modeling limits for sequential consistency.
//!
//! # Examples
//!
//! ```
//! use qubit_atomic_loom::{LoomAtomicBool, LoomAtomicUsize, RmwOrder};
//!
//! loom::model(|| {
//!     let flag = LoomAtomicBool::new(false);
//!     let count = LoomAtomicUsize::new(0);
//!     assert_eq!(count.fetch_update(|value| value + 1), 0);
//!     assert_eq!(count.load(), 1);
//!     assert!(!flag.rmw(RmwOrder::Release).swap(true));
//!     assert!(flag.swap(false));
//!     assert!(!flag.load());
//! });
//! ```

mod bool;
mod common;
mod int;
mod ptr;

pub use bool::LoomAtomicBool;
pub use bool::LoomBoolRmw;
pub use int::LoomAtomicI8;
pub use int::LoomAtomicI16;
pub use int::LoomAtomicI32;
#[cfg(target_has_atomic = "64")]
pub use int::LoomAtomicI64;
pub use int::LoomAtomicIsize;
pub use int::LoomAtomicU8;
pub use int::LoomAtomicU16;
pub use int::LoomAtomicU32;
#[cfg(target_has_atomic = "64")]
pub use int::LoomAtomicU64;
pub use int::LoomAtomicUsize;
pub use int::LoomI8Rmw;
pub use int::LoomI16Rmw;
pub use int::LoomI32Rmw;
#[cfg(target_has_atomic = "64")]
pub use int::LoomI64Rmw;
pub use int::LoomIsizeRmw;
pub use int::LoomU8Rmw;
pub use int::LoomU16Rmw;
pub use int::LoomU32Rmw;
#[cfg(target_has_atomic = "64")]
pub use int::LoomU64Rmw;
pub use int::LoomUsizeRmw;
pub use loom::sync::atomic::Ordering;
pub use loom::sync::atomic::fence;
pub use loom::sync::atomic::spin_loop_hint;
pub use ptr::LoomAtomicPtr;
pub use ptr::LoomPtrRmw;
pub use qubit_atomic::RmwOrder;
