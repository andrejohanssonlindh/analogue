//! W3.5 clocks and triggers, and W3.4's CV path in the engine (SPEC §2 Clock, Triggers,
//! Quantizer; D-116 row 20, D-117 rows 22–24 and 30–32, D-130).

use kit::Instrument;
use whisk::jacks;
use whisk::{Engine, qtz};

const FS: f32 = 48_000.0;

fn engine() -> Engine {
    let mut e = Engine::new(FS, 7);
    e.set("eg_trig_mix", 0.0);
    e
}

/// Renders `n` frames one at a time, returning output jack `k` per frame.
fn jack_trace(e: &mut Engine, k: usize, n: usize) -> Vec<f32> {
    let mut o = [0.0f32; 1];
    (0..n)
        .map(|_| {
            e.process(&mut o);
            e.jack_out(k)
        })
        .collect()
}

fn rises(trace: &[f32]) -> Vec<usize> {
    let mut last = 0.0;
    let mut out = Vec::new();
    for (i, &v) in trace.iter().enumerate() {
        if v >= 2.5 && last < 2.5 {
            out.push(i);
        }
        last = v;
    }
    out
}

fn widths(trace: &[f32]) -> Vec<usize> {
    let r = rises(trace);
    r.iter()
        .map(|&i| trace[i..].iter().take_while(|&&v| v >= 2.5).count())
        .collect()
}

#[test]
fn steps_land_on_the_tempo_grid_at_both_ends() {
    // D-117 row 23: 0.5..40 steps/s; the first clock comes with RUN (D-130).
    for (knob, hz) in [(0.0f32, 0.5f32), (10.0, 40.0)] {
        let mut e = engine();
        e.set("tempo", knob);
        e.set("run", 1.0);
        let period = FS / hz;
        let n = (period * 3.5) as usize;
        let r = rises(&jack_trace(&mut e, jacks::OUT_CLOCK, n));
        assert_eq!(r[0], 0, "the first clock comes with RUN");
        assert!(r.len() >= 4, "{r:?}");
        for (k, &i) in r.iter().enumerate() {
            let want = k as f32 * period;
            assert!(
                (i as f32 - want).abs() <= 1.0 && (hz != 40.0 || i as f32 == want),
                "tempo {hz}: clock {k} at {i}, want {want}"
            );
        }
    }
}

#[test]
fn clock_and_trig_pulses_are_5_ms_at_5_v_or_half_a_fast_period() {
    // D-117 row 24.
    let mut e = engine();
    e.set("tempo", 10.0);
    for i in 0..8 {
        e.sequencers_mut().rows[0].set_bit(i, true);
    }
    e.set("run", 1.0);
    let clock = jack_trace(&mut e, jacks::OUT_CLOCK, 6000);
    assert!(clock.iter().all(|&v| v == 0.0 || v == 5.0));
    let w = widths(&clock);
    assert!(w[..w.len() - 1].iter().all(|&n| n == 240), "{w:?}");
    // An external clock at 400 Hz: SEQ1 TRIG lasts half its period (60 samples).
    let mut e = engine();
    for i in 0..8 {
        e.sequencers_mut().rows[0].set_bit(i, true);
    }
    e.set("run", 1.0);
    let mut o = [0.0f32; 1];
    let mut trig = Vec::new();
    for n in 0..4800 {
        let v = if n % 120 < 60 { 5.0 } else { 0.0 };
        e.set_jack_external(jacks::IN_CLOCK[0], Some(v));
        e.process(&mut o);
        trig.push(e.jack_out(jacks::OUT_SEQ_TRIG[0]));
    }
    let w = widths(&trig);
    assert!(w.len() > 30);
    assert!(
        w[2..w.len() - 1].iter().all(|&n| n.abs_diff(60) <= 1),
        "{w:?}"
    );
}

