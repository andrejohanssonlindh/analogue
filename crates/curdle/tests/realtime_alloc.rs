//! Allocation guard (CLAUDE.md hard rule) for Curdle's real-time paths.
use alloc_guard::{GuardAlloc, count_allocations, is_installed};
use curdle::{BLOCK_FRAMES, Engine};
use kit::Instrument;

#[global_allocator]
static ALLOC: GuardAlloc = GuardAlloc;

#[test]
fn realtime_paths_do_not_allocate() {
    assert!(
        is_installed(),
        "guard allocator not active: the test would prove nothing"
    );
    for fs in [48_000.0f32, 96_000.0] {
        let mut e = <Engine as Instrument>::new(fs, 7).unwrap();
        let mut l = [0.0f32; BLOCK_FRAMES];
        let mut r = [0.0f32; BLOCK_FRAMES];
        let patch: Vec<f32> = curdle::params::PATCH_CONTROLS
            .iter()
            .map(|c| c.max)
            .collect();
        let (_, n) = count_allocations(|| {
            for k in [48, 52, 55, 59, 62] {
                Instrument::note_on(&mut e, k, 110);
            }
            for i in 0..<Engine as Instrument>::param_count() {
                Instrument::set(&mut e, i, 7.0);
                e.process_audio([&[], &[]], [&mut l, &mut r]);
            }
            Instrument::load_patch(&mut e, &patch);
            e.set_settings(&[2.0]);
            e.process_audio([&[], &[]], [&mut l, &mut r]);
            for k in 0..<Engine as Instrument>::INDICATORS.len() {
                let _ = Instrument::indicator(&e, k);
            }
            Instrument::note_off(&mut e, 48);
            Instrument::process(&mut e, &mut l);
        });
        assert_eq!(n, 0, "allocations in the real-time paths at {fs} Hz");
    }
}
