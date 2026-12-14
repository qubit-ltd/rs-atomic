// =============================================================================
//    Copyright (c) 2025 - 2026 Haixing Hu.
//
//    SPDX-License-Identifier: Apache-2.0
//
//    Licensed under the Apache License, Version 2.0.
// =============================================================================

//! Boolean atomic wrapper and ordered view.

mod container;
mod view;

pub use container::LoomAtomicBool;
pub use view::LoomBoolRmw;
