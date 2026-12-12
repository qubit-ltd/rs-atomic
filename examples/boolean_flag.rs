// =============================================================================
//    Copyright (c) 2025 - 2026 Haixing Hu.
//
//    SPDX-License-Identifier: Apache-2.0
//
//    Licensed under the Apache License, Version 2.0.
// =============================================================================
//! # Atomic Boolean Flag Example
//!
//! Demonstrates using atomic booleans for thread synchronization.

use std::sync::Arc;
use std::thread;
use std::time::Duration;

use qubit_atomic::Atomic;

fn main() {
    println!("=== Atomic Boolean Flag Example ===\n");

    // Example 1: Simple flag
    println!("1. Simple Flag:");
    let flag = Atomic::<bool>::new(false);
    println!("   Initial value: {}", flag.load());

    flag.store(true);
    println!("   After set(true): {}", flag.load());

    flag.fetch_not();
    println!("   After negate: {}", flag.load());

    // Example 2: Elect one claimant. This flag does not mean work is complete.
    println!("\n2. One-time Claim:");
    let claimed = Arc::new(Atomic::<bool>::new(false));
    let mut handles = vec![];

    for i in 0..5 {
        let claimed = claimed.clone();
        let handle = thread::spawn(move || {
            if claimed.set_if_false(true).is_ok() {
                println!("   Thread {} claimed the work", i);
                thread::sleep(Duration::from_millis(100));
            } else {
                println!("   Thread {} did not claim the work", i);
            }
        });
        handles.push(handle);
    }

    for handle in handles {
        handle.join().unwrap();
    }

    println!("   Final state: claimed = {}", claimed.load());

    // Example 3: Producer-Consumer signaling
    println!("\n3. Producer-Consumer Signaling:");
    let ready = Arc::new(Atomic::<bool>::new(false));
    let data = Arc::new(Atomic::<bool>::new(false));

    let ready_clone = ready.clone();
    let data_clone = data.clone();

    // Producer thread
    let producer = thread::spawn(move || {
        println!("   Producer: preparing data...");
        thread::sleep(Duration::from_millis(100));
        data_clone.store(true);
        // Publish only after all data writes are complete.
        ready_clone.store(true);
        println!("   Producer: data ready!");
    });

    // Consumer thread
    let consumer = thread::spawn(move || {
        println!("   Consumer: waiting for data...");
        while !ready.load() {
            thread::yield_now();
        }
        // Acquire observes the Release publication before reading data.
        println!("   Consumer: received data = {}", data.load());
    });

    producer.join().unwrap();
    consumer.join().unwrap();

    // Example 4: Toggle operations
    println!("\n4. Toggle Operations:");
    let flag = Arc::new(Atomic::<bool>::new(false));
    let mut handles = vec![];

    for i in 0..10 {
        let flag = flag.clone();
        let handle = thread::spawn(move || {
            for _ in 0..10 {
                flag.fetch_not();
            }
            println!("   Thread {} completed 10 toggles", i);
        });
        handles.push(handle);
    }

    for handle in handles {
        handle.join().unwrap();
    }

    println!("   Final state: {} (after 100 toggles)", flag.load());

    println!("\n=== Example completed ===");
}
