use qubit_atomic::AtomicSignedCount;
use std::sync::Arc;
use std::thread;

#[test]
fn constructors_traits_and_sign_checks() {
    const VALUE: AtomicSignedCount = AtomicSignedCount::new(-2);
    const ZERO: AtomicSignedCount = AtomicSignedCount::zero();
    assert!(VALUE.is_negative());
    assert!(AtomicSignedCount::new(1).is_positive());
    assert!(ZERO.is_zero());
    assert_eq!(AtomicSignedCount::default().load_seq_cst(), 0);
    assert_eq!(AtomicSignedCount::from(-5).load_relaxed(), -5);
    assert_eq!(
        format!("{} {VALUE:?}", VALUE),
        "-2 AtomicSignedCount { value: -2 }"
    );
}

#[test]
fn checked_arithmetic_accepts_negative_delta_and_reports_observation() {
    let c = AtomicSignedCount::new(3);
    assert_eq!(c.add(-5), -2);
    assert_eq!(c.try_sub(-3), Ok(1));
    assert_eq!(
        AtomicSignedCount::new(isize::MAX).try_inc(),
        Err(isize::MAX)
    );
    assert_eq!(
        AtomicSignedCount::new(isize::MIN).try_dec(),
        Err(isize::MIN)
    );
    assert_eq!(c.relaxed().try_add(-4), Ok(-3));
}

#[test]
fn panicking_boundaries_leave_value_unchanged() {
    for (start, run) in [(isize::MAX, 0usize), (isize::MIN, 1usize)] {
        let c = AtomicSignedCount::new(start);
        let result = std::panic::catch_unwind(|| if run == 0 { c.inc() } else { c.dec() });
        assert!(result.is_err());
        assert_eq!(c.load(), start);
    }
}

#[test]
fn concurrent_additions_are_all_committed() {
    let count = Arc::new(AtomicSignedCount::zero());
    let threads: Vec<_> = (0..4)
        .map(|_| {
            let count = Arc::clone(&count);
            thread::spawn(move || {
                for _ in 0..500 {
                    count.inc();
                }
            })
        })
        .collect();
    for handle in threads {
        handle.join().unwrap();
    }
    assert_eq!(count.load(), 2_000);
}
