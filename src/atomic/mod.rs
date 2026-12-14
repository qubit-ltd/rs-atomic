// =============================================================================
//    Copyright (c) 2025 - 2026 Haixing Hu.
//
//    SPDX-License-Identifier: Apache-2.0
//
//    Licensed under the Apache License, Version 2.0.
// =============================================================================

//! Atomic value wrappers, counters, and reference helpers.
//!
//! Concrete names under [`crate::atomic::primitive`] are aliases for
//! [`Atomic<T>`]. Their `const_new` constructors support static initialization;
//! runtime construction normally uses [`Atomic::new`]. Standard atomic
//! accessors are target- and type-dependent: `as_std_atomic` exposes a matching
//! standard scalar atomic, while float `as_std_bits` accessors expose the
//! underlying integer bit storage. The 128-bit aliases use `portable-atomic`
//! and do not expose std atomic accessors. Portable fallbacks may use locks
//! when the target lacks native atomic instructions.
//!
//! This crate requires target support for 8-, 16-, 32-, and 64-bit atomics and
//! pointer-width atomics. `as_std_atomic` is available only for types backed by
//! a supported standard scalar atomic. Float `as_std_bits` accessors expose
//! their standard integer bit storage; the 128-bit portable-atomic types have
//! no standard-library atomic accessor.

#[macro_use]
mod macros;

#[allow(clippy::module_inception)]
mod atomic;
mod atomic_bool_backend;
mod atomic_count;
mod atomic_f32_backend;
mod atomic_f64_backend;
mod atomic_float;
mod atomic_i128;
mod atomic_i16;
mod atomic_i32;
mod atomic_i64;
mod atomic_i8;
mod atomic_integer;
mod atomic_integer_value;
mod atomic_isize;
mod atomic_number;
mod atomic_number_ops;
mod atomic_ops;
mod atomic_ref;
mod atomic_signed_count;
mod atomic_try_update;
mod atomic_u128;
mod atomic_u16;
mod atomic_u32;
mod atomic_u64;
mod atomic_u8;
mod atomic_unsigned_integer;
mod atomic_usize;
mod atomic_value;
mod count_rmw;
mod rmw;
pub(crate) mod rmw_order;
mod sealed;
mod snapshot_guard;
pub(crate) mod transition;
mod transition_integer;

pub use atomic::Atomic;
pub use atomic_count::AtomicCount;
pub use atomic_float::AtomicFloat;
pub use atomic_integer::AtomicInteger;
pub use atomic_number::AtomicNumber;
pub use atomic_number_ops::AtomicNumberOps;
pub use atomic_ref::AtomicRef;
pub use atomic_signed_count::AtomicSignedCount;
pub use atomic_unsigned_integer::AtomicUnsignedInteger;
pub use atomic_value::AtomicValue;
pub use count_rmw::CountRmw;
pub use rmw::Rmw;
pub use rmw_order::RmwOrder;
pub use snapshot_guard::SnapshotGuard;

/// Concrete primitive atomic wrappers for const initialization use cases.
///
/// Prefer [`Atomic<T>`](Atomic) for normal usage. These concrete wrappers are
/// exposed under an explicit module path so callers opt into them intentionally
/// when they need a `const_new` constructor for static initialization.
pub mod primitive {

    pub use super::atomic_bool_backend::AtomicBool;
    pub use super::atomic_f32_backend::AtomicF32;
    pub use super::atomic_f64_backend::AtomicF64;
    pub use super::atomic_i8::AtomicI8;
    pub use super::atomic_i16::AtomicI16;
    pub use super::atomic_i32::AtomicI32;
    pub use super::atomic_i64::AtomicI64;
    pub use super::atomic_i128::AtomicI128;
    pub use super::atomic_isize::AtomicIsize;
    pub use super::atomic_u8::AtomicU8;
    pub use super::atomic_u16::AtomicU16;
    pub use super::atomic_u32::AtomicU32;
    pub use super::atomic_u64::AtomicU64;
    pub use super::atomic_u128::AtomicU128;
    pub use super::atomic_usize::AtomicUsize;
}
