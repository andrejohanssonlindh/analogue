//! CU1.3: the swarm's behaviour through the engine (docs/instruments/curdle/PLAN.md §5).
//! Each voice's order R, its oscillators' mean frequency and the output, measured
//! natively at 48 kHz.

use curdle::Engine;
use kit::Instrument;

const FS: f32 = 48_000.0;

fn engine(sets: &[(&str, f32)]) -> Engine {
    let mut e = Engine::new(FS, 5);
    for (id, v) in sets {
        e.set(id, *v);
    }
    e
}

/// Runs `secs` and returns voice 0's mean order R_h over the last `tail` seconds.
fn mean_order(e: &mut Engine, secs: f32, tail: f32, h: usize) -> f32 {
    let mut buf = vec![0.0f32; 480];
    let blocks = (secs * FS / 480.0) as usize;
    let from = blocks - (tail * FS / 480.0) as usize;
    let (mut sum, mut n) = (0.0, 0.0);
    for b in 0..blocks {
        e.process(&mut buf);
        if b >= from {
            sum += e.voice_state(0, h).0;
            n += 1.0;
        }
    }
    sum / n
}

/// Above the edge a voice curdles; below it, it stays a cloud.
#[test]
fn order_above_and_below_the_edge() {
    let mut below = engine(&[("couple", 1.0)]); // 0.4 × edge
    below.note_on(57, 100);
    let r_below = mean_order(&mut below, 3.0, 1.0, 1);
    let mut above = engine(&[("couple", 6.0)]); // 2.4 × edge
    above.note_on(57, 100);
    let r_above = mean_order(&mut above, 3.0, 1.0, 1);
    assert!(r_below < 0.35, "below the edge R = {r_below}");
    assert!(r_above > 0.8, "above the edge R = {r_above}");
}

/// The edge sits at the same knob place at any spread and pitch (COUPLE × the edge).
#[test]
fn the_edge_scales_with_spread_and_pitch() {
    for (spread, note) in [(3.0, 45u8), (3.0, 81), (8.0, 57), (1.0, 57)] {
        let mut e = engine(&[("couple", 6.0), ("spread", spread)]);
        e.note_on(note, 100);
        let r = mean_order(&mut e, 3.0, 1.0, 1);
        assert!(r > 0.8, "spread {spread} note {note}: R = {r}");
    }
}

/// HEAT melts the order; TWIST near 90° frustrates it.
#[test]
fn heat_and_twist_melt() {
    let mut hot = engine(&[("couple", 6.0), ("heat", 10.0)]);
    hot.note_on(57, 100);
    let r_hot = mean_order(&mut hot, 3.0, 1.0, 1);
    let mut twisted = engine(&[("couple", 6.0), ("twist", 10.0)]);
    twisted.note_on(57, 100);
    let r_tw = mean_order(&mut twisted, 3.0, 1.0, 1);
    assert!(r_hot < 0.4, "heat: R = {r_hot}");
    assert!(r_tw < 0.4, "twist: R = {r_tw}");
}

/// A locked swarm is in tune at any TWIST and SPREAD.
#[test]
fn locked_pitch_stays_on_the_note() {
    for sets in [
        [("twist", 3.0), ("spread", 3.0)],
        [("twist", 0.0), ("spread", 10.0)],
    ] {
        let mut e = engine(&[("couple", 8.0), sets[0], sets[1]]);
        e.note_on(57, 100);
        let mut buf = vec![0.0f32; 480];
        let mut f = 0.0;
        for b in 0..300 {
            e.process(&mut buf);
            if b >= 200 {
                f += e.voice_state(0, 1).1 / 100.0;
            }
        }
        let cents = 1200.0 * (f / 220.0).log2();
        assert!(cents.abs() < 8.0, "{sets:?}: {cents} cents off A3");
    }
}

/// CLUSTERS m: the first harmonic's order falls and the m-th harmonic's locks.
#[test]
fn clusters_condense_at_their_harmonic() {
    for (k, m) in [(1.0, 2usize), (2.0, 3)] {
        let mut e = engine(&[("couple", 6.0), ("clusters", k)]);
        e.note_on(57, 100);
        let rm = mean_order(&mut e, 3.0, 1.0, m);
        let r1 = e.voice_state(0, 1).0;
        assert!(rm > 0.8 && r1 < 0.2, "clusters {m}: R{m} = {rm}, R1 = {r1}");
    }
}

