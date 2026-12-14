// =============================================================================
//    Copyright (c) 2025 - 2026 Haixing Hu.
//
//    SPDX-License-Identifier: Apache-2.0
//
//    Licensed under the Apache License, Version 2.0.
// =============================================================================

use qubit_atomic::Atomic;
use qubit_atomic::RmwOrder;
use qubit_atomic_loom::LoomAtomicBool;

const ORDERS: [RmwOrder; 5] = [
    RmwOrder::Relaxed,
    RmwOrder::Acquire,
    RmwOrder::Release,
    RmwOrder::AcqRel,
    RmwOrder::SeqCst,
];

fn verify_production_order(order: RmwOrder) {
    for initial in [false, true] {
        for operand in [false, true] {
            let atomic = Atomic::new(initial);
            let old = atomic.rmw(order).fetch_and(operand);
            assert_eq!(old, initial, "AND returns the initial value");
            assert_eq!(atomic.load(), initial && operand, "AND final state");

            let atomic = Atomic::new(initial);
            let old = atomic.rmw(order).fetch_or(operand);
            assert_eq!(old, initial, "OR returns the initial value");
            assert_eq!(atomic.load(), initial || operand, "OR final state");

            let atomic = Atomic::new(initial);
            let old = atomic.rmw(order).fetch_xor(operand);
            assert_eq!(old, initial, "XOR returns the initial value");
            assert_eq!(atomic.load(), initial ^ operand, "XOR final state");
        }

        let atomic = Atomic::new(initial);
        let old = atomic.rmw(order).fetch_not();
        assert_eq!(old, initial, "NOT returns the initial value");
        assert_eq!(atomic.load(), !initial, "NOT final state");

        let atomic = Atomic::new(initial);
        let old = atomic.rmw(order).fetch_set();
        assert_eq!(old, initial, "SET returns the initial value");
        assert!(atomic.load(), "SET final state");

        let atomic = Atomic::new(initial);
        let old = atomic.rmw(order).fetch_clear();
        assert_eq!(old, initial, "CLEAR returns the initial value");
        assert!(!atomic.load(), "CLEAR final state");

        for candidate in [false, true] {
            let atomic = Atomic::new(initial);
            let result = atomic.rmw(order).set_if_false(candidate);
            let expected = if !initial {
                (Ok(()), candidate)
            } else {
                (Err(initial), initial)
            };
            assert_eq!(result, expected.0, "set_if_false result");
            assert_eq!(atomic.load(), expected.1, "set_if_false final state");

            let atomic = Atomic::new(initial);
            let result = atomic.rmw(order).set_if_true(candidate);
            let expected = if initial {
                (Ok(()), candidate)
            } else {
                (Err(initial), initial)
            };
            assert_eq!(result, expected.0, "set_if_true result");
            assert_eq!(atomic.load(), expected.1, "set_if_true final state");
        }
    }
}

fn verify_loom_order(order: RmwOrder) {
    loom::model(move || {
        for initial in [false, true] {
            for operand in [false, true] {
                let atomic = LoomAtomicBool::new(initial);
                let old = atomic.rmw(order).fetch_and(operand);
                assert_eq!(old, initial, "AND returns the initial value");
                assert_eq!(atomic.load(), initial && operand, "AND final state");

                let atomic = LoomAtomicBool::new(initial);
                let old = atomic.rmw(order).fetch_or(operand);
                assert_eq!(old, initial, "OR returns the initial value");
                assert_eq!(atomic.load(), initial || operand, "OR final state");

                let atomic = LoomAtomicBool::new(initial);
                let old = atomic.rmw(order).fetch_xor(operand);
                assert_eq!(old, initial, "XOR returns the initial value");
                assert_eq!(atomic.load(), initial ^ operand, "XOR final state");
            }

            let atomic = LoomAtomicBool::new(initial);
            let old = atomic.rmw(order).fetch_not();
            assert_eq!(old, initial, "NOT returns the initial value");
            assert_eq!(atomic.load(), !initial, "NOT final state");

            let atomic = LoomAtomicBool::new(initial);
            let old = atomic.rmw(order).fetch_set();
            assert_eq!(old, initial, "SET returns the initial value");
            assert!(atomic.load(), "SET final state");

            let atomic = LoomAtomicBool::new(initial);
            let old = atomic.rmw(order).fetch_clear();
            assert_eq!(old, initial, "CLEAR returns the initial value");
            assert!(!atomic.load(), "CLEAR final state");

            for candidate in [false, true] {
                let atomic = LoomAtomicBool::new(initial);
                let result = atomic.rmw(order).set_if_false(candidate);
                let expected = if !initial {
                    (Ok(()), candidate)
                } else {
                    (Err(initial), initial)
                };
                assert_eq!(result, expected.0, "set_if_false result");
                assert_eq!(atomic.load(), expected.1, "set_if_false final state");

                let atomic = LoomAtomicBool::new(initial);
                let result = atomic.rmw(order).set_if_true(candidate);
                let expected = if initial {
                    (Ok(()), candidate)
                } else {
                    (Err(initial), initial)
                };
                assert_eq!(result, expected.0, "set_if_true result");
                assert_eq!(atomic.load(), expected.1, "set_if_true final state");
            }
        }
    });
}

