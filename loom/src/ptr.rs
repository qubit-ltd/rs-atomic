// =============================================================================
//    Copyright (c) 2025 - 2026 Haixing Hu.
//
//    SPDX-License-Identifier: Apache-2.0
//
//    Licensed under the Apache License, Version 2.0.
// =============================================================================

//! Loom pointer atomic wrapper and ordered read-modify-write view.
//!
//! Pointer addresses pass through unchanged. The wrapper does not dereference
//! pointers or manage pointee ownership or lifetime.

#[path = "ptr/loom_atomic_ptr.rs"]
mod loom_atomic_ptr;
#[path = "ptr/loom_ptr_rmw.rs"]
mod loom_ptr_rmw;

pub use loom_atomic_ptr::LoomAtomicPtr;
pub use loom_ptr_rmw::LoomPtrRmw;
