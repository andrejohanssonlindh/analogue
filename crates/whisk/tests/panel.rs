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

/// Both data blocks (sequencer state and buffer) and the QTZ / division indicators.
fn state(e: &Engine) -> Vec<f32> {
    let mut v = Vec::new();
    for k in 0..Engine::DATA.len() {
        let mut out = vec![0.0f32; Engine::data_len(k)];
        e.data(k, &mut out);
        v.extend(out);
    }
    v.push(e.indicator(6));
    v.push(e.indicator(7));
    v
}

/// An engine with some state to act on: bits flipped, rows shortened, rotated, offset.
fn busy() -> Engine {
    let mut e = engine();
    for k in [
        "bit_flip_1",
        "advance",
        "bit_flip_2",
        "advance",
        "bit_flip_1",
    ] {
        tap(&mut e, k);
    }
    tap(&mut e, "length_1");
    tap(&mut e, "length_2");
    tap(&mut e, "length_2");
    tap(&mut e, "bit_shift_1");
    tap(&mut e, "bit_shift_2");
    e
}

#[test]
fn the_sequencer_strip_does_what_the_combos_do() {
    // W5.2 (D-140): each strip control leaves the engine as its combo [WM p.37] does.
    let cases: &[(&str, &[&str], &str)] = &[
        ("length_reset_1", &["length_1"], "reset"),
        ("length_reset_2", &["length_2"], "reset"),
        ("rotate_reset_1", &["bit_shift_1"], "reset"),
        ("rotate_reset_2", &["bit_shift_2"], "reset"),
        ("write_ahead_1", &["bit_shift_1"], "advance"),
        ("write_ahead_2", &["bit_shift_2"], "advance"),
        ("write_reset_1", &["bit_shift_1", "advance"], "reset"),
        ("write_reset_2", &["bit_shift_2", "advance"], "reset"),
    ];
    for &(action, held, press) in cases {
        let start = || {
            let mut e = busy();
            if action.starts_with("write_reset") {
                combo(&mut e, &["bit_shift_1"], "advance");
                combo(&mut e, &["bit_shift_2"], "advance");
            }
            e
        };
        let mut a = start();
        let mut b = start();
        a.set(action, 1.0);
        frame(&mut a);
        frame(&mut a);
        combo(&mut b, held, press);
        assert_eq!(state(&a), state(&b), "{action}");
        assert_ne!(state(&a), state(&start()), "{action} changed nothing");
    }
    // The buffer: save, change, recall (the heads go to bit 1, as BUFFER's own recall
    // does); clear.
    let bits = |e: &Engine| [e.sequencers().rows[0].bits(), e.sequencers().rows[1].bits()];
    let mut a = busy();
    let mut b = busy();
    a.set("buffer_save", 1.0);
    frame(&mut a);
    for _ in 0..48_000 {
        b.set("buffer", 1.0);
        frame(&mut b);
    }
    b.set("buffer", 0.0);
    frame(&mut b);
    assert_eq!(state(&a), state(&b), "save");
    let saved = bits(&a);
    tap(&mut a, "bit_flip_1");
    assert_ne!(bits(&a), saved);
    a.set("buffer_recall", 1.0);
    frame(&mut a);
    tap(&mut b, "bit_flip_1");
    tap(&mut b, "buffer");
    assert_eq!(bits(&a), saved);
    assert_eq!(state(&a), state(&b), "recall");
    a.set("buffer_clear", 1.0);
    frame(&mut a);
    assert_eq!(a.sequencers().rows[0].bits(), 0);
    assert_eq!(a.sequencers().rows[1].bits(), 0);
}

#[test]
fn the_qtz_and_division_selectors_set_the_mode_and_follow_the_combos() {
    let mut e = engine();
    e.set("qtz_select", 4.0);
    frame(&mut e);
    assert_eq!(e.indicator(6), 5.0); // 1-based: Melodic Minor
    combo(&mut e, &["bit_shift_1"], "bit_flip_1");
    assert_eq!(e.indicator(6), 6.0);
    e.set("midi_division", 0.0);
    frame(&mut e);
    assert_eq!(e.indicator(7), 1.0);
    assert_eq!(e.midi_ticks_per_step(), 96);
    combo(&mut e, &["bit_shift_2"], "bit_flip_2");
    assert_eq!(e.midi_ticks_per_step(), 72);
    // Out-of-range values clamp.
    e.set("qtz_select", 40.0);
    frame(&mut e);
    assert_eq!(e.indicator(6), 16.0);
}

#[test]
fn the_running_and_transpose_indicators() {
    let mut e = engine();
    assert_eq!(e.indicator(8), 0.0);
    e.midi_realtime(0xFA);
    frame(&mut e);
    assert_eq!(e.indicator(8), 1.0);
    e.midi_realtime(0xFC);
    frame(&mut e);
    assert_eq!(e.indicator(8), 0.0);
    <Engine as Instrument>::note_on(&mut e, 62, 100);
    frame(&mut e);
    assert!(
        (e.indicator(9) - 2.0 / 12.0).abs() < 1e-6,
        "{}",
        e.indicator(9)
    );
}

#[test]
fn every_control_at_its_default_leaves_the_power_on_state() {
    // A page sends every panel value when audio starts (W5.2): the defaults must not
    // move the sequencer state (the QTZ selector's default is the power-on mode).
    let mut e = engine();
    frame(&mut e);
    let before = state(&e);
    for c in whisk::params::PATCH_CONTROLS
        .iter()
        .chain(&whisk::params::LIVE_CONTROLS)
    {
        e.set(c.id, c.default);
    }
    frame(&mut e);
    frame(&mut e);
    assert_eq!(state(&e), before);
}

#[test]
fn a_knob_moved_while_a_button_is_held_does_not_hold_it_longer() {
    // W5.5c: the press latch takes only the pressed button. BIT SHIFT 1 held, FOLD
    // turned, BIT SHIFT 1 released, all in one block: the release rotates at the next
    // frame, not one frame later.
    let mut e = engine();
    e.sequencers_mut().rows[0].set_bit(0, true);
    e.set("bit_shift_1", 1.0);
    frame(&mut e);
    e.set("fold", 3.0);
    e.set("bit_shift_1", 0.0);
    frame(&mut e);
    assert!(e.sequencers().rows[0].bit(1), "rotated at the first frame");
}

#[test]
fn two_taps_inside_one_block_are_two_presses() {
    // W5.5c: ADVANCE pressed and released twice before a frame: two steps.
    let mut e = engine();
    for _ in 0..2 {
        e.set("advance", 1.0);
        e.set("advance", 0.0);
    }
    for _ in 0..4 {
        frame(&mut e);
    }
    assert_eq!(e.sequencers().rows[0].play_head(), 2);
    // A press that arrives while the button was held at the last frame (release and
    // press in one block) is a press too.
    let mut e = engine();
    e.set("advance", 1.0);
    frame(&mut e);
    e.set("advance", 0.0);
    e.set("advance", 1.0);
    for _ in 0..3 {
        frame(&mut e);
    }
    assert_eq!(e.sequencers().rows[0].play_head(), 2);
}
