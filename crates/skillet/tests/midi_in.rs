//! S3.9: MIDI in, per message [SM p.56–57]. Notes play, transpose or enter steps by state;
//! velocity ≥ 96 sets the edited step's accent; program changes 1–64 select patterns and
//! 71–86 the ASSIGN mode; CC 5, 64, 65 (§5 row 34, D-100); pressure, velocity, bend and
//! CC 1/2/4/7 kept for ASSIGN; the MIDI LED.

use kit::Instrument;
use skillet::Engine;
use skillet::engine::note_volts;
use skillet::jacks;

const FS: f32 = 48_000.0;
/// Indicator index of the MIDI LED.
const MIDI_LED: usize = 4;

fn press(e: &mut Engine, id: &str) {
    e.set(id, 1.0);
    e.set(id, 0.0);
}

fn render(e: &mut Engine, n: usize) {
    let mut b = vec![0.0f32; n];
    e.process(&mut b);
}

fn kb(e: &Engine) -> f32 {
    e.outputs()[jacks::OUT_KB]
}

#[test]
fn notes_play_with_the_manuals_note_range() {
    let mut e = Engine::new(FS, 1);
    for (n, v) in [
        (0u8, -5.0f32),
        (60, 0.0),
        (120, 5.0),
        (121, note_volts(109)),
    ] {
        e.note_on(n, 100);
        render(&mut e, 64);
        assert!(e.gate());
        assert!((kb(&e) - v).abs() < 1e-3, "note {n}: {} V", kb(&e));
        e.note_off(n);
        render(&mut e, 16);
        assert!(!e.gate());
    }
    assert!((note_volts(121) - (109.0 - 60.0) / 12.0).abs() < 1e-6);
}

#[test]
fn notes_transpose_while_running_and_enter_steps_while_editing() {
    let mut e = Engine::new(FS, 1);
    // Running: a note transposes, it does not play on its own [SM p.56].
    press(&mut e, "run_stop");
    render(&mut e, 100);
    e.note_on(60, 100);
    assert!((e.transpose_v() - 1.0).abs() < 1e-6);
    e.note_off(60);
    press(&mut e, "run_stop");
    // KB record: notes enter steps; velocity ≥ 96 turns the accent on, lower off [SM p.57].
    e.memory_mut().active.initialize();
    e.set("shift", 1.0);
    press(&mut e, "run_stop");
    e.set("shift", 0.0);
    assert!(e.editor().recording);
    for (n, vel) in [(62u8, 96u8), (64, 95), (65, 127)] {
        e.note_on(n, vel);
        e.note_off(n);
    }
    let p = &e.memory().active;
    assert_eq!(p.len(), 3);
    assert!((p.steps[0].note_v - note_volts(62)).abs() < 1e-6);
    assert_eq!(
        [p.steps[0].accent, p.steps[1].accent, p.steps[2].accent],
        [true, false, true]
    );
    press(&mut e, "run_stop");
    // STEP mode, a step edited while running: the note and accent go into it.
    e.set("shift", 1.0);
    press(&mut e, "step");
    e.set("shift", 0.0);
    press(&mut e, "run_stop");
    e.set("shift", 1.0);
    press(&mut e, "step_2");
    e.set("shift", 0.0);
    e.note_on(67, 50);
    e.note_off(67);
    let s = e.memory().active.steps[1];
    assert!((s.note_v - note_volts(67)).abs() < 1e-6);
    assert!(!s.accent);
    // Panel keys leave the accent alone (only MIDI velocity sets it).
    e.memory_mut().active.steps[1].accent = true;
    press(&mut e, "step_3");
    assert!(e.memory().active.steps[1].accent);
}

#[test]
fn program_changes_select_patterns_and_assign_modes() {
    let mut e = Engine::new(FS, 1);
    e.memory_mut().active.steps[0].note_v = 0.5;
    e.midi_message(0xC0, 2, 0); // program 3
    assert_eq!(e.memory().location(), 2);
    e.midi_message(0xC0, 63, 0); // program 64
    assert_eq!(e.memory().location(), 63);
    e.midi_message(0xC0, 66, 0); // program 67: nothing
    assert_eq!(e.memory().location(), 63);
    assert_eq!(
        e.assign_mode(),
        1,
        "default: the sequencer clock, the second mode"
    );
    e.midi_message(0xC0, 70, 0); // program 71: the first ASSIGN mode
    assert_eq!(e.assign_mode(), 0);
    e.midi_message(0xC0, 85, 0); // program 86: the 16th
    assert_eq!(e.assign_mode(), 15);
    e.midi_message(0xC0, 86, 0); // program 87: nothing
    assert_eq!(e.assign_mode(), 15);
    // While running with delay pattern change on, the change waits for the pattern's end.
    press(&mut e, "run_stop");
    render(&mut e, 100);
    e.midi_message(0xC0, 4, 0);
    assert_eq!(e.memory().location(), 63);
    assert_eq!(e.sequencer().pending(), Some(4));
}

