//! W4.2: the manual's patch tips [WM pp.24, 50–51] on the bay. Each renders without NaN,
//! DC or runaway, the same twice per seed, and does what the tip is for.

use kit::Instrument;
use whisk::Engine;
use whisk::jacks::{INPUT_IDS, OUT_MIXER, OUTPUT_IDS};

const FS: f32 = 48_000.0;

fn input(id: &str) -> usize {
    INPUT_IDS.iter().position(|&j| j == id).unwrap()
}

fn output(id: &str) -> usize {
    OUTPUT_IDS.iter().position(|&j| j == id).unwrap()
}

struct Tip {
    name: &'static str,
    knobs: &'static [(&'static str, f32)],
    cables: &'static [(&'static str, &'static str)],
    /// A jack held at a voltage from outside (the rack, another module).
    ext: Option<(&'static str, f32)>,
    /// RUN on, and the TRIGGER button pressed every `hits` seconds (0: never).
    run: bool,
    hits: f32,
    /// SEQ1's bits at the start (bit 1 the lowest).
    pattern: u8,
}

/// The patch's knobs over a quiet panel: the VCO's sine into both paths.
fn engine(tip: &Tip, seed: u64) -> Engine {
    let mut e = Engine::new(FS, seed);
    for (id, v) in [
        ("vco_level", 5.0),
        ("eg1_decay", 4.0),
        ("eg2_decay", 5.0),
        ("volume", 8.0),
        ("tempo", 6.0),
    ] {
        e.set(id, v);
    }
    for (id, v) in tip.knobs {
        e.set(id, *v);
    }
    // The knobs glide from their defaults: let them settle before the patch plays.
    e.process(&mut vec![0.0f32; 4_800]);
    for (i, o) in tip.cables {
        e.set_cable(input(i), Some(output(o)));
    }
    if let Some((i, v)) = tip.ext {
        e.set_jack_external(input(i), Some(v));
    }
    for k in 0..8 {
        e.sequencers_mut().rows[0].set_bit(k, tip.pattern >> k & 1 == 1);
    }
    if tip.run {
        e.set("run", 1.0);
    }
    e
}

/// 4 s of output and the SEQ1 bit patterns seen, one per 10 ms.
fn render(tip: &Tip, seed: u64) -> (Vec<f32>, Vec<u8>) {
    let mut e = engine(tip, seed);
    let n = (FS * 4.0) as usize;
    let hit = (tip.hits * FS) as usize;
    let mut x = vec![0.0f32; n];
    let mut bits = Vec::new();
    for (i, s) in x.iter_mut().enumerate() {
        if hit > 0 && i % hit == 0 {
            e.set("trigger", 1.0);
        }
        if hit > 0 && i % hit == 480 {
            e.set("trigger", 0.0);
        }
        let mut o = [0.0f32; 1];
        e.process(&mut o);
        *s = o[0];
        if i % 480 == 0 {
            bits.push(e.sequencers().rows[0].bits());
        }
    }
    (x, bits)
}

fn rms(x: &[f32]) -> f32 {
    (x.iter().map(|v| v * v).sum::<f32>() / x.len().max(1) as f32).sqrt()
}

/// No NaN, no DC, no runaway: finite and within full scale, the mean near 0, and (after a
/// first second for a patch that builds up) the last half second no louder than twice the
/// loudest half second before it.
fn healthy(name: &str, x: &[f32]) {
    assert!(
        x.iter().all(|v| v.is_finite() && v.abs() <= 1.0),
        "{name}: NaN or over full scale"
    );
    let tail = &x[x.len() / 2..];
    let mean = tail.iter().sum::<f32>() / tail.len() as f32;
    assert!(mean.abs() < 0.01, "{name}: DC {mean}");
    let h = x.len() / 8;
    let before = (2..7)
        .map(|k| rms(&x[k * h..(k + 1) * h]))
        .fold(0.0f32, f32::max);
    let last = rms(&x[7 * h..]);
    assert!(
        last <= 2.0 * before + 1e-4,
        "{name}: runaway {before} → {last}"
    );
}

