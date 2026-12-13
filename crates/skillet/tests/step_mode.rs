//! S3.7: STEP mode. The STEP-mode tutorial [SM p.33–36], replayed as panel events, gives
//! its pattern, and three KB presses rotate the rests [SM p.35][SM p.37][SM p.45].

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

fn shift_press(e: &mut Engine, id: &str) {
    e.set("shift", 1.0);
    press(e, id);
    e.set("shift", 0.0);
}

fn render(e: &mut Engine, n: usize) {
    let mut s = [0.0f32; 1];
    for _ in 0..n {
        e.process(&mut s);
    }
}

fn pattern(e: &Engine) -> &Pattern {
    &e.memory().active
}

fn rests(p: &Pattern) -> Vec<usize> {
    (0..p.len())
        .filter(|&i| p.steps[i].rest)
        .map(|i| i + 1)
        .collect()
}

#[test]
fn the_step_mode_tutorial_gives_its_pattern() {
    let mut e = Engine::new(FS, 1);
    e.memory_mut().active.initialize();
    // SHIFT + STEP: Step mode; tempo; RUN/STOP [SM p.32].
    shift_press(&mut e, "step");
    assert_eq!(e.editor().mode, Mode::Step);
    let octave = e.get_live("octave");
    e.set("tempo", 10.0 * (120.0f32 / 20.0).ln() / 15.0f32.ln());
    press(&mut e, "run_stop");
    assert!(e.sequencer().running());
    render(&mut e, 3000);
    // SET END, step 8: eight steps [SM p.33].
    press(&mut e, "set_end");
    press(&mut e, "step_8");
    assert_eq!(pattern(&e).len(), 8);
    assert_eq!(
        e.get_live("octave"),
        octave,
        "arrows and keys are not a keyboard here"
    );
    // Steps 5 and 8 off: rests [SM p.33].
    press(&mut e, "step_5");
    press(&mut e, "step_8");
    assert_eq!(rests(pattern(&e)), [5, 8]);
    // SHIFT + step 2; octave 4; G (above step LED 5); gate fully clockwise [SM p.33–34].
    shift_press(&mut e, "step_2");
    assert_eq!(e.editor().cursor, Some(1));
    render(&mut e, 500);
    assert!(e.sequencer().running(), "editing does not stop the pattern");
    while e.get_live("octave") > 4.0 {
        press(&mut e, "kb");
    }
    while e.get_live("octave") < 4.0 {
        press(&mut e, "step");
    }
    press(&mut e, "step_5");
    assert_eq!(
        rests(pattern(&e)),
        [5, 8],
        "step 5 was a key, not a rest toggle"
    );
    e.set("step_gate", 8.0);
    // SHIFT + step 3; glide on; SHIFT + step 3 exits [SM p.34].
    shift_press(&mut e, "step_3");
    e.set("step_glide", 5.0);
    shift_press(&mut e, "step_3");
    assert_eq!(e.editor().cursor, None);
    // Accents on 1, 4 and 7 [SM p.35].
    for k in ["step_1", "step_4", "step_7"] {
        shift_press(&mut e, k);
        press(&mut e, "reset_accent");
    }
    // Ratchet 2 on step 6; exit [SM p.35].
    shift_press(&mut e, "step_6");
    e.set("shift", 1.0);
    e.set("live_ratchet", 2.0);
    e.set("shift", 0.0);
    shift_press(&mut e, "step_6");
    assert_eq!(e.editor().cursor, None);
    assert!(e.sequencer().running());

    let p = pattern(&e);
    assert_eq!(p.len(), 8);
    assert_eq!(rests(p), [5, 8]);
    assert!(
        (p.steps[1].note_v - note_volts(55)).abs() < 1e-6,
        "G of octave 4"
    );
    for i in [0, 2, 3, 4, 5, 6, 7] {
        assert_eq!(
            p.steps[i].note_v,
            -1.0,
            "step {} keeps the initial C",
            i + 1
        );
    }
    assert_eq!(p.steps[1].gate, TIE);
    let on = |f: fn(&skillet::pattern::Step) -> bool| -> Vec<usize> {
        (0..8).filter(|&i| f(&p.steps[i])).map(|i| i + 1).collect()
    };
    assert_eq!(on(|s| s.glide), [3]);
    assert_eq!(on(|s| s.accent), [1, 4, 7]);
    assert_eq!(on(|s| s.ratchet > 1), [6]);
    assert_eq!(p.steps[5].ratchet, 2);

    // KB three times rotates the pattern left: the rests move from 5, 8 to 2, 5; STEP
    // three times brings them back [SM p.35].
    for _ in 0..3 {
        press(&mut e, "kb");
    }
    assert_eq!(rests(pattern(&e)), [2, 5]);
    assert!(
        pattern(&e).steps[0].accent,
        "step 4's accent is now on step 1"
    );
    for _ in 0..3 {
        press(&mut e, "step");
    }
    assert_eq!(rests(pattern(&e)), [5, 8]);
}

#[test]
fn step_mode_pages_and_keys() {
    let mut e = Engine::new(FS, 1);
    {
        let p = &mut e.memory_mut().active;
        p.initialize();
        p.set_end(32);
    }
    shift_press(&mut e, "step");
    // Not editing, the keys do not play.
    e.set("step_1", 1.0);
    render(&mut e, 100);
    assert!(!e.gate());
    e.set("step_1", 0.0);
    assert!(pattern(&e).steps[0].rest, "step 1 toggled off");
    // A page button selects the page; step buttons then act on its steps.
    press(&mut e, "page_17_24");
    assert_eq!(e.editor().page, 2);
    press(&mut e, "step_3");
    assert!(pattern(&e).steps[18].rest);
    // The same page again resumes chasing.
    assert!(e.editor().page_held);
    press(&mut e, "page_17_24");
    assert!(!e.editor().page_held);
    // SET END, page 9–16, step 4: the end is step 12.
    press(&mut e, "set_end");
    press(&mut e, "page_9_16");
    press(&mut e, "step_4");
    assert_eq!(pattern(&e).len(), 12);
    // Editing stopped: a selected step is heard while SHIFT + step is held, and REST
    // toggles its rest.
    e.set("shift", 1.0);
    e.set("step_2", 1.0);
    render(&mut e, 100);
    assert!(e.gate());
    assert!((e.outputs()[jacks::OUT_KB] + 1.0).abs() < 1e-3);
    e.set("step_2", 0.0);
    e.set("shift", 0.0);
    render(&mut e, 10);
    assert!(!e.gate());
    assert_eq!(e.editor().cursor, Some(9), "step 2 of page 9–16");
    press(&mut e, "hold_rest");
    assert!(pattern(&e).steps[9].rest);
    // Back to KB mode: the buttons are a keyboard again.
    shift_press(&mut e, "kb");
    assert_eq!(e.editor().mode, Mode::Kb);
}