/// Voice 0 and 1's mean frequencies' interval, cents, over the last 3 of 6 s.
fn interval(notes: &[u8], bond: f32) -> (f32, Vec<curdle::engine::Bond>) {
    let mut e = engine(&[("couple", 6.0), ("bond", bond)]);
    for &n in notes {
        e.note_on(n, 100);
    }
    let mut buf = vec![0.0f32; 480];
    let (mut fa, mut fb) = (0.0f64, 0.0f64);
    for b in 0..600 {
        e.process(&mut buf);
        if b >= 300 {
            fa += f64::from(e.voice_state(0, 1).1);
            fb += f64::from(e.voice_state(1, 1).1);
        }
    }
    ((1200.0 * (fb / fa).log2()) as f32, e.bonds().to_vec())
}

/// BOND pulls an equal-tempered third to 5:4 and a fifth to 3:2; without it they stay.
#[test]
fn bond_tunes_chords_to_just_ratios() {
    let (third0, b0) = interval(&[60, 64], 0.0);
    assert!((third0 - 400.0).abs() < 1.0 && b0.is_empty(), "{third0}");
    let (third, bonds) = interval(&[60, 64], 10.0);
    assert_eq!((bonds[0].p, bonds[0].q), (5, 4));
    assert!((third - 386.31).abs() < 4.0, "third {third}");
    let (fifth, _) = interval(&[60, 67], 10.0);
    assert!((fifth - 701.96).abs() < 4.0, "fifth {fifth}");
}

#[test]
fn bond_ratios() {
    use curdle::engine::bond_ratio;
    assert_eq!(bond_ratio(2f32.powf(4.0 / 12.0)), Some((5, 4)));
    assert_eq!(bond_ratio(2f32.powf(7.0 / 12.0)), Some((3, 2)));
    assert_eq!(bond_ratio(2.0), Some((2, 1)));
    assert_eq!(bond_ratio(2f32.powf(3.0 / 12.0)), Some((6, 5)));
    assert_eq!(bond_ratio(2f32.powf(6.0 / 12.0)), Some((7, 5)));
    assert_eq!(
        bond_ratio(2f32.powf(1.0 / 12.0)),
        None,
        "a semitone has no small ratio"
    );
}

/// Far down the RANGE the oscillators are clicks, and the crowd falls into time: the
/// onsets in the first second are many, in the last few.
#[test]
fn a_crowd_of_clicks_falls_into_time() {
    let mut e = engine(&[
        ("couple", 8.0),
        ("range", 1.0),
        ("grain", 6.0),
        ("set", 6.0),
        ("cutoff", 10.0),
    ]);
    e.note_on(48, 100);
    let mut x = vec![0.0f32; (6.0 * FS) as usize];
    e.process(&mut x);
    let onsets = |s: &[f32]| {
        let thr = 0.3 * s.iter().fold(0.0f32, |a, v| a.max(v.abs()));
        let mut n = 0;
        let mut last = -1.0e9f32;
        for (i, v) in s.iter().enumerate() {
            if v.abs() > thr {
                if (i as f32 - last) > 0.01 * FS {
                    n += 1;
                }
                last = i as f32;
            }
        }
        n
    };
    let sec = FS as usize;
    let (first, last) = (onsets(&x[..sec]), onsets(&x[x.len() - sec..]));
    assert!(
        first >= 12 && last <= 3,
        "onsets: first second {first}, last second {last}"
    );
}

/// The output is stereo, reproducible for a seed and different for another.
#[test]
fn stereo_and_seeded() {
    let run = |seed: u64| {
        let mut e = Engine::new(FS, seed);
        e.note_on(57, 100);
        let (mut l, mut r) = (vec![0.0f32; 24_000], vec![0.0f32; 24_000]);
        e.process_stereo(&mut l, &mut r);
        (l, r)
    };
    let (a, b) = (run(1), run(1));
    assert_eq!(a, b);
    let c = run(2);
    assert_ne!(a.0, c.0);
    let diff: f32 = a.0.iter().zip(&a.1).map(|(x, y)| (x - y).abs()).sum();
    assert!(diff > 1.0, "a scattered swarm is wide: {diff}");
    assert!(a.0.iter().all(|x| x.is_finite() && x.abs() <= 1.0));
}

/// The indicators: each sounding voice's order and level, and its 32 relative phases.
#[test]
fn indicators() {
    let mut e = engine(&[("couple", 8.0)]);
    assert_eq!(<Engine as Instrument>::INDICATORS.len(), 8 + 4 * 32);
    e.note_on(57, 100);
    let mut buf = vec![0.0f32; 48_000];
    e.process(&mut buf);
    assert!(e.indicator(0) > 0.8);
    assert!(e.indicator(4) > 0.5);
    assert_eq!(e.indicator(1), 0.0);
    let spread: f32 = (0..32).map(|j| e.indicator(8 + j).abs()).sum::<f32>() / 32.0;
    assert!(
        spread < 0.1,
        "a curdled voice's dots gather near 0: {spread}"
    );
    assert!(e.indicator(8 + 128).is_nan());
}

