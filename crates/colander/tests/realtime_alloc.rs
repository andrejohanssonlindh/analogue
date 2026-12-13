//! Allocation guard (CLAUDE.md hard rule) for Colander's real-time paths.
use alloc_guard::{GuardAlloc, count_allocations, is_installed};
use colander::{BLOCK_FRAMES, Engine};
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
        let patch: Vec<f32> = colander::params::PATCH_CONTROLS
            .iter()
            .map(|c| c.max)
            .collect();
        let (_, n) = count_allocations(|| {
            Instrument::note_on(&mut e, 48, 120);
            for i in 0..<Engine as Instrument>::param_count() {
                Instrument::set(&mut e, i, 7.0);
                e.process(&mut block);
            }
            e.load_patch(&patch);
            Instrument::set_settings(&mut e, &[3.0, 20.0]);
            for i in 0..colander::jacks::INPUTS {
                Instrument::set_cable(&mut e, i, Some((i * 5) % colander::jacks::OUTPUTS));
            }
            Instrument::set_cable(&mut e, 0, None);
            Instrument::set_jack_external(&mut e, 1, Some(2.0));
            for _ in 0..50 {
                e.process(&mut block);
            }
            // C3: the transport with every generator on both sequencers (the max patch),
            // kit::clockdiv's pulse() on each base pulse, MIDI clock, the buttons and
            // the hold functions, both rhythm logics.
            e.set("play", 1.0);
            for logic in [0.0, 1.0] {
                Instrument::set_settings(&mut e, &[0.0, 0.0, logic]);
                for _ in 0..40 {
                    e.process(&mut block);
                }
            }
            for id in [
                "reset",
                "next",
                "trigger",
                "seq_out_wide",
                "seq_out_unquantized",
            ] {
                e.set(id, 1.0);
                e.process(&mut block);
                e.set(id, 0.0);
            }
            for _ in 0..30 {
                Instrument::midi_realtime(&mut e, 0xF8);
                e.process(&mut block);
            }
            // The CC table (it sets controls on the audio thread).
            for cc in [
                4u8, 36, 12, 44, 23, 55, 24, 56, 28, 60, 29, 61, 91, 103, 104, 105, 106, 113,
            ] {
                Instrument::midi_message(&mut e, 0xB0, cc, 100);
                e.process(&mut block);
            }
            Instrument::midi_realtime(&mut e, 0xFA);
            Instrument::midi_realtime(&mut e, 0xFC);
            Instrument::midi_realtime(&mut e, 0xFB);
            Instrument::midi_message(&mut e, 0xB0, 123, 0);
            Instrument::note_off(&mut e, 48);
            for k in 0..<Engine as Instrument>::INDICATORS.len() {
                let _ = Instrument::indicator(&e, k);
            }
            for k in 0..colander::jacks::OUTPUTS {
                let _ = Instrument::jack_out(&e, k);
            }
            e.process(&mut block);
        });
        assert_eq!(n, 0, "{n} allocations at {fs} Hz");
    }
}
