//! S3.6: KB mode. The KB-mode tutorial [SM p.24–28], replayed as panel button and knob
//! events, gives the 8-step pattern it describes; step select, set end, octaves, live play
//! and legato ties [SM p.18][SM p.25][SM p.31][SM p.42–44].

use skillet::Engine;
use skillet::editor::Mode;
use skillet::engine::note_volts;
use skillet::jacks;
use skillet::pattern::{Pattern, TIE};

const FS: f32 = 48_000.0;

fn press(e: &mut Engine, id: &str) {
    e.set(id, 1.0);
    e.set(id, 0.0);
}

/// SHIFT held while `id` is pressed.
fn shift_press(e: &mut Engine, id: &str) {
    e.set("shift", 1.0);
    press(e, id);
    e.set("shift", 0.0);
}

fn render(e: &mut Engine, n: usize) {
    let mut b = vec![0.0f32; n];
    e.process(&mut b);
}

fn pattern(e: &Engine) -> &Pattern {
    &e.memory().active
}

#[test]
fn the_kb_mode_tutorial_gives_its_pattern() {
    let mut e = Engine::new(FS, 1);
    // Initialize the current pattern; KB mode; SHIFT + REC [SM p.24].
    e.memory_mut().active.initialize();
    shift_press(&mut e, "kb");
    assert_eq!(e.editor().mode, Mode::Kb);
    shift_press(&mut e, "run_stop");
    assert!(e.editor().recording && !e.sequencer().running());
    // Step 1: an octave up (5), C; gate fully counterclockwise; ACCENT [SM p.24–25].
    press(&mut e, "step");
    assert_eq!(e.get_live("octave"), 5.0);
    press(&mut e, "step_1");
    assert_eq!(e.editor().cursor, Some(0), "still editing step 1");
    e.set("step_gate", 1.0);
    press(&mut e, "reset_accent");
    // Step 2: two octaves down (3), G; tie it [SM p.25].
    press(&mut e, "kb");
    press(&mut e, "kb");
    press(&mut e, "step_5");
    assert_eq!(e.editor().cursor, Some(1));
    e.set("step_gate", 8.0);
    // Step 3: a different note (E); minimum gate; glide on [SM p.25–26].
    press(&mut e, "step_3");
    e.set("step_gate", 1.0);
    e.set("step_glide", 6.0);
    // Step 4: any note (C); step 5: a rest [SM p.26].
    press(&mut e, "step_1");
    press(&mut e, "hold_rest");
    assert_eq!(e.editor().cursor, Some(4));
    // Step 6: an octave up (4), high C; SHIFT + GLIDE: ratchet 2 [SM p.26–27].
    press(&mut e, "step");
    press(&mut e, "step_8");
    e.set("shift", 1.0);
    e.set("live_ratchet", 2.0);
    e.set("shift", 0.0);
    // Steps 7 and 8: C#, tied, the same note again, then gate 4 [SM p.27].
    press(&mut e, "page_1_8");
    e.set("step_gate", 8.0);
    press(&mut e, "page_1_8");
    e.set("step_gate", 4.0);
    // RUN/STOP ends recording [SM p.27].
    press(&mut e, "run_stop");
    assert!(!e.editor().recording);
    assert!(!e.sequencer().running(), "RUN/STOP only ended recording");

    let p = pattern(&e);
    assert_eq!(p.len(), 8, "the end moved to step 8");
    let v = |n: u8| Some(note_volts(n));
    let want_notes = [v(60), v(43), v(40), v(36), None, v(60), v(49), v(49)];
    for (i, (s, n)) in p.steps.iter().zip(want_notes).enumerate() {
        if let Some(n) = n {
            assert!(
                (s.note_v - n).abs() < 1e-6,
                "step {} note {} vs {n}",
                i + 1,
                s.note_v
            );
        }
    }
    let gates: Vec<u8> = p.steps[..8].iter().map(|s| s.gate).collect();
    assert_eq!(
        gates,
        [1, TIE, 1, 1, 1, 1, TIE, 4],
        "gate lengths (each new step takes the last)"
    );
    let flags = |f: fn(&skillet::pattern::Step) -> bool| -> Vec<usize> {
        (0..8).filter(|&i| f(&p.steps[i])).map(|i| i + 1).collect()
    };
    assert_eq!(flags(|s| s.accent), [1]);
    assert_eq!(flags(|s| s.glide), [3]);
    assert_eq!(flags(|s| s.rest), [5]);
    assert_eq!(p.steps[5].ratchet, 2);
    assert!(
        p.steps[..8]
            .iter()
            .enumerate()
            .all(|(i, s)| i == 5 || s.ratchet == 1)
    );

    // Played: gates rise on steps 1, 2, 4, twice on 6 and on 7 (3 and 8 are tied into,
    // 5 rests).
    e.set("tempo", 10.0 * (120.0f32 / 20.0).ln() / 15.0f32.ln());
    press(&mut e, "run_stop");
    let mut s = [0.0f32; 1];
    let (mut was, mut rises) = (false, 0);
    for _ in 0..8 * 6000 - 10 {
        e.process(&mut s);
        let g = e.outputs()[jacks::OUT_GATE] > 2.5;
        rises += usize::from(g && !was);
        was = g;
    }
    assert_eq!(rises, 6);
}

