// =============================================================================
//    Copyright (c) 2025 - 2026 Haixing Hu.
//
//    SPDX-License-Identifier: Apache-2.0
//
//    Licensed under the Apache License, Version 2.0.
// =============================================================================

use qubit_atomic::atomic::primitive::AtomicBool;
use qubit_atomic::atomic::primitive::AtomicF32;
use qubit_atomic::atomic::primitive::AtomicF64;
use qubit_atomic::atomic::primitive::AtomicI8;
use qubit_atomic::atomic::primitive::AtomicI16;
use qubit_atomic::atomic::primitive::AtomicI32;
use qubit_atomic::atomic::primitive::AtomicI64;
use qubit_atomic::atomic::primitive::AtomicI128;
use qubit_atomic::atomic::primitive::AtomicIsize;
use qubit_atomic::atomic::primitive::AtomicU8;
use qubit_atomic::atomic::primitive::AtomicU16;
use qubit_atomic::atomic::primitive::AtomicU32;
use qubit_atomic::atomic::primitive::AtomicU64;
use qubit_atomic::atomic::primitive::AtomicU128;
use qubit_atomic::atomic::primitive::AtomicUsize;

static BOOL_ATOMIC: AtomicBool = AtomicBool::const_new(true);
static I8_ATOMIC: AtomicI8 = AtomicI8::const_new(42);
static U8_ATOMIC: AtomicU8 = AtomicU8::const_new(42);
static I16_ATOMIC: AtomicI16 = AtomicI16::const_new(42);
static U16_ATOMIC: AtomicU16 = AtomicU16::const_new(42);
static I32_ATOMIC: AtomicI32 = AtomicI32::const_new(42);
static U32_ATOMIC: AtomicU32 = AtomicU32::const_new(42);
static I64_ATOMIC: AtomicI64 = AtomicI64::const_new(42);
static U64_ATOMIC: AtomicU64 = AtomicU64::const_new(42);
static I128_ATOMIC: AtomicI128 = AtomicI128::const_new(42);
static U128_ATOMIC: AtomicU128 = AtomicU128::const_new(42);
static ISIZE_ATOMIC: AtomicIsize = AtomicIsize::const_new(42);
static USIZE_ATOMIC: AtomicUsize = AtomicUsize::const_new(42);
static F32_ATOMIC: AtomicF32 = AtomicF32::const_new(3.5);
static F64_ATOMIC: AtomicF64 = AtomicF64::const_new(3.5);

#[test]
fn test_atomic_bool_new_is_const() {
    assert!(BOOL_ATOMIC.load());
}

#[test]
fn test_atomic_integer_new_is_const() {
    assert_eq!(I8_ATOMIC.load(), 42);
    assert_eq!(U8_ATOMIC.load(), 42);
    assert_eq!(I16_ATOMIC.load(), 42);
    assert_eq!(U16_ATOMIC.load(), 42);
    assert_eq!(I32_ATOMIC.load(), 42);
    assert_eq!(U32_ATOMIC.load(), 42);
    assert_eq!(I64_ATOMIC.load(), 42);
    assert_eq!(U64_ATOMIC.load(), 42);
    assert_eq!(I128_ATOMIC.load(), 42);
    assert_eq!(U128_ATOMIC.load(), 42);
    assert_eq!(ISIZE_ATOMIC.load(), 42);
    assert_eq!(USIZE_ATOMIC.load(), 42);
}

#[test]
fn test_atomic_float_new_is_const() {
    assert_eq!(F32_ATOMIC.load().to_bits(), 3.5_f32.to_bits());
    assert_eq!(F64_ATOMIC.load().to_bits(), 3.5_f64.to_bits());
}

#[test]
fn test_alias_is_the_generic_type() {
    use qubit_atomic::Atomic;
    static GENERIC: Atomic<u64> = Atomic::<u64>::const_new(9);
    static ID: AtomicU64 = AtomicU64::const_new(7);
    let id: &Atomic<u64> = &ID;
    assert_eq!(id.load(), 7);
    assert_eq!(id.compare_exchange(9, 10), Err(7));
    assert_eq!(id.seq_cst().compare_exchange(7, 8), Ok(7));
    assert_eq!(GENERIC.load_relaxed(), 9);

    let alias_value: AtomicU64 = AtomicU64::new(11);
    let generic_value: Atomic<u64> = alias_value;
    assert_eq!(generic_value.load(), 11);
}

#[test]
fn test_all_aliases_transfer_to_generic_types() {
    use qubit_atomic::Atomic;

    let bool_value: &Atomic<bool> = &BOOL_ATOMIC;
    let i8_value: &Atomic<i8> = &I8_ATOMIC;
    let u8_value: &Atomic<u8> = &U8_ATOMIC;
    let i16_value: &Atomic<i16> = &I16_ATOMIC;
    let u16_value: &Atomic<u16> = &U16_ATOMIC;
    let i32_value: &Atomic<i32> = &I32_ATOMIC;
    let u32_value: &Atomic<u32> = &U32_ATOMIC;
    let i64_value: &Atomic<i64> = &I64_ATOMIC;
    let u64_value: &Atomic<u64> = &U64_ATOMIC;
    let i128_value: &Atomic<i128> = &I128_ATOMIC;
    let u128_value: &Atomic<u128> = &U128_ATOMIC;
    let isize_value: &Atomic<isize> = &ISIZE_ATOMIC;
    let usize_value: &Atomic<usize> = &USIZE_ATOMIC;
    let f32_value: &Atomic<f32> = &F32_ATOMIC;
    let f64_value: &Atomic<f64> = &F64_ATOMIC;

    assert!(bool_value.load());
    assert_eq!(i8_value.load(), 42);
    assert_eq!(u8_value.load(), 42);
    assert_eq!(i16_value.load(), 42);
    assert_eq!(u16_value.load(), 42);
    assert_eq!(i32_value.load(), 42);
    assert_eq!(u32_value.load(), 42);
    assert_eq!(i64_value.load(), 42);
    assert_eq!(u64_value.load(), 42);
    assert_eq!(i128_value.load(), 42);
    assert_eq!(u128_value.load(), 42);
    assert_eq!(isize_value.load(), 42);
    assert_eq!(usize_value.load(), 42);
    assert_eq!(f32_value.load().to_bits(), 3.5_f32.to_bits());
    assert_eq!(f64_value.load().to_bits(), 3.5_f64.to_bits());
}
