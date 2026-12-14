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

mod atomic_ptr;
mod ptr_rmw;

pub use atomic_ptr::LoomAtomicPtr;
pub use ptr_rmw::LoomPtrRmw;
