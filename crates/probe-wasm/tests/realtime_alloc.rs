//! Allocation guard (CLAUDE.md hard rule) for the ABI 10 audio path of `export_wasm!`:
//! audio in, `process_audio`, stereo out, and the transport each block.
use alloc_guard::{GuardAlloc, count_allocations, is_installed};
use probe_wasm::*;

#[global_allocator]
static ALLOC: GuardAlloc = GuardAlloc;

#[test]
fn the_audio_path_does_not_allocate() {
    assert!(
        is_installed(),
        "guard allocator not active: the test would prove nothing"
    );
    assert_eq!(inst_init(48_000.0, 3, 0), 1);
    let (_, n) = count_allocations(|| {
        for k in 0..64 {
            let p = inst_audio_in_ptr();
            // SAFETY: the input buffer holds 2 * MAX_FRAMES floats.
            unsafe { *p.add(k) = 0.5 };
            inst_set(0, 0.5 + k as f32 / 64.0);
            inst_transport(120.0, k as f64 / 8.0, 1);
            if k % 8 == 0 {
                inst_set(2, 1.0);
            }
            inst_process(128);
        }
    });
    assert_eq!(n, 0, "the audio path allocated {n} times");
}
