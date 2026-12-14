// =============================================================================
//    Copyright (c) 2025 - 2026 Haixing Hu.
//
//    SPDX-License-Identifier: Apache-2.0
//
//    Licensed under the Apache License, Version 2.0.
// =============================================================================

//! Boolean atomic wrapper and ordered view.

use crate::common::common_atomic;

/// Loom model boolean atomic.
pub struct LoomAtomicBool {
    inner: loom::sync::atomic::AtomicBool,
}
common_atomic!(LoomAtomicBool, AtomicBool, bool, LoomBoolRmw,);
