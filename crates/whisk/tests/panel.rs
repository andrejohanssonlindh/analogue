//! W3.5a: the panel's sequencer buttons and their combos in the engine (SPEC §2, D-131).

use kit::Instrument;
use whisk::{Engine, jacks};

fn engine() -> Engine {
    let mut e = Engine::new(48_000.0, 5);
    e.set("tempo", 10.0);
    e
}

fn frame(e: &mut Engine) {
    let mut o = [0.0f32; 1];
    e.process(&mut o);
}

/// Presses `id` for one frame and releases it.
fn tap(e: &mut Engine, id: &str) {
    e.set(id, 1.0);
    frame(e);
    e.set(id, 0.0);
    frame(e);
}

/// Holds `held`, taps `id`, releases `held`.
fn combo(e: &mut Engine, held: &[&str], id: &str) {
    for h in held {
        e.set(h, 1.0);
        frame(e);
    }
    tap(e, id);
    for h in held {
        e.set(h, 0.0);
        frame(e);
    }
}

#[test]
fn length_shortens_and_length_reset_returns_to_8() {
    // [WM p.15, p.35, p.37].
    let mut e = engine();
    tap(&mut e, "length_1");
    tap(&mut e, "length_1");
    assert_eq!(e.sequencers().rows[0].length(), 6);
    assert_eq!(e.sequencers().rows[1].length(), 8);
    // Move the play head, then LENGTH + RESET: length 8, heads untouched.
    e.set("run", 1.0);
    for _ in 0..3000 {
        frame(&mut e);
    }
    e.set("run", 0.0);
    frame(&mut e);
    let head = e.sequencers().rows[0].play_head();
    assert_ne!(head, 0);
    combo(&mut e, &["length_1"], "reset");
    assert_eq!(e.sequencers().rows[0].length(), 8);
    assert_eq!(
        e.sequencers().rows[0].play_head(),
        head,
        "the combo is not a RESET"
    );
}

#[test]
fn bit_shift_rotates_and_bit_shift_reset_rotates_back() {
    // [WM p.15, p.37].
    let mut e = engine();
    e.sequencers_mut().rows[0].set_bit(0, true);
    tap(&mut e, "bit_shift_1");
    assert!(e.sequencers().rows[0].bit(1));
    tap(&mut e, "bit_shift_1");
    assert!(e.sequencers().rows[0].bit(2));
    combo(&mut e, &["bit_shift_1"], "reset");
    assert!(
        e.sequencers().rows[0].bit(0),
        "back to the original positions"
    );
    assert_eq!(
        e.sequencers().rows[0].bits(),
        1,
        "no extra rotation from the held button"
    );
}

#[test]
fn bit_shift_advance_moves_the_write_head_and_reset_returns_it() {
    // [WM p.37].
    let mut e = engine();
    e.sequencers_mut().rows[0].set_bit(0, true);
    combo(&mut e, &["bit_shift_1"], "advance");
    let r = &e.sequencers().rows[0];
    assert_eq!(r.write_offset(), 1);
    assert_eq!(r.play_head(), 0, "the combo is not an ADVANCE");
    assert_eq!(r.bits(), 1, "nor a BIT SHIFT");
    combo(&mut e, &["bit_shift_1", "advance"], "reset");
    assert_eq!(e.sequencers().rows[0].write_offset(), 0);
    assert_eq!(e.sequencers().rows[1].write_offset(), 0);
}

#[test]
fn the_quantizer_mode_steps_with_bit_shift_1() {
    // [WM p.16, p.37]: + BIT FLIP 1 up, + LENGTH 1 down; a unit ships in Major (mode 3).
    let mut e = engine();
    assert_eq!(e.qtz_mode(), 2);
    combo(&mut e, &["bit_shift_1"], "bit_flip_1");
    assert_eq!(e.qtz_mode(), 3);
    assert_eq!(e.sequencers().rows[0].bits(), 0, "no flip");
    combo(&mut e, &["bit_shift_1"], "length_1");
    combo(&mut e, &["bit_shift_1"], "length_1");
    assert_eq!(e.qtz_mode(), 1);
    assert_eq!(e.sequencers().rows[0].length(), 8, "no LENGTH");
    for _ in 0..5 {
        combo(&mut e, &["bit_shift_1"], "length_1");
    }
    assert_eq!(e.qtz_mode(), 0, "stops at mode 1");
    for _ in 0..20 {
        combo(&mut e, &["bit_shift_1"], "bit_flip_1");
    }
    assert_eq!(e.qtz_mode(), 15, "stops at mode 16");
}

#[test]
fn the_midi_clock_division_steps_with_bit_shift_2() {
    // [WM p.37, p.47]: + BIT FLIP 2 up, + LENGTH 2 down; default 6 ticks (D-117 row 35).
    let mut e = engine();
    assert_eq!(e.midi_ticks_per_step(), 6);
    combo(&mut e, &["bit_shift_2"], "bit_flip_2");
    assert_eq!(e.midi_ticks_per_step(), 4);
    combo(&mut e, &["bit_shift_2"], "length_2");
    combo(&mut e, &["bit_shift_2"], "length_2");
    assert_eq!(e.midi_ticks_per_step(), 8);
    assert_eq!(e.sequencers().rows[1].bits(), 0);
    assert_eq!(e.sequencers().rows[1].length(), 8);
}

