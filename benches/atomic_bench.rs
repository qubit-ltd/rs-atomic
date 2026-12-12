// =============================================================================
//    Copyright (c) 2025 - 2026 Haixing Hu.
//
//    SPDX-License-Identifier: Apache-2.0
//
//    Licensed under the Apache License, Version 2.0.
// =============================================================================
//! Criterion workloads for public scalar, counter, and reference operations.

use std::hint::black_box;
use std::sync::Arc;
use std::sync::atomic::AtomicU64;
use std::sync::atomic::AtomicUsize;
use std::sync::atomic::Ordering;

use arc_swap::ArcSwap;
use criterion::Criterion;
use criterion::criterion_group;
use criterion::criterion_main;
use qubit_atomic::Atomic;
use qubit_atomic::AtomicCount;
use qubit_atomic::AtomicRef;

/// Compares default Acquire loads with a direct standard atomic load.
fn benchmark_default_load(c: &mut Criterion) {
    let wrapped = Atomic::<u64>::new(42);
    let standard = AtomicU64::new(42);
    let mut group = c.benchmark_group("load_default_acquire");

    group.bench_function("std", |b| {
        b.iter(|| black_box(standard.load(Ordering::Acquire)));
    });
    group.bench_function("qubit_atomic", |b| {
        b.iter(|| black_box(wrapped.load()));
    });
    group.finish();
}

/// Compares SeqCst loads with the same returned observed value.
fn benchmark_seq_cst_load(c: &mut Criterion) {
    let wrapped = Atomic::<u64>::new(42);
    let standard = AtomicU64::new(42);
    let mut group = c.benchmark_group("load_seq_cst");

    group.bench_function("std", |b| {
        b.iter(|| black_box(standard.load(Ordering::SeqCst)));
    });
    group.bench_function("qubit_atomic", |b| {
        b.iter(|| black_box(wrapped.load_seq_cst()));
    });
    group.finish();
}

/// Compares default AcqRel increments and their returned old values.
fn benchmark_default_increment(c: &mut Criterion) {
    let wrapped = Atomic::<u64>::new(0);
    let standard = AtomicU64::new(0);
    let mut group = c.benchmark_group("increment_default_acqrel");

    group.bench_function("std", |b| {
        b.iter(|| black_box(standard.fetch_add(1, Ordering::AcqRel)));
    });
    group.bench_function("qubit_atomic", |b| {
        b.iter(|| black_box(wrapped.fetch_inc()));
    });
    group.finish();
}

/// Compares explicit Relaxed increments and their returned old values.
fn benchmark_relaxed_increment(c: &mut Criterion) {
    let wrapped = Atomic::<u64>::new(0);
    let standard = AtomicU64::new(0);
    let mut group = c.benchmark_group("increment_relaxed");

    group.bench_function("std", |b| {
        b.iter(|| black_box(standard.fetch_add(1, Ordering::Relaxed)));
    });
    group.bench_function("qubit_atomic", |b| {
        b.iter(|| black_box(wrapped.relaxed().fetch_inc()));
    });
    group.finish();
}

/// Compares SeqCst increments and their returned old values.
fn benchmark_seq_cst_increment(c: &mut Criterion) {
    let wrapped = Atomic::<u64>::new(0);
    let standard = AtomicU64::new(0);
    let mut group = c.benchmark_group("increment_seq_cst");

    group.bench_function("std", |b| {
        b.iter(|| black_box(standard.fetch_add(1, Ordering::SeqCst)));
    });
    group.bench_function("qubit_atomic", |b| {
        b.iter(|| black_box(wrapped.seq_cst().fetch_inc()));
    });
    group.finish();
}

/// Forces one failed CAS attempt before each successful conditional update.
fn benchmark_update_retry(c: &mut Criterion) {
    let wrapped = Atomic::<u64>::new(0);
    let standard = AtomicU64::new(0);
    let mut group = c.benchmark_group("try_update_with_one_retry");

    group.bench_function("std", |b| {
        b.iter(|| black_box(update_with_one_retry_std(&standard)));
    });
    group.bench_function("qubit_atomic", |b| {
        b.iter(|| {
            black_box(wrapped.try_update_with(|observed| {
                if observed % 2 == 0 {
                    wrapped.fetch_inc();
                }
                Ok::<_, u64>((observed + 1, observed))
            }))
        });
    });
    group.finish();
}