#[test]
fn a_note_entered_while_the_last_is_held_ties_it() {
    let mut e = Engine::new(FS, 1);
    e.memory_mut().active.initialize();
    shift_press(&mut e, "run_stop");
    e.set("step_1", 1.0); // held
    e.set("step_2", 1.0); // legato
    e.set("step_1", 0.0);
    e.set("step_2", 0.0);
    assert_eq!(pattern(&e).steps[0].gate, TIE);
    assert_eq!(
        pattern(&e).steps[1].gate,
        4,
        "the new step keeps the length set before"
    );
}

#[test]
fn shift_step_selects_a_step_and_shift_set_end_sets_the_end() {
    let mut e = Engine::new(FS, 1);
    {
        let p = &mut e.memory_mut().active;
        p.set_end(8);
        p.steps[2].note_v = 1.5;
    }
    // Stopped: SHIFT + step 3 selects it and its note is heard while held [SM p.31].
    e.set("shift", 1.0);
    e.set("step_3", 1.0);
    render(&mut e, 200);
    assert_eq!(e.editor().cursor, Some(2));
    assert!(e.gate());
    assert!((e.outputs()[jacks::OUT_KB] - 1.5).abs() < 1e-3);
    e.set("step_3", 0.0);
    e.set("shift", 0.0);
    render(&mut e, 10);
    assert!(!e.gate());
    // A note goes into the selected step without advancing; REST toggles its rest.
    e.note_on(72, 100);
    e.note_off(72);
    assert_eq!(e.editor().cursor, Some(2));
    assert!((pattern(&e).steps[2].note_v - 1.0).abs() < 1e-6);
    press(&mut e, "hold_rest");
    assert!(pattern(&e).steps[2].rest);
    press(&mut e, "hold_rest");
    assert!(!pattern(&e).steps[2].rest);
    // The same combination again ends editing; keys play live again.
    shift_press(&mut e, "step_3");
    assert_eq!(e.editor().cursor, None);
    // SHIFT + SET END, SHIFT + page 9–16, SHIFT + step 3: the end is step 11 [SM p.31].
    shift_press(&mut e, "set_end");
    shift_press(&mut e, "page_9_16");
    shift_press(&mut e, "step_3");
    assert_eq!(pattern(&e).len(), 11);
    // Steps 9–11 were never edited: initialized (−1 V, 4/8) [SM p.44].
    assert_eq!(pattern(&e).steps[9].note_v, -1.0);
}

#[test]
fn keys_play_live_when_stopped_and_octaves_move_them() {
    let mut e = Engine::new(FS, 1);
    assert_eq!(e.get_live("octave"), 4.0, "power-up octave 4 (D-087)");
    e.set("step_1", 1.0);
    render(&mut e, 100);
    assert!(e.gate());
    assert!(
        (e.outputs()[jacks::OUT_KB] + 1.0).abs() < 1e-3,
        "octave 4 low C is −1 V"
    );
    e.set("step_1", 0.0);
    render(&mut e, 10);
    assert!(!e.gate());
    // The upper row: page 25–32 is G#.
    press(&mut e, "step");
    press(&mut e, "step");
    e.set("page_25_32", 1.0);
    render(&mut e, 100);
    assert!((e.outputs()[jacks::OUT_KB] - (1.0 + 8.0 / 12.0)).abs() < 1e-3);
    e.set("page_25_32", 0.0);
    // The octave stops at 1 and 8.
    for _ in 0..10 {
        press(&mut e, "step");
    }
    assert_eq!(e.get_live("octave"), 8.0);
    // KB + STEP + step 2: reverse order; the octave does not move.
    e.set("kb", 1.0);
    e.set("step", 1.0);
    press(&mut e, "step_2");
    e.set("kb", 0.0);
    e.set("step", 0.0);
    assert_eq!(e.get_live("octave"), 8.0);
    assert_eq!(
        e.sequencer().playhead.order,
        skillet::pattern::Order::Reverse
    );
}

/// S5.1: a host restoring its controls sets CLOCK DIVISION and SWING INTERVAL with no
/// arrow held; the next lone arrow still moves the octave (it was eaten as a combination).
#[test]
fn restoring_the_division_knobs_does_not_eat_the_next_arrow() {
    let mut e = Engine::new(FS, 1);
    let o = e.get_live("octave");
    e.set("clock_division", 3.0);
    e.set("swing_interval", 3.0);
    render(&mut e, 128);
    press(&mut e, "step");
    assert_eq!(e.get_live("octave"), o + 1.0);
    // Turned with STEP held, it is a combination: no octave on release.
    e.set("step", 1.0);
    e.set("clock_division", 4.0);
    e.set("step", 0.0);
    assert_eq!(e.get_live("octave"), o + 1.0);
}
