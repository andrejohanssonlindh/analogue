//! S3.5: transport and performance functions.
//! - RUN/STOP pauses on the step played and resumes from the next [SM p.29].
//! - RESET returns to step 1, which repeats while held; HOLD repeats the current step
//!   [SM p.29][SM p.57].
//! - The RUN/STOP, RESET and HOLD jacks: levels from +3.2 V, the last action wins, a
//!   clock at RUN/STOP steps like repeated presses [SM p.57].
//! - Live accent, mute and ratchet while SHIFT is held [SM p.30][SM p.42].
//! - Live transpose from keys and MIDI notes, from the low C of octave 4 (row 32)
//!   [SM p.30][SM p.43][SM p.57].
//! - Delay pattern change and load saved timing [SM p.38][SM p.62].

use kit::Instrument;
use skillet::Engine;
use skillet::jacks;

const FS: f32 = 48_000.0;
/// 120 BPM sixteenths.
const STEP: usize = 6000;

fn tempo_knob(bpm: f32) -> f32 {
    10.0 * (bpm / 20.0).ln() / 15.0f32.ln()
}

fn engine() -> Engine {
    let mut e = Engine::new(FS, 9);
    {
        let p = &mut e.memory_mut().active;
        p.set_end(4);
        for (i, s) in p.steps.iter_mut().enumerate().take(4) {
            s.note_v = i as f32; // step k plays k volts
        }
    }
    e.set("tempo", tempo_knob(120.0));
    e
}

fn press(e: &mut Engine, id: &str) {
    e.set(id, 1.0);
    e.set(id, 0.0);
}

/// Renders `n` samples; the pattern steps that start, in order.
fn steps(e: &mut Engine, n: usize) -> Vec<usize> {
    let mut s = [0.0f32; 1];
    let mut out = Vec::new();
    for _ in 0..n {
        let before = e.sequencer().plays();
        e.process(&mut s);
        if e.sequencer().plays() != before {
            out.push(e.sequencer().step());
        }
    }
    out
}

/// Renders `n` samples; how many times the GATE output rises.
fn gate_rises(e: &mut Engine, n: usize) -> usize {
    let mut s = [0.0f32; 1];
    let (mut was, mut k) = (e.outputs()[jacks::OUT_GATE] > 2.5, 0);
    for _ in 0..n {
        e.process(&mut s);
        let g = e.outputs()[jacks::OUT_GATE] > 2.5;
        k += usize::from(g && !was);
        was = g;
    }
    k
}

#[test]
fn run_stop_pauses_and_resumes_from_the_next_step() {
    let mut e = engine();
    press(&mut e, "run_stop");
    assert_eq!(steps(&mut e, 3 * STEP - 10), [1, 2]);
    assert_eq!(e.sequencer().step(), 2);
    press(&mut e, "run_stop");
    assert!(steps(&mut e, 3 * STEP).is_empty(), "paused");
    assert!(!e.gate(), "the note ends");
    press(&mut e, "run_stop");
    assert_eq!(
        e.sequencer().step(),
        3,
        "resumes from the next step at once"
    );
    assert_eq!(steps(&mut e, STEP + 10), [0], "and loops round");
}

#[test]
fn reset_returns_to_step_one_and_repeats_it_while_held() {
    let mut e = engine();
    press(&mut e, "run_stop");
    steps(&mut e, 2 * STEP + 100);
    assert_eq!(e.sequencer().step(), 2);
    e.set("reset_accent", 1.0);
    assert_eq!(e.sequencer().step(), 0, "RESET plays step 1 at once");
    assert_eq!(steps(&mut e, 3 * STEP), [0, 0, 0], "repeated while held");
    e.set("reset_accent", 0.0);
    assert_eq!(steps(&mut e, 2 * STEP), [1, 2]);
    // Stopped, RESET makes the next start begin at step 1.
    press(&mut e, "run_stop");
    press(&mut e, "reset_accent");
    press(&mut e, "run_stop");
    assert_eq!(e.sequencer().step(), 0);
}

#[test]
fn hold_repeats_the_current_step() {
    let mut e = engine();
    press(&mut e, "run_stop");
    steps(&mut e, STEP + 100);
    e.set("hold_rest", 1.0);
    assert_eq!(steps(&mut e, 3 * STEP), [1, 1, 1]);
    e.set("hold_rest", 0.0);
    assert_eq!(steps(&mut e, 2 * STEP), [2, 3]);
}

