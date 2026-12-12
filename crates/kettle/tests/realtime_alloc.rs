//! Allocation guard (CLAUDE.md hard rule) for Kettle's real-time paths: building is
//! allowed to allocate, process / set / note_on / load_patch are not.

use alloc_guard::{GuardAlloc, count_allocations, is_installed};
use kettle::{BLOCK_FRAMES, Engine};
use kit::Instrument;

#[global_allocator]
static ALLOC: GuardAlloc = GuardAlloc;

#[test]
fn realtime_paths_do_not_allocate() {
    assert!(
        is_installed(),
        "guard allocator not active: the test would prove nothing"
    );
    for fs in [48_000.0f32, 96_000.0, 192_000.0] {
        let mut e = <Engine as Instrument>::new(fs, 7).unwrap();
        let mut block = [0.0f32; BLOCK_FRAMES];
        let patch: Vec<f32> = kettle::params::PATCH_CONTROLS
            .iter()
            .map(|c| c.max)
            .collect();
        let (_, n) = count_allocations(|| {
            e.note_on(48, 120);
            for i in 0..<Engine as Instrument>::param_count() {
                Instrument::set(&mut e, i, 7.0);
                e.process(&mut block);
            }
            e.load_patch(&patch);
            for i in 0..kettle::jacks::INPUTS {
                e.connect(i, (i * 5) % kettle::jacks::OUTPUTS);
            }
            for _ in 0..50 {
                e.process(&mut block);
            }
            e.disconnect(3);
            e.set_settings(&[3.0]);
            for _ in 0..200 {
                e.process(&mut block);
            }
            e.set_settings(&[3.0, 1.0]); // MIDI clock source
            e.disconnect(kettle::jacks::IN_ADV_CLOCK);
            for status in [0xFA, 0xF8, 0xF8, 0xFC, 0xFB, 0xF8, 0xFE] {
                e.midi_realtime(status);
                e.process(&mut block);
            }
            // The trait paths the WASM host uses (K4.4/K5.4).
            Instrument::set_cable(&mut e, 0, Some(6));
            Instrument::set_cable(&mut e, 0, None);
            let mut sum = 0.0f32;
            for k in 0..<Engine as Instrument>::INDICATORS.len() {
                sum += Instrument::indicator(&e, k);
            }
            assert!(sum.is_finite());
            e.settle(0.01);
        });
        assert_eq!(n, 0, "{fs}: {n} allocations in real-time paths");
    }
}
