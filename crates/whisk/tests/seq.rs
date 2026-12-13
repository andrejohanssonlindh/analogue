//! W3.1: the bit sequencer core (crates/whisk/src/seq.rs), one test per SPEC §2
//! statement with its page, at the values of D-117 (rows 25, 27–29) and D-128.

use whisk::seq::{Row, STEPS, Sequencers};

fn row(seed: u64) -> Row {
    Row::new(seed, 0)
}

/// Clocks `n` times and returns (trigger, CV) of each.
fn run(r: &mut Row, n: usize) -> Vec<(bool, f32)> {
    (0..n).map(|_| r.clock()).map(|o| (o.trig, o.cv)).collect()
}

#[test]
fn a_bit_flipped_on_gets_a_new_voltage_in_range() {
    // [WM p.11, p.15, p.36], D-117 row 25: uniform on −5..+5 V.
    let mut r = row(1);
    let mut seen = Vec::new();
    for _ in 0..2000 {
        r.flip_now();
        if r.bit(r.write_head()) {
            let v = r.volts(r.write_head());
            assert!((-5.0..=5.0).contains(&v), "{v}");
            seen.push(v);
        }
    }
    let lo = seen.iter().filter(|&&v| v < -2.5).count() as f32 / seen.len() as f32;
    let hi = seen.iter().filter(|&&v| v > 2.5).count() as f32 / seen.len() as f32;
    assert!(
        (lo - 0.25).abs() < 0.04 && (hi - 0.25).abs() < 0.04,
        "{lo} {hi}"
    );
}

#[test]
fn off_and_on_again_gives_a_new_voltage_and_the_others_keep_theirs() {
    // [WM p.15].
    let mut r = row(2);
    for i in 0..STEPS {
        r.set_bit(i, true);
    }
    let before: Vec<f32> = (0..STEPS).map(|i| r.volts(i)).collect();
    r.set_bit(3, false);
    r.set_bit(3, true);
    for (i, &v) in before.iter().enumerate() {
        if i == 3 {
            assert_ne!(r.volts(i), v);
        } else {
            assert_eq!(r.volts(i), v);
        }
    }
}

#[test]
fn the_play_head_loops_and_triggers_on_on_bits_with_their_voltage() {
    // [WM p.11, p.44]: a trigger when the play head is on an on bit; CV is that bit's value.
    let mut r = row(3);
    r.set_bit(0, true);
    r.set_bit(2, true);
    let out = run(&mut r, 16);
    let trigs: Vec<usize> = out
        .iter()
        .enumerate()
        .filter(|(_, o)| o.0)
        .map(|(i, _)| i)
        .collect();
    assert_eq!(trigs, [0, 2, 8, 10], "bits 1 and 3, then the loop");
    assert_eq!(out[0].1, r.volts(0));
    assert_eq!(out[2].1, r.volts(2));
}

#[test]
fn an_off_bit_holds_the_last_on_bits_voltage() {
    // D-117 row 29: an off bit is a rest, not a jump.
    let mut r = row(4);
    r.set_bit(1, true);
    let out = run(&mut r, 4);
    assert_eq!(out[0].1, 0.0, "nothing played yet");
    assert_eq!(out[2].1, r.volts(1));
    assert_eq!(out[3].1, r.volts(1));
}

#[test]
fn the_write_head_follows_the_play_head_and_a_flip_is_heard_next_pass() {
    // [WM p.11], D-117 row 27: the play head advances and reads, then the write head writes.
    let mut r = row(5);
    assert_eq!(r.write_head(), r.play_head());
    r.set_flip_held(true);
    let first = run(&mut r, 8);
    assert!(first.iter().all(|o| !o.0), "flips land after the read");
    r.set_flip_held(false);
    let second = run(&mut r, 8);
    assert!(
        second.iter().all(|o| o.0),
        "every bit passed was flipped on"
    );
}

#[test]
fn the_write_offset_puts_the_write_head_one_ahead_and_back() {
    // [WM p.37]: BIT SHIFT + ADVANCE, and + RESET.
    let mut r = row(6);
    r.set_write_offset(1);
    let _ = run(&mut r, 3);
    assert_eq!(r.write_head(), (r.play_head() + 1) % STEPS);
    r.flip_now();
    assert!(r.bit((r.play_head() + 1) % STEPS) && !r.bit(r.play_head()));
    r.set_write_offset(0);
    assert_eq!(r.write_head(), r.play_head());
}