const TIPS: [Tip; 5] = [
    // MOD VCO → BIT FLIP 1: the triangle writes SEQ1's bits as it rises and falls [WM p.24].
    Tip {
        name: "mod vco flips seq1",
        knobs: &[
            ("mod_vco_freq", 3.0),
            ("vco_seq1_amt", 6.0),
            ("seq1_cv_range", 8.0),
            ("eg_trig_mix", 0.0),
        ],
        cables: &[("in_bit_flip1", "out_mvco")],
        ext: None,
        run: true,
        hits: 0.0,
        pattern: 0,
    },
    // EG2 → BIT FLIP 1: each hit's envelope flips bits while it is above the threshold
    // [WM p.50].
    Tip {
        name: "eg2 flips seq1",
        knobs: &[
            ("eg2_decay", 4.0),
            ("vco_seq1_amt", 6.0),
            ("seq1_cv_range", 8.0),
        ],
        cables: &[("in_bit_flip1", "out_eg2")],
        ext: None,
        run: true,
        hits: 0.3,
        pattern: 0,
    },
    // SEQ1 TRIG → VCO 1V/OCT: the triggers bend the pitch up for 5 ms, a click on each on
    // bit [WM p.50].
    Tip {
        name: "seq1 trig into pitch",
        knobs: &[("eg_trig_mix", 0.0)],
        cables: &[("in_vco_1voct", "out_seq1_trig")],
        ext: None,
        run: true,
        hits: 0.0,
        pattern: 0b0101_1001,
    },
    // An external CV into a VCA CV: the VCW path as a drone, no trigger needed [WM p.51].
    Tip {
        name: "external cv opens the vca",
        knobs: &[("blend", 0.0), ("fold", 4.0)],
        cables: &[],
        ext: Some(("in_vcw_vca", 6.0)),
        run: false,
        hits: 0.0,
        pattern: 0,
    },
    // U MIX as a submix into VCW IN: the ring (U MIX 1) and MOD VCO (U MIX 2) into the
    // folder, the mixer left for the filter [WM p.51].
    Tip {
        name: "u mix submix into vcw",
        knobs: &[
            ("umix1_level", 7.0),
            ("mod_vco_freq", 7.0),
            ("blend", 0.0),
            ("fold", 3.0),
        ],
        cables: &[("in_vcw", "out_umix"), ("in_umix2", "out_mvco")],
        ext: None,
        run: false,
        hits: 0.25,
        pattern: 0,
    },
];

#[test]
fn every_tip_renders_cleanly_and_reproducibly() {
    for tip in &TIPS {
        let (a, bits_a) = render(tip, 11);
        healthy(tip.name, &a);
        assert!(rms(&a) > 0.01, "{}: silent ({})", tip.name, rms(&a));
        let (b, bits_b) = render(tip, 11);
        assert!(
            a == b && bits_a == bits_b,
            "{}: not the same twice",
            tip.name
        );
    }
}

#[test]
fn the_bit_flip_cables_write_the_pattern() {
    // All bits start off; CORRUPT is fully CCW, so only the cable flips them.
    for tip in &TIPS[..2] {
        let (_, bits) = render(tip, 11);
        let changes = bits.windows(2).filter(|w| w[0] != w[1]).count();
        assert!(bits.iter().any(|&b| b != 0), "{}: no bit written", tip.name);
        assert!(
            changes >= 4,
            "{}: the pattern changed {changes} times",
            tip.name
        );
        // The same tip uncabled writes nothing (W4.3a: each tip's own control).
        let (_, none) = render(
            &Tip {
                cables: &[],
                ..*tip
            },
            11,
        );
        assert!(
            none.iter().all(|&b| b == 0),
            "{} uncabled: bits written",
            tip.name
        );
    }
}