/// The voices setting limits polyphony.
#[test]
fn voices_setting() {
    let mut e = Engine::new(FS, 1);
    Instrument::set_settings(&mut e, &[2.0]);
    assert_eq!(Instrument::setting(&e, 0), 2.0);
    for n in [48, 52, 55] {
        e.note_on(n, 100);
    }
    let mut buf = vec![0.0f32; 4800];
    e.process(&mut buf);
    let sounding = (0..4).filter(|&v| e.voice_state(v, 1).2).count();
    assert_eq!(sounding, 2);
}

/// Every knob at its hottest, the wheels up and notes at both ends of the keyboard: the
/// output stays finite and bounded (a fuzz case once diverged here, CU1.4).
#[test]
fn the_hottest_swarm_stays_finite() {
    for fs in [44_100.0f32, 96_000.0] {
        let mut e = Engine::new(fs, 9);
        for (id, v) in [
            ("spread", 10.0),
            ("couple", 10.0),
            ("heat", 10.0),
            ("tide_rate", 10.0),
            ("tide_depth", 10.0),
            ("bond", 10.0),
            ("range", 9.0),
            ("twist", 10.0),
            ("clusters", 3.0),
            ("reso", 10.0),
            ("cutoff", 10.0),
            ("env_amt", 10.0),
        ] {
            e.set(id, v);
        }
        e.set("mod_wheel", 1.0);
        e.set("pitch_wheel", 1.0);
        for n in [0u8, 60, 122, 127] {
            e.note_on(n, 127);
        }
        let (mut l, mut r) = (vec![0.0f32; 48_000], vec![0.0f32; 48_000]);
        e.process_stereo(&mut l, &mut r);
        assert!(
            l.iter().chain(&r).all(|x| x.is_finite() && x.abs() <= 1.0),
            "{fs}"
        );
    }
}

/// Changing the voice count with notes held releases them all: no voice is left sounding
/// after its keys are up (the page's CPU governor lowers it under load; verifier CU1.8).
#[test]
fn a_voice_count_change_leaves_no_stuck_notes() {
    for (from, to) in [(4.0, 3.0), (4.0, 2.0), (2.0, 4.0)] {
        let mut e = Engine::new(FS, 1);
        e.set("couple", 6.0);
        e.set("release", 0.0);
        Instrument::set_settings(&mut e, &[from]);
        for n in [48, 52, 55, 59] {
            e.note_on(n, 100);
        }
        let mut buf = vec![0.0f32; 48_000];
        e.process(&mut buf);
        Instrument::set_settings(&mut e, &[to]);
        for n in [48, 52, 55, 59] {
            e.note_off(n);
        }
        e.process(&mut buf);
        let sounding: Vec<bool> = (0..4).map(|v| e.voice_state(v, 1).2).collect();
        assert_eq!(sounding, [false; 4], "{from} -> {to}");
        // And the new count plays and releases as usual.
        e.note_on(60, 100);
        e.process(&mut buf[..4800]);
        assert!((0..4).any(|v| e.voice_state(v, 1).2));
        e.note_off(60);
        e.process(&mut buf);
        assert!(
            (0..4).all(|v| !e.voice_state(v, 1).2),
            "{from} -> {to} after"
        );
    }
}

/// The tide (and each voice's SET ramp) runs on the frames that pass, not on how many
/// note-ons cut a control period short (CU1.9).
#[test]
fn note_ons_do_not_drift_the_tide() {
    let run = |notes: bool| {
        let mut e = Engine::new(FS, 2);
        e.set("tide_rate", 6.0);
        e.note_on(48, 100);
        let mut buf = vec![0.0f32; 1_210];
        for k in 0..40 {
            if notes {
                e.note_on(60 + (k % 12) as u8, 90);
            }
            e.process(&mut buf);
        }
        e.tide_phase()
    };
    let (a, b) = (run(false), run(true));
    // At most one control period (32 frames) apart: where the last period starts differs.
    // Before CU1.9 each note-on added the rest of a period: 0.0059 turns here.
    let tide_hz = 0.02 * 1000f32.powf(0.6);
    assert!((a - b).abs() < tide_hz * 32.0 / FS, "{a} vs {b}");
}
