//! S5.1: the panel's lights as indicators (crate::leds, D-107): OCTAVE / LOCATION, the
//! step lights and the tempo light through the KB-mode tutorial's moments [SM p.17–28].

use kit::Instrument;
use skillet::Engine;
use skillet::leds::{BLINK, GREEN, RED, YELLOW};

const FS: f32 = 48_000.0;
const STEP: usize = 6000; // 120 BPM sixteenths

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
    let mut b = vec![0.0f32; n];
    e.process(&mut b);
}

fn ind(e: &Engine, name: &str) -> f32 {
    let k = Engine::INDICATORS.iter().position(|&n| n == name).unwrap();
    e.indicator(k)
}

/// The 8 lights of a bits-coded indicator.
fn lights(e: &Engine, name: &str) -> [u32; 8] {
    let v = ind(e, name) as u32;
    core::array::from_fn(|i| (v >> (3 * i)) & 7)
}

#[test]
fn kb_mode_shows_the_octave_in_red_and_the_arrows_move_it() {
    let mut e = Engine::new(FS, 1);
    let o = e.get_live("octave") as usize;
    let mut want = [0; 8];
    want[o - 1] = RED;
    assert_eq!(lights(&e, "location"), want);
    press(&mut e, "step"); // the right arrow: up an octave on release
    want = [0; 8];
    want[o] = RED;
    assert_eq!(lights(&e, "location"), want);
    assert_eq!(lights(&e, "steps"), [0; 8], "stopped: no step lit");
    assert_eq!(ind(&e, "tempo"), 0.0);
    assert_eq!(ind(&e, "step"), -1.0);
}

#[test]
fn recording_lights_the_page_green_and_blinks_the_edited_step() {
    let mut e = Engine::new(FS, 1);
    e.memory_mut().active.initialize();
    shift_press(&mut e, "kb");
    shift_press(&mut e, "run_stop"); // record [SM p.24]
    assert!(e.editor().recording);
    assert_eq!(
        ind(&e, "tempo"),
        YELLOW as f32,
        "solid yellow while recording"
    );
    assert_eq!(lights(&e, "location")[0], GREEN, "page 1");
    press(&mut e, "step_1"); // a key: step 1 edited
    assert_eq!(lights(&e, "steps")[0], RED | BLINK);
    // ACCENT: light 7 green [SM p.25]; the gate knob: a red bar for a second [SM p.25].
    press(&mut e, "reset_accent");
    assert_eq!(lights(&e, "location")[6], GREEN);
    e.set("step_gate", 3.0);
    assert_eq!(lights(&e, "location"), [RED, RED, RED, 0, 0, 0, 0, 0]);
    render(&mut e, (1.05 * FS) as usize);
    let l = lights(&e, "location");
    assert_eq!(
        (l[0], l[6]),
        (GREEN, GREEN),
        "back to the page and the accent"
    );
    // Glide on: light 5 [SM p.26]; SHIFT + GLIDE: the ratchet in yellow, then light 6.
    e.set("step_glide", 6.0);
    assert_eq!(lights(&e, "location")[4], GREEN);
    e.set("shift", 1.0);
    e.set("live_ratchet", 2.0);
    e.set("shift", 0.0);
    assert_eq!(lights(&e, "location"), [YELLOW, YELLOW, 0, 0, 0, 0, 0, 0]);
    render(&mut e, (1.05 * FS) as usize);
    assert_eq!(lights(&e, "location")[5], GREEN, "ratchet > 1");
    // The next key: step 1 solid, step 2 blinking [SM p.25].
    press(&mut e, "step_3");
    let s = lights(&e, "steps");
    assert_eq!((s[0], s[1]), (RED, RED | BLINK));
    // REST [SM p.26]: light 8 green while the rest step is the one edited.
    press(&mut e, "hold_rest");
    let c = e.editor().cursor.unwrap();
    assert!(e.memory().active.steps[c].rest);
    assert_eq!(lights(&e, "location")[7], GREEN);
}

#[test]
fn running_chases_the_playing_step_and_flashes_the_tempo_light() {
    let mut e = Engine::new(FS, 1);
    e.set("tempo", 10.0 * (120.0f32 / 20.0).ln() / 15.0f32.ln());
    e.memory_mut().active.set_end(8);
    press(&mut e, "run_stop");
    render(&mut e, 10);
    assert_eq!(ind(&e, "running"), 1.0);
    assert_eq!(ind(&e, "step"), 0.0);
    assert_eq!(lights(&e, "steps")[0], RED);
    assert_eq!(
        ind(&e, "tempo"),
        RED as f32,
        "lit from the step, internal clock"
    );
    render(&mut e, (0.06 * FS) as usize);
    assert_eq!(ind(&e, "tempo"), 0.0, "off after 50 ms");
    render(&mut e, 2 * STEP);
    assert_eq!(ind(&e, "step"), 2.0);
    assert_eq!(lights(&e, "steps"), [0, 0, RED, 0, 0, 0, 0, 0]);
    // External clock: green (MIDI clock ticks, six a step).
    press(&mut e, "run_stop");
    let mut lit = false;
    e.midi_realtime(250);
    for _ in 0..12 {
        e.midi_realtime(248);
        render(&mut e, 500);
        lit |= ind(&e, "tempo") == GREEN as f32;
    }
    assert!(lit, "green on an external clock");
}

#[test]
fn step_mode_lights_the_steps_that_are_on() {
    let mut e = Engine::new(FS, 1);
    e.memory_mut().active.initialize();
    e.memory_mut().active.set_end(8);
    e.memory_mut().active.steps[2].rest = true;
    shift_press(&mut e, "step");
    assert_eq!(lights(&e, "location")[0], GREEN, "STEP mode shows the page");
    assert_eq!(lights(&e, "steps"), [RED, RED, 0, RED, RED, RED, RED, RED]);
}