#[test]
fn bit_flip_pressed_while_stopped_flips_the_current_bit_at_once() {
    // [WM p.13, p.35].
    let mut r = row(7);
    let h = r.write_head();
    r.flip_now();
    assert!(r.bit(h));
    r.flip_now();
    assert!(!r.bit(h));
}

#[test]
fn bit_flip_held_flips_every_bit_it_passes_both_ways() {
    // [WM p.15]: off to on (with a new voltage) and on to off.
    let mut r = row(8);
    for i in [1, 3, 5, 7] {
        r.set_bit(i, true);
    }
    r.set_flip_held(true);
    let _ = run(&mut r, 8);
    r.set_flip_held(false);
    for i in 0..STEPS {
        assert_eq!(r.bit(i), i % 2 == 0, "bit {i}");
    }
}

#[test]
fn the_flip_jack_flips_once_per_clock_while_high() {
    // [WM pp.43–44], D-117 row 28: sampled on the clock edge, one flip per clock.
    let mut r = row(9);
    r.set_flip_jack(true);
    let _ = run(&mut r, 3);
    r.set_flip_jack(false);
    let _ = run(&mut r, 5);
    assert_eq!((0..STEPS).filter(|&i| r.bit(i)).count(), 3);
    assert!(r.bit(0) && r.bit(1) && r.bit(2));
}

#[test]
fn length_shortens_by_one_wraps_to_eight_and_resets() {
    // [WM p.15, p.35, p.37].
    let mut r = row(10);
    assert_eq!(r.length(), 8);
    let mut seen = Vec::new();
    for _ in 0..8 {
        r.press_length();
        seen.push(r.length());
    }
    assert_eq!(seen, [7, 6, 5, 4, 3, 2, 1, 8]);
    r.press_length();
    r.press_length();
    r.reset_length();
    assert_eq!(r.length(), 8);
    // The play head loops within LENGTH.
    let mut r = row(11);
    for _ in 0..5 {
        r.press_length();
    }
    r.set_bit(0, true);
    let trigs: Vec<usize> = run(&mut r, 9)
        .iter()
        .enumerate()
        .filter(|(_, o)| o.0)
        .map(|(i, _)| i)
        .collect();
    assert_eq!(trigs, [0, 3, 6], "a 3-bit loop");
}

#[test]
fn bit_shift_rotates_right_within_length_and_rotates_back() {
    // [WM p.15, p.35, p.37].
    let mut r = row(12);
    for i in [0, 1, 7] {
        r.set_bit(i, true);
    }
    let v0 = r.volts(0);
    r.press_bit_shift();
    let bits: Vec<bool> = (0..STEPS).map(|i| r.bit(i)).collect();
    assert_eq!(
        bits,
        [true, true, true, false, false, false, false, false],
        "bit 8 wraps to bit 1"
    );
    assert_eq!(r.volts(1), v0, "voltages move with their bits");
    // Within LENGTH 4 only bits 1-4 move.
    let mut r = row(13);
    for _ in 0..4 {
        r.press_length();
    }
    for i in [3, 6] {
        r.set_bit(i, true);
    }
    r.press_bit_shift();
    let bits: Vec<usize> = (0..STEPS).filter(|&i| r.bit(i)).collect();
    assert_eq!(bits, [0, 6]);
    r.press_bit_shift();
    r.press_bit_shift();
    r.rotate_back();
    let bits: Vec<usize> = (0..STEPS).filter(|&i| r.bit(i)).collect();
    assert_eq!(bits, [3, 6], "back to the original positions");
}

#[test]
fn reset_sends_the_play_heads_to_bit_one_and_keeps_the_write_offset() {
    // [WM p.36, p.45]; D-128: the next clock plays the bit shown.
    let mut s = Sequencers::new(14);
    s.rows[0].set_write_offset(1);
    s.rows[0].set_bit(0, true);
    s.set_running(true);
    for _ in 0..5 {
        s.clock(0);
        s.clock(1);
    }
    s.reset();
    assert_eq!((s.rows[0].play_head(), s.rows[1].play_head()), (0, 0));
    assert_eq!(s.rows[0].write_head(), 1);
    assert!(s.clock(0).trig, "bit 1 plays on the next clock");
}

