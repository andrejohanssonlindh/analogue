//! S3.8: pattern memory from the panel. Pattern and bank select [SM p.37], save with the
//! one-second SHIFT + RUN/STOP hold, destination, confirm and cancel [SM p.31][SM p.38],
//! the save modes [SM p.38], restore and initialize [SM p.39], and the knobs' second
//! functions leaving the octave alone [SM p.20–21].

use kit::Instrument;
use skillet::Engine;

const FS: f32 = 48_000.0;
/// Setting index of the save mode (0 manual, 1 auto, 2 write protect).
const SAVE_MODE: usize = 8;

fn press(e: &mut Engine, id: &str) {
    e.set(id, 1.0);
    e.set(id, 0.0);
}

/// `ids[..n-1]` held while the last is pressed.
fn combo(e: &mut Engine, ids: &[&str]) {
    let (last, held) = ids.split_last().unwrap();
    for h in held {
        e.set(h, 1.0);
    }
    press(e, last);
    for h in held.iter().rev() {
        e.set(h, 0.0);
    }
}

fn render(e: &mut Engine, n: usize) {
    let mut b = vec![0.0f32; n];
    e.process(&mut b);
}

/// A recognisable edit: step 1's note.
fn mark(e: &mut Engine, v: f32) {
    e.memory_mut().active.steps[0].note_v = v;
}

fn note1(e: &Engine) -> f32 {
    e.memory().active.steps[0].note_v
}

/// SHIFT + RUN/STOP held for `s` seconds, then released.
fn hold_save(e: &mut Engine, s: f32) {
    e.set("shift", 1.0);
    e.set("run_stop", 1.0);
    render(e, (s * FS) as usize);
    e.set("run_stop", 0.0);
    e.set("shift", 0.0);
}

#[test]
fn pattern_and_bank_select() {
    let mut e = Engine::new(FS, 1);
    combo(&mut e, &["pattern_bank", "step_3"]);
    assert_eq!(e.memory().location(), 2, "PATTERN + step 3: pattern 3");
    combo(&mut e, &["pattern_bank", "step"]);
    assert_eq!(e.memory().location(), 3, "PATTERN + STEP: the next pattern");
    combo(&mut e, &["pattern_bank", "kb"]);
    combo(&mut e, &["pattern_bank", "kb"]);
    assert_eq!(e.memory().location(), 1);
    combo(&mut e, &["shift", "pattern_bank", "step_5"]);
    assert_eq!(
        e.memory().location(),
        4 * 8 + 1,
        "SHIFT + PATTERN + step 5: bank 5"
    );
    combo(&mut e, &["shift", "pattern_bank", "step"]);
    assert_eq!(e.memory().location(), 5 * 8 + 1);
    // The patterns stop at 1 and 8 within the bank.
    combo(&mut e, &["pattern_bank", "step_8"]);
    combo(&mut e, &["pattern_bank", "step"]);
    assert_eq!(e.memory().location(), 5 * 8 + 7);
    // None of it moved the octave or played a note.
    assert_eq!(e.get_live("octave"), 4.0);
    assert!(!e.gate());
}

#[test]
fn manual_save_hold_destination_confirm_and_cancel() {
    let mut e = Engine::new(FS, 1);
    mark(&mut e, 0.5);
    // Held under a second: no save function (KB mode records instead).
    hold_save(&mut e, 0.5);
    assert!(e.editor().saving.is_none());
    assert!(e.editor().recording);
    press(&mut e, "run_stop");
    // Held a second: the destination is the current location [SM p.38].
    hold_save(&mut e, 1.05);
    assert!(!e.editor().recording, "the save function ends recording");
    assert_eq!(e.editor().saving, Some(0));
    // STEP twice: pattern 3; SHIFT + RUN/STOP saves there.
    press(&mut e, "step");
    press(&mut e, "step");
    assert_eq!(e.editor().saving, Some(2));
    combo(&mut e, &["shift", "run_stop"]);
    assert!(e.editor().saving.is_none());
    assert_eq!(e.memory().saved(2).steps[0].note_v, 0.5);
    assert_eq!(e.memory().location(), 2);
    assert_eq!(
        e.memory().saved(0).steps[0].note_v,
        -1.0,
        "location 1 untouched"
    );
    assert!(!e.sequencer().running());
    // Another bank: BANK (the PATTERN button) held + step 4, then SHIFT + step 6.
    mark(&mut e, 0.25);
    hold_save(&mut e, 1.05);
    combo(&mut e, &["pattern_bank", "step_4"]);
    combo(&mut e, &["shift", "step_6"]);
    assert_eq!(e.editor().saving, Some(3 * 8 + 5));
    combo(&mut e, &["shift", "run_stop"]);
    assert_eq!(e.memory().saved(29).steps[0].note_v, 0.25);
    // Cancel: RUN/STOP alone; nothing saved, the sequencer does not start.
    mark(&mut e, 0.75);
    hold_save(&mut e, 1.05);
    press(&mut e, "step");
    press(&mut e, "run_stop");
    assert!(e.editor().saving.is_none());
    assert!(!e.sequencer().running());
    assert_eq!(e.memory().saved(30).steps[0].note_v, -1.0);
    // Saving while the sequencer runs keeps it running.
    press(&mut e, "run_stop");
    render(&mut e, 1000);
    hold_save(&mut e, 1.05);
    combo(&mut e, &["shift", "run_stop"]);
    assert!(e.sequencer().running());
    assert_eq!(e.memory().saved(29).steps[0].note_v, 0.75);
}

