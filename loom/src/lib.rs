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

pub use bool::{LoomAtomicBool, LoomBoolRmw};
pub use int::{
    LoomAtomicI8, LoomAtomicI16, LoomAtomicI32, LoomAtomicIsize, LoomAtomicU8, LoomAtomicU16,
    LoomAtomicU32, LoomAtomicUsize, LoomI8Rmw, LoomI16Rmw, LoomI32Rmw, LoomIsizeRmw, LoomU8Rmw,
    LoomU16Rmw, LoomU32Rmw, LoomUsizeRmw,
};
#[cfg(target_has_atomic = "64")]
pub use int::{LoomAtomicI64, LoomAtomicU64, LoomI64Rmw, LoomU64Rmw};
pub use loom::sync::atomic::{Ordering, fence, spin_loop_hint};
pub use ptr::{LoomAtomicPtr, LoomPtrRmw};
pub use qubit_atomic::RmwOrder;
