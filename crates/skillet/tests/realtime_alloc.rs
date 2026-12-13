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

/// S3.12: the panel, memory, MIDI and TEMPO jack paths added in S3.4–S3.10.
#[test]
fn panel_memory_midi_and_tempo_jack_paths_do_not_allocate() {
    assert!(is_installed());
    let mut e = <Engine as Instrument>::new(48_000.0, 7).unwrap();
    let mut block = [0.0f32; BLOCK_FRAMES];
    let press = |e: &mut Engine, ids: &[&str]| {
        for id in ids {
            e.set(id, 1.0);
        }
        for id in ids.iter().rev() {
            e.set(id, 0.0);
        }
    };
    let (_, n) = count_allocations(|| {
        // Auto save, program changes (selection, delayed while running), ASSIGN modes.
        let mut s = [0.0f32; 13];
        for (k, v) in s.iter_mut().enumerate() {
            *v = e.setting(k);
        }
        s[8] = 1.0;
        Instrument::set_settings(&mut e, &s);
        Instrument::midi_message(&mut e, 0xC0, 3, 0);
        press(&mut e, &["run_stop"]);
        Instrument::midi_message(&mut e, 0xC0, 9, 0);
        Instrument::midi_message(&mut e, 0xC0, 75, 0);
        for _ in 0..20 {
            e.process(&mut block);
        }
        // CC 5, 64, 65 and all notes off.
        for (c, v) in [(5, 90), (64, 127), (65, 0), (65, 127), (123, 0), (64, 0)] {
            Instrument::midi_message(&mut e, 0xB0, c, v);
            Instrument::note_on(&mut e, 60, 100);
            Instrument::note_off(&mut e, 60);
            e.process(&mut block);
        }
        press(&mut e, &["run_stop"]);
        // Record with MIDI notes and panel keys; step mode edits; combos.
        press(&mut e, &["shift", "run_stop"]);
        for n in [60u8, 62, 64] {
            Instrument::note_on(&mut e, n, 110);
            Instrument::note_off(&mut e, n);
            press(&mut e, &["step_3"]);
            press(&mut e, &["hold_rest"]);
        }
        press(&mut e, &["run_stop"]);
        press(&mut e, &["shift", "step"]);
        press(&mut e, &["step_5"]);
        press(&mut e, &["set_end"]);
        press(&mut e, &["step_8"]);
        press(&mut e, &["shift", "step_2"]);
        e.set("step_gate", 8.0);
        e.set("step_glide", 4.0);
        press(&mut e, &["reset_accent"]);
        press(&mut e, &["kb"]);
        press(&mut e, &["shift", "kb"]);
        press(&mut e, &["kb", "step", "step_3"]);
        press(&mut e, &["pattern_bank", "step_4"]);
        press(&mut e, &["shift", "pattern_bank", "step"]);
        press(&mut e, &["pattern_bank", "reset_accent"]);
        press(&mut e, &["shift", "reset_accent", "pattern_bank"]);
        // The save hold timer: a second of SHIFT + RUN/STOP, a destination, save.
        e.set("shift", 1.0);
        e.set("run_stop", 1.0);
        for _ in 0..(48_000 / BLOCK_FRAMES + 2) {
            e.process(&mut block);
        }
        e.set("run_stop", 0.0);
        e.set("shift", 0.0);
        press(&mut e, &["step"]);
        press(&mut e, &["shift", "run_stop"]);
        // The four TEMPO jack modes, with pulses and levels.
        for mode in 0..4 {
            s[3] = mode as f32;
            Instrument::set_settings(&mut e, &s);
            press(&mut e, &["run_stop"]);
            for k in 0..8 {
                let v = if k % 2 == 0 { 5.0 } else { -2.0 };
                Instrument::set_jack_external(&mut e, jacks::IN_TEMPO, Some(v));
                e.process(&mut block);
            }
            Instrument::set_jack_external(&mut e, jacks::IN_TEMPO, None);
            press(&mut e, &["run_stop"]);
        }
        // Every ASSIGN source, with clock output swing on and off (S4.2).
        press(&mut e, &["run_stop"]);
        for mode in 0..16 {
            s[9] = mode as f32;
            s[10] = if mode % 2 == 0 { 4.0 } else { 24.0 };
            s[11] = (mode % 2) as f32;
            s[12] = 1.0;
            Instrument::set_settings(&mut e, &s);
            for _ in 0..4 {
                e.process(&mut block);
            }
        }
        press(&mut e, &["run_stop"]);
        e.settle(0.01);
    });
    assert_eq!(
        n, 0,
        "{n} allocations in the panel, memory, MIDI and jack paths"
    );
}
