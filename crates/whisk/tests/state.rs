//! W3.8: the sequencer state in programs (patch format v3 data blocks, J5) and the bit
//! lights' indicators (D-134).

use kit::Instrument;
use whisk::seq::STEPS;
use whisk::{Engine, jacks};

const FS: f32 = 8_000.0;

fn blocks(e: &Engine) -> Vec<Vec<f32>> {
    (0..Engine::DATA.len())
        .map(|k| {
            let mut v = vec![f32::NAN; Engine::data_len(k)];
            e.data(k, &mut v);
            v
        })
        .collect()
}

fn load(e: &mut Engine, b: &[Vec<f32>]) {
    for (k, v) in b.iter().enumerate() {
        e.set_data(k, v);
    }
}

/// A state with every kind of value set, and a saved buffer that differs from it.
fn rich(seed: u64) -> Engine {
    let mut e = Engine::new(FS, seed);
    let s = e.sequencers_mut();
    for i in [0, 3, 6] {
        s.rows[0].set_bit(i, true);
    }
    s.rows[0].set_volts(3, -2.75);
    s.rows[1].set_bit(1, true);
    s.rows[1].set_length(5);
    s.rows[1].set_write_offset(1);
    e.set_qtz_mode(12);
    e.set("buffer", 1.0);
    let mut o = vec![0.0f32; (1.05 * FS) as usize];
    e.process(&mut o);
    e.set("buffer", 0.0);
    e.process(&mut o[..1]);
    let s = e.sequencers_mut();
    s.rows[0].press_bit_shift();
    s.rows[0].press_bit_shift();
    s.rows[1].set_bit(4, true);
    s.set_chain(true);
    s.press_bit_shift(0);
    e.set("chain_seq", 1.0);
    e.set_qtz_mode(7);
    e.process(&mut o[..1]);
    e
}

#[test]
fn the_blocks_are_the_sequencer_and_the_buffer() {
    let ids: Vec<&str> = Engine::DATA.iter().map(|b| b.id).collect();
    assert_eq!(ids, ["sequencer", "buffer"]);
    assert!(
        Engine::DATA.iter().all(|b| !b.memory),
        "both are part of programs"
    );
}

#[test]
fn the_init_state_is_all_zeros() {
    // Blocks are stored relative to the power-on state, so the init patch's defaults (0)
    // are that state.
    let e = Engine::new(FS, 1);
    for b in blocks(&e) {
        assert!(b.iter().all(|&v| v == 0.0), "{b:?}");
    }
    let mut f = rich(2);
    load(&mut f, &blocks(&e));
    assert_eq!(blocks(&f), blocks(&e));
    assert_eq!(f.qtz_mode(), 2);
    assert!(!f.sequencers().chained());
}

#[test]
fn a_program_round_trips_every_part_of_the_state() {
    // PLAN §2: bits, voltages, lengths, offsets, rotation, chain, QTZ mode and buffer.
    let a = rich(3);
    let b = blocks(&a);
    for (blk, v) in Engine::DATA.iter().zip(&b) {
        assert!(
            v.iter().all(|&x| x >= blk.min && x <= blk.max),
            "{}",
            blk.id
        );
    }
    let mut c = Engine::new(FS, 99);
    load(&mut c, &b);
    assert_eq!(blocks(&c), b);
    assert_eq!(c.sequencers().snapshot(), a.sequencers().snapshot());
    assert_eq!(c.qtz_mode(), 7);
    assert!(c.sequencers().chained());
    // The rotations came along: rotating back gives the same pattern on both.
    let mut a = a;
    for e in [&mut a, &mut c] {
        e.sequencers_mut().rotate_back(0);
        e.sequencers_mut().set_chain(false);
        e.sequencers_mut().rows[0].rotate_back();
    }
    assert_eq!(c.sequencers().snapshot(), a.sequencers().snapshot());
    // The buffer came along: a tap recalls the same pattern on both.
    for e in [&mut a, &mut c] {
        e.set("chain_seq", 0.0);
        e.set("buffer", 1.0);
        let mut o = [0.0f32; 4];
        e.process(&mut o);
        e.set("buffer", 0.0);
        e.process(&mut o);
    }
    assert_eq!(c.sequencers().snapshot(), a.sequencers().snapshot());
    assert_eq!(c.qtz_mode(), 12);
}