#[test]
fn advance_moves_both_heads_and_is_disabled_while_running() {
    // [WM p.36].
    let mut s = Sequencers::new(15);
    s.advance();
    assert_eq!((s.rows[0].play_head(), s.rows[1].play_head()), (1, 1));
    assert_eq!(s.rows[0].write_head(), 1);
    s.rows[0].set_bit(1, true);
    s.set_running(true);
    s.advance();
    assert_eq!(s.rows[0].play_head(), 1, "disabled while running");
    assert!(s.clock(0).trig, "the bit shown plays on the next clock");
}

#[test]
fn run_and_stop_do_not_reset() {
    // [WM p.34].
    let mut s = Sequencers::new(16);
    s.set_running(true);
    for _ in 0..3 {
        s.clock(0);
    }
    s.set_running(false);
    s.set_running(true);
    assert_eq!(s.rows[0].play_head(), 2);
}

#[test]
fn same_seed_and_events_give_the_same_voltages_another_seed_differs() {
    let go = |seed: u64| {
        let mut s = Sequencers::new(seed);
        s.set_running(true);
        let mut v = Vec::new();
        for k in 0..64 {
            s.rows[k % 2].set_flip_held(k % 3 == 0);
            v.push(s.clock(k % 2).cv);
            s.rows[1].flip_now();
        }
        v.extend((0..STEPS).flat_map(|i| [s.rows[0].volts(i), s.rows[1].volts(i)]));
        v
    };
    assert_eq!(go(5), go(5));
    assert_ne!(go(5), go(6));
}

// W3.2: CORRUPT at the write head (D-117 row 26).

/// Over `passes` writes at knob `k`: (value changes per write on an on bit that kept its
/// state, flips per write).
fn corrupt_rates(k: f32, passes: usize) -> (f64, f64) {
    let mut r = row(20);
    r.set_corrupt(k);
    for i in 0..STEPS {
        r.set_bit(i, true);
    }
    let (mut changes, mut kept, mut flips) = (0usize, 0usize, 0usize);
    for _ in 0..passes {
        let _ = r.clock();
        let w = r.write_head();
        let (was_on, v) = (r.last_write().0, r.last_write().1);
        let now_on = r.bit(w);
        if was_on != now_on {
            flips += 1;
        } else if now_on {
            kept += 1;
            if r.volts(w) != v {
                changes += 1;
            }
        }
        // Keep the bit on, so every write tests a value change.
        r.set_bit(w, true);
    }
    (changes as f64 / kept as f64, flips as f64 / passes as f64)
}

#[test]
fn corrupt_probabilities_follow_the_law() {
    // [WM p.11, p.16, p.36]: ~25 % value changes at noon and no flips; ~50 % and ~50 % at full.
    let (c, f) = corrupt_rates(5.0, 100_000);
    assert!((c - 0.25).abs() < 0.01 && f == 0.0, "noon: {c} {f}");
    let (c, f) = corrupt_rates(10.0, 100_000);
    assert!(
        (c - 0.50).abs() < 0.01 && (f - 0.50).abs() < 0.01,
        "full: {c} {f}"
    );
    let (_, f) = corrupt_rates(2.5, 20_000);
    assert_eq!(f, 0.0, "no flips below noon");
    let (c, _) = corrupt_rates(2.5, 100_000);
    assert!((c - 0.125).abs() < 0.01, "9 o'clock: {c}");
}

#[test]
fn corrupt_fully_ccw_leaves_the_pattern_unchanged() {
    // [WM p.16]: fully counterclockwise the sequence loops.
    let mut r = row(21);
    for i in [0, 2, 3, 6] {
        r.set_bit(i, true);
    }
    let before: Vec<(bool, f32)> = (0..STEPS).map(|i| (r.bit(i), r.volts(i))).collect();
    for _ in 0..10_000 {
        let _ = r.clock();
    }
    let after: Vec<(bool, f32)> = (0..STEPS).map(|i| (r.bit(i), r.volts(i))).collect();
    assert_eq!(before, after);
}

#[test]
fn moving_the_knob_does_not_change_later_draws() {
    // A fixed number of draws per write: two runs that differ only in the knob before a
    // point, then start from the same pattern, continue identically.
    let go = |early: f32| {
        let mut r = row(22);
        r.set_corrupt(early);
        for _ in 0..500 {
            let _ = r.clock();
        }
        for i in 0..STEPS {
            r.set_bit(i, i % 2 == 0);
            r.set_volts(i, i as f32 - 3.5);
        }
        r.set_corrupt(9.0);
        (0..500).map(|_| r.clock().cv).collect::<Vec<f32>>()
    };
    assert_eq!(go(0.0), go(7.0));
    assert_eq!(go(0.0), go(10.0));
}
