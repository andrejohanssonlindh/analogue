//! W3.3: CHAIN SEQ and the write-head offset (SPEC §2 Chain and Write head, D-117 row 33,
//! D-129).

use whisk::seq::{STEPS, Sequencers};

fn seqs(seed: u64) -> Sequencers {
    let mut s = Sequencers::new(seed);
    s.set_running(true);
    s
}

#[test]
fn a_chain_plays_seq1s_bits_then_seq2s_over_sixteen_steps() {
    // [WM p.18, p.35], D-117 row 33.
    let mut s = seqs(1);
    s.rows[0].set_bit(0, true);
    s.rows[1].set_bit(0, true);
    s.set_chain(true);
    assert_eq!(s.chain_length(), 16);
    let mut trigs = Vec::new();
    let mut cvs = Vec::new();
    for i in 0..32 {
        let o = s.clock(0);
        if o.trig {
            trigs.push(i);
            cvs.push(o.cv);
        }
    }
    assert_eq!(trigs, [0, 8, 16, 24]);
    assert_eq!(cvs[0], s.rows[0].volts(0));
    assert_eq!(cvs[1], s.rows[1].volts(0));
}

#[test]
fn the_chained_length_is_the_sum_of_the_lengths() {
    // D-117 row 33: SEQ1's LENGTH bits, then SEQ2's.
    let mut s = seqs(2);
    for _ in 0..3 {
        s.rows[0].press_length(); // 5
    }
    for _ in 0..5 {
        s.rows[1].press_length(); // 3
    }
    s.rows[0].set_bit(4, true);
    s.rows[1].set_bit(2, true);
    s.rows[1].set_bit(5, true); // outside SEQ2's LENGTH: never played
    s.set_chain(true);
    assert_eq!(s.chain_length(), 8);
    let mut trigs = Vec::new();
    for i in 0..16 {
        if s.clock(0).trig {
            trigs.push(i);
        }
    }
    assert_eq!(trigs, [4, 7, 12, 15]);
}

#[test]
fn both_heads_start_in_phase_and_keep_their_own_clocks() {
    // [WM p.18]: two 16-step sequencers sharing steps, each on its own clock.
    let mut s = seqs(3);
    s.rows[1].set_bit(2, true); // chain step 11 (index 10)
    s.set_chain(true);
    assert_eq!((s.play_head(0), s.play_head(1)), (0, 0));
    for _ in 0..10 {
        s.clock(1);
    }
    assert!(
        s.clock(1).trig,
        "SEQ2's head reaches chain step 11 on its own clock"
    );
    assert_eq!(s.play_head(0), 0, "SEQ1's head did not move");
    for _ in 0..10 {
        s.clock(0);
    }
    assert!(s.clock(0).trig, "SEQ1's head plays the same step");
}

#[test]
fn bit_shift_1_rotates_all_chained_bits() {
    // [WM p.35]: chained, BIT SHIFT 1 rotates all 16 bits, SEQ2's bit 8 wrapping to SEQ1's bit 1.
    let mut s = seqs(4);
    s.rows[0].set_bit(7, true);
    s.rows[1].set_bit(7, true);
    let (v0, v1) = (s.rows[0].volts(7), s.rows[1].volts(7));
    s.set_chain(true);
    s.press_bit_shift(0);
    assert!(s.rows[1].bit(0) && s.rows[0].bit(0));
    assert!(!s.rows[0].bit(7) && !s.rows[1].bit(7));
    assert_eq!(
        (s.rows[1].volts(0), s.rows[0].volts(0)),
        (v0, v1),
        "voltages move with their bits"
    );
    // BIT SHIFT 1 + RESET rotates them back.
    s.press_bit_shift(0);
    s.rotate_back(0);
    assert!(s.rows[0].bit(7) && s.rows[1].bit(7));
    assert_eq!((s.rows[0].volts(7), s.rows[1].volts(7)), (v0, v1));
}

#[test]
fn bit_shift_2_moves_seq2s_play_head_and_reset_snaps_it() {
    // [WM p.35, p.37].
    let mut s = seqs(5);
    s.set_chain(true);
    s.press_bit_shift(1);
    s.press_bit_shift(1);
    assert_eq!((s.play_head(0), s.play_head(1)), (0, 2));
    for _ in 0..3 {
        s.clock(0);
        s.clock(1);
    }
    assert_eq!(s.play_head(1), (s.play_head(0) + 2) % 16);
    s.rotate_back(1);
    assert_eq!(s.play_head(1), s.play_head(0), "snapped to SEQ1's head");
}

#[test]
fn the_write_offset_works_in_a_chain() {
    // [WM p.37]: BIT SHIFT + ADVANCE puts the write head one ahead; + RESET returns it.
    let mut s = seqs(6);
    s.set_chain(true);
    s.rows[0].set_write_offset(1);
    for _ in 0..7 {
        s.clock(0);
    }
    assert_eq!(s.play_head(0), 6);
    assert_eq!(s.write_head(0), 7);
    s.flip_now(0);
    assert!(s.rows[0].bit(7));
    s.clock(0);
    s.flip_now(0);
    assert!(s.rows[1].bit(0), "the write head crosses into SEQ2's bits");
    s.rows[0].set_write_offset(0);
    assert_eq!(s.write_head(0), s.play_head(0));
}

#[test]
fn a_held_flip_in_a_chain_flips_every_step_it_passes() {
    // [WM p.15] over the chained steps.
    let mut s = seqs(7);
    s.set_chain(true);
    s.rows[0].set_flip_held(true);
    for _ in 0..16 {
        s.clock(0);
    }
    s.rows[0].set_flip_held(false);
    assert_eq!((s.rows[0].bits(), s.rows[1].bits()), (0xFF, 0xFF));
}

#[test]
fn unchaining_returns_each_row_to_its_own_loop() {
    // D-129: each row resumes its own heads.
    let mut s = seqs(8);
    for _ in 0..3 {
        s.clock(0);
    }
    let before = s.rows[0].play_head();
    s.set_chain(true);
    for _ in 0..10 {
        s.clock(0);
    }
    s.set_chain(false);
    assert_eq!(s.play_head(0), before);
    s.rows[0].set_bit((before + 1) % STEPS, true);
    assert!(s.clock(0).trig);
}

#[test]
fn reset_and_advance_in_a_chain() {
    // [WM p.36] over the chain.
    let mut s = seqs(9);
    s.set_chain(true);
    for _ in 0..12 {
        s.clock(0);
        s.clock(1);
    }
    s.reset();
    assert_eq!((s.play_head(0), s.play_head(1)), (0, 0));
    s.set_running(false);
    s.advance();
    assert_eq!((s.play_head(0), s.play_head(1)), (1, 1));
}
