//! P3.5: the guard catches deliberate allocations and ignores code that does not
//! allocate.

use alloc_guard::{GuardAlloc, assert_no_alloc, count_allocations, is_installed};

#[global_allocator]
static ALLOC: GuardAlloc = GuardAlloc;

#[test]
fn catches_box_vec_string_and_growth() {
    assert!(is_installed());
    let (_, n) = count_allocations(|| std::hint::black_box(Box::new([0u8; 64])));
    assert_eq!(n, 1);
    let (_, n) = count_allocations(|| std::hint::black_box(vec![1.0f32; 128]));
    assert_eq!(n, 1);
    let (_, n) = count_allocations(|| std::hint::black_box(format!("{}", 42)));
    assert!(n >= 1);
    let mut v: Vec<u32> = Vec::with_capacity(1);
    let (_, n) = count_allocations(|| {
        for i in 0..100 {
            v.push(i); // growth reallocates
        }
    });
    assert!(n >= 1);
}

#[test]
#[should_panic(expected = "heap allocation")]
fn assert_no_alloc_panics_on_allocation() {
    assert_no_alloc("deliberate", || std::hint::black_box(vec![0u8; 16]));
}

#[test]
fn quiet_code_passes() {
    let mut buf = [0.0f32; 256];
    let s = assert_no_alloc("arithmetic", || {
        for (i, b) in buf.iter_mut().enumerate() {
            *b = (i as f32).sin();
        }
        buf.iter().sum::<f32>()
    });
    assert!(s.is_finite());
}

#[test]
fn other_threads_are_not_counted() {
    use std::sync::{Arc, Barrier};
    // The helper thread is spawned (which allocates) before the guard is armed; it
    // then allocates while this thread's guard is armed. Only this thread counts.
    let start = Arc::new(Barrier::new(2));
    let done = Arc::new(Barrier::new(2));
    let (s2, d2) = (start.clone(), done.clone());
    let helper = std::thread::spawn(move || {
        s2.wait();
        std::hint::black_box(vec![0u8; 1024]);
        d2.wait();
    });
    let (_, n) = count_allocations(|| {
        start.wait();
        done.wait();
    });
    helper.join().unwrap();
    assert_eq!(n, 0, "allocations on another thread were counted");
}
