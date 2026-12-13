//! Allocation guard (CLAUDE.md hard rule) for Skillet's real-time paths.
use alloc_guard::{GuardAlloc, count_allocations, is_installed};
use kit::Instrument;
use skillet::{BLOCK_FRAMES, Engine, jacks};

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
        let patch: Vec<f32> = skillet::params::PATCH_CONTROLS
            .iter()
            .map(|c| c.max)
            .collect();
        let mut data = vec![0.0f32; skillet::pattern::BANK_LEN];
        let (_, n) = count_allocations(|| {
            Instrument::note_on(&mut e, 48, 120);
            for i in 0..<Engine as Instrument>::param_count() {
                Instrument::set(&mut e, i, 7.0);
                e.process(&mut block);
            }
            e.load_patch(&patch);
            for i in 0..jacks::INPUTS {
                e.connect(i, (i * 5) % jacks::OUTPUTS);
            }
            for _ in 0..50 {
                e.process(&mut block);
            }
            e.disconnect(jacks::IN_GATE);
            Instrument::set_settings(&mut e, &[3.0]);
            for (s, a, b) in [
                (0xE0, 0, 96),
                (0xB0, 101, 0),
                (0xB0, 100, 0),
                (0xB0, 6, 7),
                (0xB0, 123, 0),
            ] {
                Instrument::midi_message(&mut e, s, a, b);
                e.process(&mut block);
            }
            Instrument::note_off(&mut e, 48);
            // The sequencer: RUN/STOP, MIDI clock and transport, steps with ratchets.
            e.memory_mut().active.steps[0].ratchet = 4;
            e.set("run_stop", 1.0);
            e.set("run_stop", 0.0);
            for s in [0xFA, 0xF8, 0xF8, 0xFC, 0xFB, 0xF8] {
                Instrument::midi_realtime(&mut e, s);
                e.process(&mut block);
            }
            // Data blocks (J5): read and write both without allocating.
            for k in 0..<Engine as Instrument>::DATA.len() {
                let n = <Engine as Instrument>::data_len(k);
                let buf = &mut data[..n];
                Instrument::data(&e, k, buf);
                buf[0] = 3.0;
                Instrument::set_data(&mut e, k, buf);
            }
            Instrument::set_cable(&mut e, 0, Some(6));
            Instrument::set_cable(&mut e, 0, None);
            Instrument::set_jack_external(&mut e, jacks::IN_GATE, Some(5.0));
            e.process(&mut block);
            Instrument::set_jack_external(&mut e, jacks::IN_GATE, None);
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