#[test]
fn bit_flip_flips_at_once_and_while_held_flips_every_bit_it_passes() {
    // [WM p.13, p.15, p.35].
    let mut e = engine();
    tap(&mut e, "bit_flip_2");
    assert_eq!(e.sequencers().rows[1].bits(), 1);
    tap(&mut e, "bit_flip_2");
    assert_eq!(e.sequencers().rows[1].bits(), 0);
    // Running at 1200 samples a step: the press flips bit 1 (the write head), the next
    // seven clocks flip bits 2..8.
    e.set("run", 1.0);
    for _ in 0..600 {
        frame(&mut e);
    }
    e.set("bit_flip_1", 1.0);
    for _ in 0..8400 {
        frame(&mut e);
    }
    e.set("bit_flip_1", 0.0);
    frame(&mut e);
    assert_eq!(e.sequencers().rows[0].bits(), 0xFF);
}

#[test]
fn reset_and_advance_on_their_own() {
    // [WM p.36]: ADVANCE is disabled while running.
    let mut e = engine();
    tap(&mut e, "advance");
    tap(&mut e, "advance");
    assert_eq!(e.sequencers().rows[0].play_head(), 2);
    assert_eq!(e.sequencers().rows[1].play_head(), 2);
    tap(&mut e, "reset");
    assert_eq!(e.sequencers().rows[0].play_head(), 0);
    e.set("run", 1.0);
    frame(&mut e);
    let head = e.sequencers().rows[0].play_head();
    tap(&mut e, "advance");
    assert_eq!(e.sequencers().rows[0].play_head(), head);
}

#[test]
fn chain_seq_joins_the_rows_and_bit_shift_2_offsets_then_snaps() {
    // [WM p.18, p.35, p.37].
    let mut e = engine();
    e.set("chain_seq", 1.0);
    frame(&mut e);
    assert!(e.sequencers().chained());
    tap(&mut e, "bit_shift_2");
    tap(&mut e, "bit_shift_2");
    assert_eq!(e.sequencers().play_head(1), 2);
    combo(&mut e, &["bit_shift_2"], "reset");
    assert_eq!(e.sequencers().play_head(1), e.sequencers().play_head(0));
    e.set("chain_seq", 0.0);
    frame(&mut e);
    assert!(!e.sequencers().chained());
}

#[test]
fn the_bit_flip_and_reset_jacks() {
    // [WM pp.43–45]: BIT FLIP flips at each clock while high; RESET's rising edge resets.
    let mut e = engine();
    e.set("run", 1.0);
    e.set_jack_external(jacks::IN_BIT_FLIP[1], Some(5.0));
    for _ in 0..(1200 * 4) {
        frame(&mut e);
    }
    e.set_jack_external(jacks::IN_BIT_FLIP[1], Some(0.0));
    for _ in 0..(1200 * 8) {
        frame(&mut e);
    }
    assert_eq!(e.sequencers().rows[1].bits().count_ones(), 4);
    assert_ne!(e.sequencers().rows[0].play_head(), 0);
    e.set("run", 0.0);
    frame(&mut e);
    e.set_jack_external(jacks::IN_RESET, Some(0.0));
    frame(&mut e);
    e.set_jack_external(jacks::IN_RESET, Some(5.0));
    frame(&mut e);
    assert_eq!(e.sequencers().rows[0].play_head(), 0);
}

#[test]
fn a_press_and_release_between_two_frames_is_still_a_press() {
    // W5.1: the page sends a short click's press and release in one audio block; the
    // press lasts one frame all the same (D-139).
    let mut e = engine();
    e.set("bit_flip_1", 1.0);
    e.set("bit_flip_1", 0.0);
    frame(&mut e);
    frame(&mut e);
    assert_eq!(e.sequencers().rows[0].bits(), 1);
    // A combo: BIT SHIFT 1 held, LENGTH 1 tapped within a block: the scale steps down,
    // and BIT SHIFT's own release does not rotate.
    let mut e = engine();
    let mode = e.indicator(6);
    e.set("bit_shift_1", 1.0);
    frame(&mut e);
    e.set("length_1", 1.0);
    e.set("length_1", 0.0);
    frame(&mut e);
    e.set("bit_shift_1", 0.0);
    frame(&mut e);
    frame(&mut e);
    assert_ne!(e.indicator(6), mode);
    assert_eq!(e.sequencers().rows[0].length(), 8);
    // ADVANCE tapped within a block, twice: two steps.
    let mut e = engine();
    for _ in 0..2 {
        e.set("advance", 1.0);
        e.set("advance", 0.0);
        frame(&mut e);
        frame(&mut e);
    }
    assert_eq!(e.sequencers().rows[0].play_head(), 2);
}

#[test]
fn a_trigger_press_between_two_frames_still_triggers() {
    // D-139: TRIGGER pressed and released in one block fires the envelopes.
    let mut e = engine();
    e.set("trigger", 1.0);
    e.set("trigger", 0.0);
    for _ in 0..48 {
        frame(&mut e);
    }
    assert!(e.indicator(0) > 1.0, "EG1 {} V", e.indicator(0));
}