#[test]
fn cc_64_sustains_cc_5_sets_glide_time_cc_65_turns_glide_off() {
    let mut e = Engine::new(FS, 1);
    // CC 64 ≥ 64 holds the gate past the note off; < 64 lets it go.
    e.midi_message(0xB0, 64, 127);
    e.note_on(60, 100);
    e.note_off(60);
    render(&mut e, 100);
    assert!(e.gate(), "sustained");
    e.midi_message(0xB0, 64, 0);
    render(&mut e, 16);
    assert!(!e.gate());
    // A note pressed again under the pedal is not let go by the pedal's release.
    e.midi_message(0xB0, 64, 127);
    e.note_on(62, 100);
    e.note_off(62);
    e.note_on(62, 100);
    e.midi_message(0xB0, 64, 0);
    render(&mut e, 16);
    assert!(e.gate(), "still held by its key");
    e.note_off(62);
    render(&mut e, 16);

    // CC 5 sets the glide time (GLIDE at 0): a legato octave takes a while.
    let glide_after = |e: &mut Engine| {
        e.note_on(48, 100);
        render(e, 2000);
        e.note_on(60, 100);
        render(e, 4800);
        let v = kb(e);
        e.note_off(60);
        e.note_off(48);
        render(e, 16);
        v
    };
    assert!(glide_after(&mut e) > -0.01, "GLIDE off: jumps");
    e.midi_message(0xB0, 5, 100);
    assert!(glide_after(&mut e) < -0.1, "CC 5: glides");
    // Another knob does not undo it; GLIDE does (row 34).
    e.set("cutoff", 6.0);
    assert!(glide_after(&mut e) < -0.1);
    e.set("glide", 0.0);
    assert!(glide_after(&mut e) > -0.01);
    // CC 65 < 64: glide off whatever the knob; ≥ 64 on again.
    e.set("glide", 6.0);
    assert!(glide_after(&mut e) < -0.1);
    e.midi_message(0xB0, 65, 0);
    assert!(glide_after(&mut e) > -0.01, "CC 65 off");
    e.midi_message(0xB0, 65, 127);
    assert!(glide_after(&mut e) < -0.1, "CC 65 on");
}

#[test]
fn assign_sources_are_kept_and_the_led_flashes() {
    let mut e = Engine::new(FS, 1);
    let m = e.midi_cv();
    assert_eq!((m.velocity, m.pressure, m.bend), (-5.0, -5.0, 0.0));
    e.note_on(60, 127);
    e.midi_message(0xD0, 0, 0);
    e.midi_message(0xB0, 1, 127);
    e.midi_message(0xB0, 2, 64);
    e.midi_message(0xB0, 4, 0);
    e.midi_message(0xB0, 7, 127);
    e.midi_message(0xE0, 0x7F, 0x7F);
    let m = e.midi_cv();
    assert!((m.velocity - 5.0).abs() < 1e-6);
    assert!((m.pressure + 5.0).abs() < 1e-6);
    assert!((m.cc[0] - 5.0).abs() < 1e-6);
    assert!(m.cc[1].abs() < 0.05);
    assert!((m.cc[2] + 5.0).abs() < 1e-6);
    assert!((m.cc[3] - 5.0).abs() < 1e-6);
    assert!((m.bend - 5.0).abs() < 1e-3);
    e.midi_message(0xD0, 127, 0);
    assert!((e.midi_cv().pressure - 5.0).abs() < 1e-6);
    // The MIDI LED: on after a message, off again within 50 ms.
    assert_eq!(e.indicator(MIDI_LED), 1.0);
    render(&mut e, (0.05 * FS) as usize);
    assert_eq!(e.indicator(MIDI_LED), 0.0);
    e.midi_realtime(248);
    assert_eq!(
        e.indicator(MIDI_LED),
        1.0,
        "real-time messages flash it too"
    );
    assert_eq!(Engine::INDICATORS[MIDI_LED], "midi");
}