#[test]
fn clock_2_follows_a_cable_at_clock_1_until_it_is_patched() {
    // [WM pp.43–44]: CLOCK 2 is normalled to the CLOCK 1 jack.
    let mut e = engine();
    e.set("tempo", 0.0); // internal clock far slower than the cable's
    for i in 0..8 {
        e.sequencers_mut().rows[0].set_bit(i, true);
        e.sequencers_mut().rows[1].set_bit(i, true);
    }
    e.set("run", 1.0);
    let mut o = [0.0f32; 1];
    let (mut t1, mut t2) = (Vec::new(), Vec::new());
    for n in 0..9600 {
        let v1 = if n % 800 < 400 { 5.0 } else { 0.0 };
        e.set_jack_external(jacks::IN_CLOCK[0], Some(v1));
        if n == 4800 {
            e.set_jack_external(jacks::IN_CLOCK[1], Some(0.0));
        }
        e.process(&mut o);
        t1.push(e.jack_out(jacks::OUT_SEQ_TRIG[0]));
        t2.push(e.jack_out(jacks::OUT_SEQ_TRIG[1]));
    }
    let (r1, r2) = (rises(&t1), rises(&t2));
    let before = |r: &[usize]| r.iter().copied().filter(|&i| i < 4800).collect::<Vec<_>>();
    assert_eq!(before(&r1), before(&r2));
    assert!(before(&r1).len() >= 5);
    assert!(
        r2.iter().all(|&i| i < 4800),
        "a patched CLOCK 2 at 0 V stops SEQ2"
    );
    assert!(r1.iter().any(|&i| i > 4800));
}

#[test]
fn eg_trig_mix_sets_each_sequencers_velocity() {
    // D-116 row 20: SEQ1 1 − m, SEQ2 m, coincident triggers add, limited to 1.
    let peak = |mix: f32, bits: [bool; 2]| {
        let mut e = Engine::new(FS, 3);
        e.set("eg_trig_mix", mix);
        e.set("eg1_decay", 10.0);
        for (k, &on) in bits.iter().enumerate() {
            e.sequencers_mut().rows[k].set_bit(0, on);
        }
        e.set("run", 1.0);
        let mut o = [0.0f32; 64];
        e.process(&mut o);
        e.eg_volts().0
    };
    assert!((peak(0.0, [true, false]) - 8.0).abs() < 0.05);
    assert!(peak(0.0, [false, true]) < 1e-3, "SEQ2 suppressed at CCW");
    assert!((peak(10.0, [false, true]) - 8.0).abs() < 0.05);
    assert!(peak(10.0, [true, false]) < 1e-3);
    assert!((peak(5.0, [true, false]) - 4.0).abs() < 0.05);
    assert!((peak(5.0, [false, true]) - 4.0).abs() < 0.05);
    assert!((peak(5.0, [true, true]) - 8.0).abs() < 0.05);
    assert!((peak(2.0, [true, true]) - 8.0).abs() < 0.05, "limited to 1");
}

#[test]
fn a_patched_eg2_trig_takes_eg2_off_the_trigger_line() {
    // [WM p.43, p.45].
    let mut e = engine();
    e.set_jack_external(jacks::IN_EG2_TRIG, Some(0.0));
    e.set("trigger", 1.0);
    let mut o = [0.0f32; 32];
    e.process(&mut o);
    let (eg1, eg2) = e.eg_volts();
    assert!(eg1 > 7.0 && eg2 == 0.0, "{eg1} {eg2}");
    e.set_jack_external(jacks::IN_EG2_TRIG, Some(5.0));
    e.process(&mut o);
    assert!(e.eg_volts().1 > 7.0);
    // Unpatched, the button fires both.
    let mut e = engine();
    e.set("trigger", 1.0);
    e.process(&mut o);
    assert!(e.eg_volts().0 > 7.0 && e.eg_volts().1 > 7.0);
}

#[test]
fn a_patched_trigger_jack_replaces_its_normal() {
    // [WM p.45, p.58]: the button and the trigger mix are the jack's normal.
    let mut e = engine();
    e.set_jack_external(jacks::IN_TRIGGER, Some(0.0));
    e.set("trigger", 1.0);
    let mut o = [0.0f32; 32];
    e.process(&mut o);
    assert_eq!(e.eg_volts(), (0.0, 0.0));
    e.set_jack_external(jacks::IN_TRIGGER, Some(10.0));
    e.process(&mut o);
    assert!(e.eg_volts().0 > 7.0 && e.eg_volts().1 > 7.0);
}

#[test]
fn stopped_nothing_clocks() {
    // [WM p.34]: RUN/STOP stops both sequencers; the internal clock stops with it (D-130).
    let mut e = engine();
    e.set("tempo", 10.0);
    e.sequencers_mut().rows[0].set_bit(1, true);
    let mut o = [0.0f32; 1];
    let mut any = false;
    for n in 0..4800 {
        let v = if n % 100 < 50 { 5.0 } else { 0.0 };
        e.set_jack_external(jacks::IN_CLOCK[0], Some(v));
        e.process(&mut o);
        any |= e.jack_out(jacks::OUT_CLOCK) > 0.0 || e.jack_out(jacks::OUT_SEQ_TRIG[0]) > 0.0;
    }
    assert!(!any);
    assert_eq!(e.sequencers_mut().rows[0].play_head(), 0);
}

