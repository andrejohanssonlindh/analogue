//! FXboard's bitcrush tests (engine/src/nodes/bitcrush.rs), ported: the same signals,
//! 64-frame blocks and thresholds, through the physical-unit setters (FXboard's
//! `set_param`). Then the pedal's own: the knob laws and RAW as a switch.

use super::*;
use kit::Instrument;

const SR: f32 = 48000.0;

fn run(b: &mut Effect, x: &[f32]) -> Vec<f32> {
    let mut l = vec![];
    for blk in x.chunks(64) {
        let n = blk.len();
        let (mut a, mut c) = (vec![0.0; n], vec![0.0; n]);
        b.process([blk, blk], [&mut a, &mut c]);
        l.extend_from_slice(&a);
    }
    l
}

fn fresh() -> Effect {
    Effect::new(SR, 0).unwrap()
}

#[test]
fn bits_quantise_and_rate_holds_samples() {
    let x: Vec<f32> = (0..4800).map(|i| (i as f32 * 0.01).sin() * 0.9).collect();
    // 3 bits, full rate: within a block at most 9 levels (4 steps each side of zero),
    // evenly spaced.
    let mut b = fresh();
    b.set_bits(3.0);
    b.set_rate(48000.0);
    let y = run(&mut b, &x);
    for blk in y.chunks(64).skip(1) {
        let mut lv: Vec<f32> = blk.to_vec();
        lv.sort_by(|a, c| a.partial_cmp(c).unwrap());
        lv.dedup();
        assert!(lv.len() <= 9, "{lv:?}");
        let step = lv.windows(2).map(|w| w[1] - w[0]).fold(f32::MAX, f32::min);
        assert!(
            lv.iter()
                .all(|v| ((v / step) - (v / step).round()).abs() < 1e-3),
            "{lv:?}"
        );
    }

    // 16 bits at full rate is all but transparent.
    let mut b = fresh();
    b.set_bits(16.0);
    b.set_rate(48000.0);
    let y = run(&mut b, &x);
    assert!(y.iter().zip(&x).all(|(a, c)| (a - c).abs() < 1e-4));

    // 6 kHz: each value is held for 8 samples.
    let mut b = fresh();
    b.set_bits(16.0);
    b.set_rate(6000.0);
    let y = run(&mut b, &x);
    let changes = y.windows(2).filter(|w| w[0] != w[1]).count();
    assert!((changes as i32 - 4800 / 8).abs() <= 2, "{changes} changes");

    // MIX 0: dry.
    let mut b = fresh();
    b.set_bits(1.0);
    b.set_mix(0.0);
    let y = run(&mut b, &x);
    assert!(y.iter().zip(&x).all(|(a, c)| (a - c).abs() < 1e-6));
}

#[test]
fn quiet_input_is_crushed_not_cut_out() {
    // A sine at -26 dB (well under half a full-scale step at 1-2 bits).
    let x: Vec<f32> = (0..48000).map(|i| (i as f32 * 0.03).sin() * 0.05).collect();
    for bits in [1.0, 2.0, 1.5] {
        let mut b = fresh();
        b.set_bits(bits);
        b.set_rate(48000.0);
        let y = run(&mut b, &x);
        let rms = (y.iter().map(|v| v * v).sum::<f32>() / y.len() as f32).sqrt();
        assert!(rms > 0.02 && rms < 0.06, "{bits} bits: rms {rms}");
        let mut run_ = 0;
        let mut longest = 0;
        for v in &y {
            run_ = if v.abs() < 1e-6 { run_ + 1 } else { 0 };
            longest = longest.max(run_);
        }
        // Zero only around zero crossings (half a cycle at most), never for long.
        assert!(longest < 120, "{bits} bits: silent for {longest} samples");
    }
    // Silence in stays silence out.
    let mut b = fresh();
    b.set_bits(1.0);
    let y = run(&mut b, &[0.0; 4800]);
    assert!(y.iter().all(|v| *v == 0.0));
}

#[test]
fn raw_crush_steps_are_fixed_to_full_scale() {
    // 3 bits: every output a multiple of 1/4, whatever the input level.
    let x: Vec<f32> = (0..4800).map(|i| (i as f32 * 0.01).sin() * 0.9).collect();
    let mut b = fresh();
    b.set_raw(true);
    b.set_bits(3.0);
    b.set_rate(48000.0);
    let y = run(&mut b, &x);
    assert!(
        y.iter()
            .all(|v| ((v * 4.0) - (v * 4.0).round()).abs() < 1e-6)
    );
    let levels: std::collections::BTreeSet<i32> =
        y.iter().map(|v| (v * 4.0).round() as i32).collect();
    assert!(levels.len() >= 7 && levels.len() <= 9, "{levels:?}");
    // Quiet input at 1 bit rounds to nothing (the original behaviour).
    let q: Vec<f32> = x.iter().map(|v| v * 0.05).collect();
    let mut b = fresh();
    b.set_raw(true);
    b.set_bits(1.0);
    b.set_rate(48000.0);
    assert!(run(&mut b, &q).iter().all(|v| *v == 0.0));
}

#[test]
fn knobs_follow_their_laws_and_raw_is_a_switch() {
    let mut e = Bitcrush::new(SR, 0).unwrap();
    let idx = |id: &str| {
        (0..Bitcrush::param_count())
            .find(|&i| Bitcrush::param_id(i) == Some(id))
            .unwrap()
    };
    // Defaults: FXboard's (8 bits, 8 kHz, MIX 1, not raw).
    let p = e.pedal();
    assert_eq!(p.bits, 8.0);
    assert!((p.rate - 8000.0).abs() < 0.5, "{}", p.rate);
    assert_eq!(p.mix, 1.0);
    assert!(p.follow);
    // RATE's knob is log from 100 Hz to 48 kHz; its middle is the geometric mean.
    e.set(idx("rate"), 0.0);
    assert!((e.pedal().rate - 100.0).abs() < 1e-3);
    e.set(idx("rate"), 1.0);
    assert!((e.pedal().rate - 48000.0).abs() < 0.5);
    e.set(idx("rate"), 0.5);
    assert!((e.pedal().rate - (100.0f32 * 48000.0).sqrt()).abs() < 0.5);
    e.set(idx("raw"), 1.0);
    assert!(!e.pedal().follow);
    e.set(idx("raw"), 0.0);
    assert!(e.pedal().follow);
}