#[test]
fn save_modes_restore_and_initialize() {
    // Manual: unsaved changes are lost when the pattern changes [SM p.37].
    let mut e = Engine::new(FS, 1);
    mark(&mut e, 0.5);
    combo(&mut e, &["pattern_bank", "step_2"]);
    combo(&mut e, &["pattern_bank", "step_1"]);
    assert_eq!(note1(&e), -1.0);
    // PATTERN + RESET restores the saved copy; SHIFT + RESET + PATTERN initializes.
    mark(&mut e, 0.5);
    combo(&mut e, &["pattern_bank", "reset_accent"]);
    assert_eq!(note1(&e), -1.0);
    e.memory_mut().active.set_end(16);
    combo(&mut e, &["shift", "reset_accent", "pattern_bank"]);
    assert_eq!(e.memory().active.len(), 1, "initialized");

    // Auto: changes stay when the pattern changes; restore returns to the copy as first
    // loaded [SM p.38].
    let mut e = Engine::new(FS, 1);
    e.set_settings(&[0.0, 1.0, 1.0, 1.0, 4.0, 0.0, 1.0, 1.0, 1.0]);
    assert_eq!(e.setting(SAVE_MODE), 1.0);
    mark(&mut e, 0.5);
    combo(&mut e, &["pattern_bank", "reset_accent"]);
    assert_eq!(note1(&e), -1.0, "restore: as first loaded");
    mark(&mut e, 0.5);
    combo(&mut e, &["pattern_bank", "step_2"]);
    combo(&mut e, &["pattern_bank", "step_1"]);
    assert_eq!(note1(&e), 0.5, "auto save kept the change");

    // Write protect: the save function saves nothing [SM p.38].
    let mut e = Engine::new(FS, 1);
    e.set_settings(&[0.0, 1.0, 1.0, 1.0, 4.0, 0.0, 1.0, 1.0, 2.0]);
    mark(&mut e, 0.5);
    hold_save(&mut e, 1.05);
    combo(&mut e, &["shift", "run_stop"]);
    assert_eq!(e.memory().saved(0).steps[0].note_v, -1.0);
    combo(&mut e, &["pattern_bank", "step_2"]);
    combo(&mut e, &["pattern_bank", "step_1"]);
    assert_eq!(note1(&e), -1.0, "nor does a pattern change");
    assert_eq!(Engine::setting_range(SAVE_MODE), Some((0.0, 2.0)));
}

#[test]
fn second_knob_functions_leave_the_octave() {
    let mut e = Engine::new(FS, 1);
    // KB held while TEMPO turns: the clock division (dotted family) [SM p.21]; the octave
    // does not move on release.
    e.set("kb", 1.0);
    e.set("clock_division", 5.0);
    e.set("kb", 0.0);
    assert_eq!(e.get_live("octave"), 4.0);
    assert_eq!(e.memory().active.division, 5);
    e.set("step", 1.0);
    e.set("swing_interval", 7.0);
    e.set("step", 0.0);
    assert_eq!(e.get_live("octave"), 4.0);
    assert_eq!(e.memory().active.swing_interval, 7);
    // A lone press still moves it.
    press(&mut e, "step");
    assert_eq!(e.get_live("octave"), 5.0);
}

/// S3.12: restore and initialize bring back the pattern's timing controls (row 42); a
/// change queued while running takes effect when the sequencer stops; all notes off
/// silences notes the pedal holds.
#[test]
fn restore_and_initialize_reset_timing_and_a_queued_change_applies_at_stop() {
    let mut e = Engine::new(FS, 1);
    let init_div = e.get_live("clock_division");
    e.set("clock_division", 9.0);
    e.set("shift", 1.0);
    e.set("swing_amount", 40.0);
    e.set("shift", 0.0);
    combo(&mut e, &["pattern_bank", "reset_accent"]);
    assert_eq!(e.get_live("clock_division"), init_div, "restore");
    assert_eq!(e.get_live("swing_amount"), 0.0);
    e.set("clock_division", 9.0);
    combo(&mut e, &["shift", "reset_accent", "pattern_bank"]);
    assert_eq!(e.get_live("clock_division"), init_div, "initialize");
    assert_eq!(e.memory().active.division as f32, init_div);

    // Queued while running (delay pattern change on), applied at STOP.
    e.memory_mut().active.set_end(8);
    press(&mut e, "run_stop");
    render(&mut e, 2000);
    e.midi_message(0xC0, 5, 0);
    assert_eq!(e.sequencer().pending(), Some(5));
    press(&mut e, "run_stop");
    render(&mut e, 10);
    assert_eq!(e.memory().location(), 5);
    assert_eq!(e.sequencer().pending(), None);

    // CC 123 with the pedal down: the sustained note stops.
    e.midi_message(0xB0, 64, 127);
    e.note_on(60, 100);
    e.note_off(60);
    render(&mut e, 10);
    assert!(e.gate());
    e.midi_message(0xB0, 123, 0);
    render(&mut e, 10);
    assert!(!e.gate());
    // A later note under the pedal is held only by the pedal.
    e.note_on(62, 100);
    e.note_off(62);
    e.midi_message(0xB0, 64, 0);
    render(&mut e, 10);
    assert!(!e.gate());
}

#[test]
fn the_memory_indicator_counts_saves_only() {
    let mut e = Engine::new(FS, 1);
    let k = Engine::INDICATORS
        .iter()
        .position(|&n| n == "memory")
        .unwrap();
    assert_eq!(e.indicator(k), 0.0);
    mark(&mut e, 0.5);
    hold_save(&mut e, 1.05);
    combo(&mut e, &["shift", "run_stop"]);
    assert_eq!(e.indicator(k), 1.0, "a save");
    hold_save(&mut e, 1.05);
    press(&mut e, "run_stop");
    assert_eq!(e.indicator(k), 1.0, "a cancelled save");
    combo(&mut e, &["pattern_bank", "step_3"]);
    assert_eq!(e.indicator(k), 1.0, "a select");
}