/// Compares a rejected conditional update without changing the observed value.
fn benchmark_update_reject(c: &mut Criterion) {
    let wrapped = Atomic::<u64>::new(7);
    let standard = AtomicU64::new(7);
    let mut group = c.benchmark_group("try_update_with_reject");

    group.bench_function("std", |b| {
        b.iter(|| black_box(reject_update_std(&standard)));
    });
    group.bench_function("qubit_atomic", |b| {
        b.iter(|| black_box(wrapped.try_update_with(|observed| Err::<(u64, u64), _>(observed))));
    });
    group.finish();
}

/// Compares checked count increments and their committed new values.
fn benchmark_count_increment(c: &mut Criterion) {
    let wrapped = AtomicCount::zero();
    let standard = AtomicUsize::new(0);
    let mut group = c.benchmark_group("count_try_inc_default_acqrel");

    group.bench_function("std", |b| {
        b.iter(|| black_box(checked_increment_std(&standard)));
    });
    group.bench_function("qubit_atomic", |b| {
        b.iter(|| black_box(wrapped.try_inc()));
    });
    group.finish();
}

/// Compares a protected reference load that is dropped inside each operation.
fn benchmark_reference_short_read(c: &mut Criterion) {
    let initial = Arc::new(String::from("configuration"));
    let wrapped = AtomicRef::new(Arc::clone(&initial));
    let standard = ArcSwap::from(initial);
    let mut group = c.benchmark_group("reference_short_read");

    group.bench_function("arc_swap", |b| {
        b.iter(|| black_box(standard.load()));
    });
    group.bench_function("qubit_atomic", |b| {
        b.iter(|| black_box(wrapped.load_guard()));
    });
    group.finish();
}

/// Compares dereferencing a snapshot guard acquired before timing.
fn benchmark_reference_held_read(c: &mut Criterion) {
    let initial = Arc::new(String::from("configuration"));
    let wrapped = AtomicRef::new(Arc::clone(&initial));
    let standard = ArcSwap::from(initial);
    let wrapped_guard = wrapped.load_guard();
    let standard_guard = standard.load();
    let mut group = c.benchmark_group("reference_held_read");

    group.bench_function("arc_swap", |b| {
        b.iter(|| black_box(standard_guard.as_str()));
    });
    group.bench_function("qubit_atomic", |b| {
        b.iter(|| black_box(&*wrapped_guard));
    });
    group.finish();
}

/// Runs an AcqRel checked increment with the committed new value as its result.
fn checked_increment_std(counter: &AtomicUsize) -> Result<usize, usize> {
    let mut observed = counter.load(Ordering::Acquire);
    loop {
        let Some(next) = observed.checked_add(1) else {
            return Err(observed);
        };
        match counter.compare_exchange_weak(observed, next, Ordering::AcqRel, Ordering::Acquire) {
            Ok(_) => return Ok(next),
            Err(actual) => observed = actual,
        }
    }
}

/// Performs a checked update whose even observation is invalidated once.
fn update_with_one_retry_std(counter: &AtomicU64) -> Result<u64, u64> {
    let mut observed = counter.load(Ordering::Acquire);
    loop {
        if observed % 2 == 0 {
            counter.fetch_add(1, Ordering::AcqRel);
        }
        let next = observed + 1;
        match counter.compare_exchange_weak(observed, next, Ordering::AcqRel, Ordering::Acquire) {
            Ok(_) => return Ok(observed),
            Err(actual) => observed = actual,
        }
    }
}

/// Returns the current value as an error using a checked CAS operation.
fn reject_update_std(counter: &AtomicU64) -> Result<(u64, u64), u64> {
    Err(counter.load(Ordering::Acquire))
}

criterion_group!(
    benches,
    benchmark_default_load,
    benchmark_seq_cst_load,
    benchmark_default_increment,
    benchmark_relaxed_increment,
    benchmark_seq_cst_increment,
    benchmark_update_retry,
    benchmark_update_reject,
    benchmark_count_increment,
    benchmark_reference_short_read,
    benchmark_reference_held_read
);
criterion_main!(benches);
