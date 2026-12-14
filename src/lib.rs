// =============================================================================
//    Copyright (c) 2025 - 2026 Haixing Hu.
//
//    SPDX-License-Identifier: Apache-2.0
//
//    Licensed under the Apache License, Version 2.0.
// =============================================================================
//! # qubit-atomic
//!
//! User-friendly atomic operations wrapper providing JDK-like atomic API.
//!
//! This crate provides an easy-to-use generic atomic wrapper with reasonable
//! default memory orderings, similar to Java's
//! `java.util.concurrent.atomic` package.
//!
//! ## Design Goals
//!
//! - **Ease of Use**: Hides memory ordering complexity with reasonable defaults
//! - **Completeness**: Provides high-level operations similar to JDK atomic
//! - **Safety**: Guarantees memory safety and thread safety
//! - **Performance**: Thin primitive forwarding, with inherent costs retained
//!   for CAS loops, checked counters, and reference operations
//! - **Flexibility**: Provides ordered read-modify-write views for advanced
//!   users
//!
//! ## Features
//!
//! - Primitive atomic values: `Atomic<bool>`, `Atomic<i32>`, `Atomic<u64>`,
//!   `Atomic<usize>`, `Atomic<f32>`, and other supported primitive types
//! - Concrete primitive wrappers under `atomic::primitive` for `const`
//!   initialization use cases
//! - Counter atomic types: `AtomicCount`, `AtomicSignedCount`
//! - Reference atomic type: `AtomicRef<T>`
//! - Shared ownership through standard `Arc` handles around atomic values and
//!   references
//!
//! ## Example
//!
//! ```rust
//! use std::sync::Arc;
//! use std::thread;
//!
//! use qubit_atomic::Atomic;
//!
//! // Basic usage
//! let counter = Atomic::<u64>::new(0);
//! counter.fetch_inc();
//! assert_eq!(counter.load(), 1);
//!
//! // Concurrent usage
//! let counter = Arc::new(Atomic::<u64>::new(0));
//! let mut handles = vec![];
//!
//! for _ in 0..10 {
//!     let counter = counter.clone();
//!     let handle = thread::spawn(move || {
//!         for _ in 0..100 {
//!             counter.fetch_inc();
//!         }
//!     });
//!     handles.push(handle);
//! }
//!
//! for handle in handles {
//!     handle.join().unwrap();
//! }
//!
//! assert_eq!(counter.load(), 1000);
//! ```

#![deny(missing_docs)]
#![deny(unsafe_op_in_unsafe_fn)]

/// Atomic value types and reference/counting helpers.
pub mod atomic;

// Re-export the public atomic API.
pub use atomic::Atomic;
pub use atomic::AtomicCount;
pub use atomic::AtomicFloat;
pub use atomic::AtomicInteger;
pub use atomic::AtomicNumber;
pub use atomic::AtomicNumberOps;
pub use atomic::AtomicRef;
pub use atomic::AtomicSignedCount;
pub use atomic::AtomicUnsignedInteger;
pub use atomic::AtomicValue;
pub use atomic::Rmw;
pub use atomic::RmwOrder;
pub use atomic::SnapshotGuard;

#[cfg(test)]
mod tests;

#[cfg(test)]
mod markdown_fences;

#[cfg(doctest)]
#[doc = include_str!(concat!(env!("OUT_DIR"), "/readme_en.md"))]
mod readme_en {}

#[cfg(doctest)]
#[doc = include_str!(concat!(env!("OUT_DIR"), "/readme_zh_cn.md"))]
mod readme_zh_cn {}

#[cfg(doctest)]
#[doc = include_str!(concat!(env!("OUT_DIR"), "/readme_doctest_boundaries.md"))]
mod readme_doctest_boundaries {}

#[cfg(doctest)]
#[doc = include_str!(concat!(env!("OUT_DIR"), "/guide_en.md"))]
mod guide_en {}

#[cfg(doctest)]
#[doc = include_str!(concat!(env!("OUT_DIR"), "/guide_zh_cn.md"))]
mod guide_zh_cn {}