#[test]
fn the_seq_cv_jacks_carry_the_ranged_quantized_value() {
    // SPEC §3: SEQ CV after CV RANGE and the quantizer; unipolar per D-117 row 32.
    let mut e = engine();
    e.set("seq1_cv_range", 10.0);
    e.set_qtz_mode(1); // Chromatic
    let s = e.sequencers_mut();
    s.rows[0].set_bit(0, true);
    s.rows[0].set_volts(0, 1.04);
    e.set("run", 1.0);
    let v = jack_trace(&mut e, jacks::OUT_SEQ_CV[0], 10);
    assert!((v[9] - 1.0).abs() < 1e-5, "{}", v[9]);
    e.set_settings(&[0.0, 1.0]);
    let v = jack_trace(&mut e, jacks::OUT_SEQ_CV[0], 2);
    assert!((v[1] - qtz::unipolar(1.0)).abs() < 1e-5);
    // An off bit holds the last on bit's value (D-117 row 29).
    e.set_settings(&[0.0, 0.0]);
    e.set("tempo", 10.0);
    let v = jack_trace(&mut e, jacks::OUT_SEQ_CV[0], 4000);
    assert!(v.iter().all(|&x| (x - 1.0).abs() < 1e-5));
}

/// Frequency of `x` by interpolated rising zero crossings.
fn freq(x: &[f32]) -> f32 {
    let mut first = None;
    let mut last = 0.0;
    let mut n = 0;
    for i in 1..x.len() {
        if x[i - 1] < 0.0 && x[i] >= 0.0 {
            let t = (i - 1) as f32 + x[i - 1] / (x[i - 1] - x[i]);
            if first.is_none() {
                first = Some(t);
            } else {
                n += 1;
            }
            last = t;
        }
    }
    n as f32 * FS / (last - first.unwrap())
}

#[test]
fn the_vco_at_qtz_follows_the_seq1_cv() {
    // [WM p.25]: SEQ1 AMT at QTZ is 1 V/oct; within 5 cents per step.
    let mut e = engine();
    for (id, v) in [
        ("vco_freq", 3.0),
        ("vco_seq1_amt", 10.0),
        ("vco_eg1_amt", 5.0),
        ("fm_amt", 0.0),
        ("vco_level", 5.0),
        ("ring_level", 0.0),
        ("mod_vco_level", 0.0),
        ("noise_level", 0.0),
        ("blend", 10.0),
        ("cutoff", 10.0),
        ("resonance", 0.0),
        ("filter_mode", 0.0),
        ("eg2_decay", 10.0),
        ("volume", 10.0),
        ("seq1_cv_range", 10.0),
        ("tempo", 0.0),
    ] {
        e.set(id, v);
    }
    e.set_qtz_mode(1);
    let cvs = [0.0f32, 1.0, -0.5, 0.25];
    let s = e.sequencers_mut();
    for (i, &v) in cvs.iter().enumerate() {
        s.rows[0].set_bit(i, true);
        s.rows[0].set_volts(i, v);
    }
    s.rows[0].set_length(4);
    e.set("run", 1.0);
    let step = (FS * 2.0) as usize;
    let mut buf = vec![0.0f32; step * 4];
    e.process(&mut buf);
    let f: Vec<f32> = (0..4)
        .map(|k| freq(&buf[k * step + step / 4..k * step + step / 4 + 24_000]))
        .collect();
    for k in 1..4 {
        let cents = 1200.0 * (f[k] / f[0]).log2() - 1200.0 * cvs[k];
        eprintln!(
            "step {k}: {:.3} Hz over {:.3} Hz, {cents:+.3} cents",
            f[k], f[0]
        );
        assert!(
            cents.abs() < 5.0,
            "step {k}: {} Hz vs {} Hz, {cents} cents",
            f[k],
            f[0]
        );
    }
}

#[test]
fn the_corrupt_knobs_reach_their_sequencers() {
    // [WM p.11, p.16]: CORRUPT 1 acts on SEQ1's write head, CORRUPT 2 on SEQ2's.
    let mut e = engine();
    e.set("tempo", 10.0);
    e.set("corrupt_1", 10.0);
    e.set("run", 1.0);
    let mut o = vec![0.0f32; 48_000];
    e.process(&mut o);
    let s = e.sequencers();
    assert_ne!(s.rows[0].bits(), 0, "SEQ1 flipped bits on");
    assert_eq!(s.rows[1].bits(), 0, "SEQ2 untouched at CORRUPT 2 = 0");
    assert!(o.iter().any(|x| x.abs() > 0.01), "its triggers sound");
}