#[test]
fn test_ordered_boolean_operations_match_independent_truth_table() {
    for order in ORDERS {
        verify_production_order(order);
        verify_loom_order(order);
    }
}

#[test]
fn test_default_container_boolean_operations_match_independent_truth_table() {
    for initial in [false, true] {
        for operand in [false, true] {
            let atomic = Atomic::new(initial);
            assert_eq!(atomic.fetch_and(operand), initial);
            assert_eq!(atomic.load(), initial && operand);

            let atomic = Atomic::new(initial);
            assert_eq!(atomic.fetch_or(operand), initial);
            assert_eq!(atomic.load(), initial || operand);

            let atomic = Atomic::new(initial);
            assert_eq!(atomic.fetch_xor(operand), initial);
            assert_eq!(atomic.load(), initial ^ operand);
        }

        let atomic = Atomic::new(initial);
        assert_eq!(atomic.fetch_not(), initial);
        assert_eq!(atomic.load(), !initial);

        let atomic = Atomic::new(initial);
        assert_eq!(atomic.fetch_set(), initial);
        assert!(atomic.load());

        let atomic = Atomic::new(initial);
        assert_eq!(atomic.fetch_clear(), initial);
        assert!(!atomic.load());

        for candidate in [false, true] {
            let atomic = Atomic::new(initial);
            let result = atomic.set_if_false(candidate);
            let expected = if !initial {
                (Ok(()), candidate)
            } else {
                (Err(initial), initial)
            };
            assert_eq!(result, expected.0);
            assert_eq!(atomic.load(), expected.1);

            let atomic = Atomic::new(initial);
            let result = atomic.set_if_true(candidate);
            let expected = if initial {
                (Ok(()), candidate)
            } else {
                (Err(initial), initial)
            };
            assert_eq!(result, expected.0);
            assert_eq!(atomic.load(), expected.1);
        }
    }

    for initial in [false, true] {
        loom::model(move || {
            for operand in [false, true] {
                let atomic = LoomAtomicBool::new(initial);
                assert_eq!(atomic.fetch_and(operand), initial);
                assert_eq!(atomic.load(), initial && operand);

                let atomic = LoomAtomicBool::new(initial);
                assert_eq!(atomic.fetch_or(operand), initial);
                assert_eq!(atomic.load(), initial || operand);

                let atomic = LoomAtomicBool::new(initial);
                assert_eq!(atomic.fetch_xor(operand), initial);
                assert_eq!(atomic.load(), initial ^ operand);
            }

            let atomic = LoomAtomicBool::new(initial);
            assert_eq!(atomic.fetch_not(), initial);
            assert_eq!(atomic.load(), !initial);

            let atomic = LoomAtomicBool::new(initial);
            assert_eq!(atomic.fetch_set(), initial);
            assert!(atomic.load());

            let atomic = LoomAtomicBool::new(initial);
            assert_eq!(atomic.fetch_clear(), initial);
            assert!(!atomic.load());

            for candidate in [false, true] {
                let atomic = LoomAtomicBool::new(initial);
                let result = atomic.set_if_false(candidate);
                let expected = if !initial {
                    (Ok(()), candidate)
                } else {
                    (Err(initial), initial)
                };
                assert_eq!(result, expected.0);
                assert_eq!(atomic.load(), expected.1);

                let atomic = LoomAtomicBool::new(initial);
                let result = atomic.set_if_true(candidate);
                let expected = if initial {
                    (Ok(()), candidate)
                } else {
                    (Err(initial), initial)
                };
                assert_eq!(result, expected.0);
                assert_eq!(atomic.load(), expected.1);
            }
        });
    }
}
