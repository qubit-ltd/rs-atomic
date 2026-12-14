// =============================================================================
//    Copyright (c) 2025 - 2026 Haixing Hu.
//
//    SPDX-License-Identifier: Apache-2.0
//
//    Licensed under the Apache License, Version 2.0.
// =============================================================================

//! Boolean atomic wrapper and ordered view.

mod loom_atomic_bool;
mod loom_bool_rmw;

pub use loom_atomic_bool::LoomAtomicBool;
pub use loom_bool_rmw::LoomBoolRmw;