#[test]
fn a_stale_chained_rotation_is_not_saved() {
    // W3.10: after a LENGTH change while chained, rotate-back ignores the old count, so a
    // reloaded program must too.
    let mut a = Engine::new(FS, 12);
    let s = a.sequencers_mut();
    s.rows[0].set_bit(0, true);
    s.rows[1].set_bit(5, true);
    s.set_chain(true);
    s.press_bit_shift(0);
    s.press_bit_shift(0);
    s.rows[1].press_length();
    a.set("chain_seq", 1.0);
    let mut o = [0.0f32; 1];
    a.process(&mut o);
    let b = blocks(&a);
    assert_eq!(b[0][40], 0.0);
    let mut c = Engine::new(FS, 12);
    load(&mut c, &b);
    for e in [&mut a, &mut c] {
        e.sequencers_mut().rotate_back(0);
    }
    assert_eq!(c.sequencers().snapshot(), a.sequencers().snapshot());
}

#[test]
fn loading_puts_the_heads_on_bit_1() {
    let a = rich(4);
    let b = blocks(&a);
    let mut c = Engine::new(FS, 4);
    c.set("tempo", 10.0);
    c.set("run", 1.0);
    let mut o = vec![0.0f32; 1000];
    c.process(&mut o);
    load(&mut c, &b);
    assert_eq!(c.sequencers().play_head(0), 0);
    assert_eq!(c.sequencers().play_head(1), 0);
}

/// SEQ and EG jacks over `n` frames, running.
fn seq_trace(e: &mut Engine, n: usize) -> Vec<[f32; 6]> {
    e.set("tempo", 9.0);
    e.set("eg_trig_mix", 5.0);
    e.set("seq1_cv_range", 10.0);
    e.set("seq2_cv_range", 7.0);
    e.set("run", 1.0);
    let mut o = [0.0f32; 1];
    (0..n)
        .map(|_| {
            e.process(&mut o);
            [
                jacks::OUT_SEQ_CV[0],
                jacks::OUT_SEQ_CV[1],
                jacks::OUT_SEQ_TRIG[0],
                jacks::OUT_SEQ_TRIG[1],
                jacks::OUT_EG1,
                jacks::OUT_EG2,
            ]
            .map(|k| e.jack_out(k))
        })
        .collect()
}

#[test]
fn with_corrupt_at_zero_a_program_plays_the_same_under_any_seed() {
    // PLAN §2: nothing random acts without CORRUPT or a flip. (The oscillators' start
    // phases and the noise are seeded too, so the audio itself differs per seed.)
    let b = blocks(&rich(5));
    let mut runs = Vec::new();
    for seed in [1u64, 2, 77] {
        let mut e = Engine::new(FS, seed);
        load(&mut e, &b);
        runs.push((seq_trace(&mut e, 3 * FS as usize), blocks(&e)));
    }
    assert!(runs[0].0.iter().any(|j| j[2] > 0.0), "it plays");
    assert!(runs.windows(2).all(|w| w[0] == w[1]));
}

#[test]
fn with_corrupt_a_program_renders_identically_per_seed() {
    let b = blocks(&rich(6));
    let render = |seed: u64| {
        let mut e = Engine::new(FS, seed);
        load(&mut e, &b);
        e.set("corrupt_1", 8.0);
        e.set("corrupt_2", 6.5);
        let t = seq_trace(&mut e, 3 * FS as usize);
        let mut o = vec![0.0f32; FS as usize];
        e.process(&mut o);
        (t, o, blocks(&e))
    };
    let (a, b2) = (render(10), render(10));
    assert!(a == b2, "same seed, same render");
    let c = render(11);
    assert!(
        a.0 != c.0 || a.2 != c.2,
        "another seed corrupts differently"
    );
}

