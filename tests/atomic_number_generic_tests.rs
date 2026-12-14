use qubit_atomic::atomic::{Atomic, AtomicNumber};

fn add<T: AtomicNumber>(a: &Atomic<T>, delta: T) -> T {
    a.fetch_add(delta)
}

fn subtract<T: AtomicNumber>(a: &Atomic<T>, delta: T) -> T {
    a.fetch_sub(delta)
}

#[test]
fn generic_atomic_number_supports_add_and_subtract() {
    let value = Atomic::new(5_i32);

    assert_eq!(add(&value, 3), 5);
    assert_eq!(subtract(&value, 2), 8);
    assert_eq!(value.load(), 6);
}
