//! Test-only allocation guard.
//!
//! A test binary installs [`GuardAlloc`] as its global allocator:
//!
//! ```ignore
//! #[global_allocator]
//! static ALLOC: alloc_guard::GuardAlloc = alloc_guard::GuardAlloc;
//! ```
//!
//! and wraps real-time code in [`count_allocations`] (or [`assert_no_alloc`], which
//! panics if anything allocated). Only allocations made by the calling thread while
//! the scope is armed are counted, so tests running in parallel do not interfere.
//! Panicking inside the allocator is unsafe (a panic allocates), so the guard counts
//! and the check happens after the scope ends.

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;

thread_local! {
    // `const` init: no lazy allocation when the allocator first touches it.
    static ARMED: Cell<bool> = const { Cell::new(false) };
    static COUNT: Cell<usize> = const { Cell::new(0) };
}

/// Global allocator wrapping `System` that counts allocations and reallocations made
/// on the current thread while a guard scope is armed.
pub struct GuardAlloc;

#[inline]
fn note() {
    // try_with: during thread teardown the TLS slots may be gone; ignore then.
    let _ = ARMED.try_with(|armed| {
        if armed.get() {
            let _ = COUNT.try_with(|c| c.set(c.get() + 1));
        }
    });
}

// SAFETY: every method forwards to `System` with the caller's arguments unchanged;
// the counting touches only const-initialised thread-locals and never allocates.
unsafe impl GlobalAlloc for GuardAlloc {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        note();
        // SAFETY: forwarded unchanged; the caller upholds `GlobalAlloc::alloc`'s contract.
        unsafe { System.alloc(layout) }
    }

    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        note();
        // SAFETY: as for `alloc`.
        unsafe { System.alloc_zeroed(layout) }
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        note();
        // SAFETY: `ptr` and `layout` come from this allocator, which forwards to `System`.
        unsafe { System.realloc(ptr, layout, new_size) }
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        // SAFETY: `ptr` was allocated by `System` with `layout` (see `alloc`).
        unsafe { System.dealloc(ptr, layout) }
    }
}

/// Runs `f` with the guard armed on this thread; returns `f`'s result and the number
/// of allocations (including reallocations) it made. Requires [`GuardAlloc`] to be
/// the global allocator, otherwise the count is always 0 (see [`is_installed`]).
pub fn count_allocations<R>(f: impl FnOnce() -> R) -> (R, usize) {
    COUNT.with(|c| c.set(0));
    ARMED.with(|a| a.set(true));
    let r = f();
    ARMED.with(|a| a.set(false));
    (r, COUNT.with(|c| c.get()))
}

/// Runs `f` and panics (after it returns) if it allocated.
pub fn assert_no_alloc<R>(what: &str, f: impl FnOnce() -> R) -> R {
    let (r, n) = count_allocations(f);
    assert_eq!(
        n, 0,
        "{what}: {n} heap allocation(s) inside a real-time path"
    );
    r
}

/// True if [`GuardAlloc`] is the global allocator (a deliberate allocation is seen).
pub fn is_installed() -> bool {
    let (_, n) = count_allocations(|| std::hint::black_box(Box::new(1u8)));
    n > 0
}