#[test]
fn out_of_range_blocks_are_clamped_into_a_valid_state() {
    let mut e = Engine::new(FS, 7);
    let junk: Vec<Vec<f32>> = (0..Engine::DATA.len())
        .map(|k| {
            (0..Engine::data_len(k))
                .map(|i| [99.0, -99.0, 0.4, f32::NAN][i % 4])
                .collect()
        })
        .collect();
    load(&mut e, &junk);
    let s = e.sequencers();
    for r in &s.rows {
        assert!((1..=STEPS).contains(&r.length()));
        assert!(r.write_offset() <= 1);
        for i in 0..STEPS {
            assert!(r.volts(i).abs() <= 5.0);
        }
    }
    assert!(e.qtz_mode() < 16);
    let mut o = vec![0.0f32; 4000];
    e.set("run", 1.0);
    e.process(&mut o);
    assert!(o.iter().all(|x| x.is_finite()));
}

/// The light code of row `k`'s indicator (kit/ui/leds.ts "bits"): colour, blink.
fn light(e: &Engine, ind: &str, i: usize) -> (u32, bool) {
    let k = Engine::INDICATORS.iter().position(|&n| n == ind).unwrap();
    let v = Instrument::indicator(e, k) as u32;
    let c = (v >> (3 * i)) & 7;
    (c & 3, c & 4 != 0)
}

#[test]
fn the_bit_lights_show_bits_play_heads_and_offset_write_heads() {
    // PLAN §2 bit LEDs: on bits colour 1, the play head colour 2, an offset write head
    // blinks; lengths, the mode and the MIDI division are indicators too.
    let mut e = Engine::new(FS, 8);
    for name in [
        "seq1_lights",
        "seq2_lights",
        "seq1_length",
        "seq2_length",
        "qtz_mode",
        "midi_division",
    ] {
        assert!(Engine::INDICATORS.contains(&name), "{name}");
    }
    let s = e.sequencers_mut();
    s.rows[0].set_bit(2, true);
    s.rows[0].set_bit(0, true);
    s.rows[1].set_length(6);
    s.rows[1].set_write_offset(1);
    let mut o = [0.0f32; 2];
    e.process(&mut o);
    assert_eq!(light(&e, "seq1_lights", 0), (2, false), "head on an on bit");
    assert_eq!(light(&e, "seq1_lights", 2), (1, false));
    assert_eq!(light(&e, "seq1_lights", 1), (0, false));
    assert_eq!(light(&e, "seq2_lights", 0), (2, false));
    assert_eq!(
        light(&e, "seq2_lights", 1),
        (0, true),
        "write head one ahead"
    );
    let ind = |n: &str| {
        let k = Engine::INDICATORS.iter().position(|&m| m == n).unwrap();
        Instrument::indicator(&e, k)
    };
    assert_eq!(ind("seq1_length"), 8.0);
    assert_eq!(ind("seq2_length"), 6.0);
    assert_eq!(ind("qtz_mode"), 3.0, "1-based: Major");
    assert_eq!(ind("midi_division"), 12.0, "1-based: 6 ticks");
    // Chained, SEQ2's head on SEQ2's bits shows on SEQ2's row.
    e.set("chain_seq", 1.0);
    e.set("tempo", 10.0);
    e.process(&mut o[..1]);
    let s = e.sequencers_mut();
    s.rows[0].set_write_offset(0);
    s.rows[1].set_write_offset(0);
    for _ in 0..9 {
        s.clock(1);
    }
    e.process(&mut o[..1]);
    assert_eq!(e.sequencers().play_head(1), 8);
    assert_eq!(light(&e, "seq2_lights", 0).0, 2);
    assert_eq!(
        light(&e, "seq1_lights", 0).0,
        2,
        "SEQ1's head still on its bit 1"
    );
}