#[test]
fn feedback_loops_stay_bounded_for_20_seconds() {
    // W4.3a: the VCA into FOLD, CUTOFF and BLEND, U MIX fed back into itself and the
    // VCF IN, NOISE into SYNC, at 48 and 96 kHz: finite, within full scale, and the last
    // second no louder than twice the loudest second from 2 s on.
    for fs in [48_000.0f32, 96_000.0] {
        let mut e = Engine::new(fs, 5);
        for (id, v) in [
            ("vco_level", 6.0),
            ("ring_level", 4.0),
            ("fold", 4.0),
            ("resonance", 9.0),
            ("eg2_decay", 7.0),
            ("umix1_level", 8.0),
            ("volume", 8.0),
            ("tempo", 7.0),
            ("corrupt_1", 7.0),
        ] {
            e.set(id, v);
        }
        for (i, o) in [
            ("in_fold", "out_vca"),
            ("in_cutoff", "out_vca"),
            ("in_blend", "out_vca"),
            ("in_umix1", "out_umix"),
            ("in_vcf", "out_umix"),
            ("in_mvco_sync", "out_noise"),
        ] {
            e.set_cable(input(i), Some(output(o)));
        }
        e.set("run", 1.0);
        let n = fs as usize;
        let mut sec = Vec::new();
        let mut x = vec![0.0f32; n];
        for _ in 0..20 {
            e.process(&mut x);
            assert!(x.iter().all(|v| v.is_finite() && v.abs() <= 1.0), "{fs}");
            sec.push(rms(&x));
        }
        let before = sec[2..19].iter().fold(0.0f32, |m, &v| m.max(v));
        assert!(sec[19] <= 2.0 * before + 1e-4, "{fs}: {sec:?}");
        assert!(before > 0.01, "{fs}: the loop sounds ({before})");
    }
}

#[test]
fn the_seq1_triggers_bend_the_pitch() {
    let tip = &TIPS[2];
    let mut e = engine(tip, 11);
    let mut plain = engine(
        &Tip {
            cables: &[],
            ..TIPS[2]
        },
        11,
    );
    // Rising zero crossings of the MIXER jack (the VCO's sine) per 10 ms window: the
    // cabled VCO runs faster in the windows with a pulse (5 V for 5 ms: 5 octaves up)
    // and at the plain pitch in the others.
    let w = (FS * 0.01) as usize;
    let (mut faster, mut same) = (0, 0);
    let (mut pe, mut pp) = (0.0f32, 0.0f32);
    for _ in 0..100 {
        let (mut ce, mut cp) = (0, 0);
        for _ in 0..w {
            e.process(&mut [0.0f32; 1]);
            plain.process(&mut [0.0f32; 1]);
            let (xe, xp) = (e.jack_out(OUT_MIXER), plain.jack_out(OUT_MIXER));
            ce += usize::from(pe < 0.0 && xe >= 0.0);
            cp += usize::from(pp < 0.0 && xp >= 0.0);
            (pe, pp) = (xe, xp);
        }
        if ce > cp + 2 {
            faster += 1;
        } else if ce.abs_diff(cp) <= 1 {
            same += 1;
        }
    }
    assert!(
        faster >= 3,
        "the pulses raised the pitch in {faster} windows"
    );
    assert!(
        faster + same == 100 && same > 50,
        "{faster} faster, {same} the same"
    );
}

#[test]
fn an_external_cv_holds_the_vca_open() {
    let tip = &TIPS[3];
    let (x, _) = render(tip, 11);
    assert!(rms(&x[x.len() / 2..]) > 0.05, "a drone without triggers");
    let (y, _) = render(
        &Tip {
            ext: None,
            ..TIPS[3]
        },
        11,
    );
    assert!(rms(&y) < 1e-4, "closed without the CV ({})", rms(&y));
}

#[test]
fn the_u_mix_submix_feeds_the_folder() {
    // With the mixer off, the VCW path hears only U MIX through VCW IN.
    let knobs: &[(&str, f32)] = &[
        ("umix1_level", 7.0),
        ("mod_vco_freq", 7.0),
        ("blend", 0.0),
        ("fold", 3.0),
        ("vco_level", 0.0),
        ("ring_level", 0.0),
        ("mod_vco_level", 0.0),
        ("noise_level", 0.0),
    ];
    let cabled = Tip { knobs, ..TIPS[4] };
    let (x, _) = render(&cabled, 11);
    assert!(
        rms(&x) > 0.02,
        "the submix reaches the output ({})",
        rms(&x)
    );
    let (y, _) = render(
        &Tip {
            knobs,
            cables: &[],
            ..TIPS[4]
        },
        11,
    );
    assert!(
        rms(&y) < 1e-3,
        "without the cable the VCW path is silent ({})",
        rms(&y)
    );
}