#[test]
fn transport_jacks_are_levels_from_3_2_volts() {
    let mut e = engine();
    e.set_jack_external(jacks::IN_RUN_STOP, Some(3.0));
    assert!(steps(&mut e, 100).is_empty(), "3.0 V is low");
    assert!(!e.sequencer().running());
    e.set_jack_external(jacks::IN_RUN_STOP, Some(3.4));
    steps(&mut e, 10);
    assert!(e.sequencer().running(), "3.4 V runs");
    // The last action wins: the button stops it while the jack is still high.
    press(&mut e, "run_stop");
    assert!(!e.sequencer().running());
    e.set_jack_external(jacks::IN_RUN_STOP, Some(0.0));
    steps(&mut e, 10);
    e.set_jack_external(jacks::IN_RUN_STOP, Some(5.0));
    steps(&mut e, 10);
    assert!(e.sequencer().running());
    e.set_jack_external(jacks::IN_RUN_STOP, Some(0.0));
    steps(&mut e, 10);
    assert!(!e.sequencer().running(), "low stops");
    // A clock at RUN/STOP: one step per pulse, the internal clock not synchronised.
    let mut got = Vec::new();
    for _ in 0..4 {
        e.set_jack_external(jacks::IN_RUN_STOP, Some(5.0));
        got.extend(steps(&mut e, 200));
        e.set_jack_external(jacks::IN_RUN_STOP, Some(0.0));
        got.extend(steps(&mut e, 800));
    }
    assert_eq!(got.len(), 4, "{got:?}");
    for w in got.windows(2) {
        assert_eq!(w[1], (w[0] + 1) % 4, "{got:?}");
    }
    e.set_jack_external(jacks::IN_RUN_STOP, None);
    // RESET and HOLD jacks.
    press(&mut e, "run_stop");
    steps(&mut e, STEP + 100);
    e.set_jack_external(jacks::IN_HOLD, Some(5.0));
    let held = steps(&mut e, 2 * STEP);
    assert!(held.iter().all(|&s| s == held[0]), "{held:?}");
    e.set_jack_external(jacks::IN_HOLD, Some(0.0));
    e.set_jack_external(jacks::IN_RESET, Some(5.0));
    let r = steps(&mut e, 2 * STEP + 100);
    assert!(r.iter().all(|&s| s == 0), "{r:?}");
    e.set_jack_external(jacks::IN_RESET, None);
    assert_eq!(
        steps(&mut e, STEP),
        [1],
        "advances from step 1 when RESET falls"
    );
}

#[test]
fn live_accent_mute_and_ratchet_while_shift_is_held() {
    let mut e = engine();
    press(&mut e, "run_stop");
    steps(&mut e, 100);
    assert!(!e.accent());
    e.set("shift", 1.0);
    e.set("reset_accent", 1.0);
    steps(&mut e, STEP);
    assert!(e.accent(), "live accent");
    assert_eq!(e.sequencer().step(), 1, "SHIFT + ACCENT does not reset");
    e.set("reset_accent", 0.0);
    steps(&mut e, STEP);
    assert!(!e.accent(), "only while both are held");
    // Live mute: the sequencer moves on, the gate stays low.
    e.set("hold_rest", 1.0);
    assert_eq!(gate_rises(&mut e, 2 * STEP), 0);
    assert!(e.sequencer().plays() >= 4);
    e.set("hold_rest", 0.0);
    // Live ratchet 3: three hits a step while SHIFT is held.
    e.set("live_ratchet", 3.0);
    steps(&mut e, STEP - 50); // to the next step
    assert_eq!(gate_rises(&mut e, 2 * STEP), 6);
    e.set("shift", 0.0);
    steps(&mut e, STEP);
    assert_eq!(
        gate_rises(&mut e, 2 * STEP),
        2,
        "back to the stored ratchet"
    );
}

#[test]
fn keys_and_midi_notes_transpose_a_running_pattern() {
    let mut e = engine();
    press(&mut e, "run_stop");
    steps(&mut e, 100);
    e.note_on(60, 100); // C4 = 0 V: +1 V from the low C of octave 4
    assert!(
        (e.outputs()[jacks::OUT_KB] - 0.0).abs() < 1e-3,
        "the current step keeps its note"
    );
    assert_eq!(steps(&mut e, STEP), [1]);
    assert!((e.outputs()[jacks::OUT_KB] - 2.0).abs() < 1e-3);
    e.note_off(60);
    steps(&mut e, STEP);
    assert!(
        (e.outputs()[jacks::OUT_KB] - 3.0).abs() < 1e-3,
        "kept after release"
    );
    // A MIDI note on: the low C of octave 4 is no transposition.
    Instrument::midi_message(&mut e, 0x90, 48, 100);
    e.note_on(48, 100);
    steps(&mut e, STEP);
    assert!(
        (e.outputs()[jacks::OUT_KB] - 3.0).abs() < 1e-3,
        "step 3 untransposed"
    );
    assert_eq!(e.transpose_v(), 0.0);
}

#[test]
fn delay_pattern_change_and_load_saved_timing() {
    for (delay, load) in [(true, true), (false, true), (true, false)] {
        let mut e = engine();
        let mut s: Vec<f32> = (0..Engine::SETTINGS.len()).map(|k| e.setting(k)).collect();
        s[6] = f32::from(u8::from(delay));
        s[7] = f32::from(u8::from(load));
        e.set_settings(&s);
        // Location 5: two steps at 4 V and 5 V, eighth notes.
        let mut other = e.memory().active;
        other.set_end(2);
        other.steps[0].note_v = 4.0;
        other.steps[1].note_v = 5.0;
        other.division = 13; // 1/8
        e.memory_mut().active = other;
        e.memory_mut().save(5);
        e.memory_mut().select(0);
        e.memory_mut().active.set_end(4);
        press(&mut e, "run_stop");
        steps(&mut e, STEP + 100); // on step 1
        e.select_pattern(5);
        let got = steps(&mut e, 4 * STEP);
        if delay {
            // Steps 2 and 3 finish the pass, then the new pattern from its first step.
            assert_eq!(&got[..3], &[2, 3, 0], "delay {delay}: {got:?}");
            assert_eq!(e.memory().location(), 5);
        } else {
            assert_eq!(got[0], 1, "now: the new pattern's second step comes next");
            assert_eq!(e.memory().location(), 5);
        }
        let division = e.memory().active.division;
        assert_eq!(division, if load { 13 } else { 16 }, "load {load}");
        assert!((e.outputs()[jacks::OUT_KB] - 4.0).abs() < 1.01);
    }
}
