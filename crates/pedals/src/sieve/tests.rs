//! SIEVE (FXboard's filter node, which has no tests of its own there): the responses at
//! CUTOFF, MIX, stability at full resonance and drive, and the knob laws.

use super::*;
use kit::Instrument;

const SR: f32 = 48000.0;

fn run(f: &mut Effect, x: &[f32]) -> Vec<f32> {
    let mut l = vec![];
    for blk in x.chunks(128) {
        let n = blk.len();
        let (mut a, mut c) = (vec![0.0; n], vec![0.0; n]);
        f.process([blk, blk], [&mut a, &mut c]);
        assert_eq!(a, c);
        l.extend_from_slice(&a);
    }
    l
}

/// A filter at `cutoff` (settled: the smoothing starts at the default) in `mode`.
fn filter(cutoff: f32, reso: f32, mode: usize) -> Effect {
    let mut f = Effect::new(SR, 0).unwrap();
    f.set_cutoff(cutoff);
    f.set_reso(reso);
    f.mode = mode;
    run(&mut f, &[0.0; 9600]);
    f
}

/// Steady-state gain in dB of a sine at `hz`.
fn gain_db(f: &mut Effect, hz: f32) -> f32 {
    let n = (SR * 0.5) as usize;
    let x: Vec<f32> = (0..n)
        .map(|i| (2.0 * core::f32::consts::PI * hz * i as f32 / SR).sin() * 0.5)
        .collect();
    let y = run(f, &x);
    let tail = n / 2;
    let rms = |v: &[f32]| (v.iter().map(|a| a * a).sum::<f32>() / v.len() as f32).sqrt();
    20.0 * (rms(&y[tail..]) / rms(&x[tail..])).log10()
}

/// The frequency where the response crosses −3 dB, by bisection on a log scale, between
/// `lo` and `hi` (the response falling from `lo` to `hi` for a low-pass, rising for a
/// high-pass).
fn corner(cutoff: f32, mode: usize, lo: f32, hi: f32) -> f32 {
    let (mut a, mut b) = (lo.ln(), hi.ln());
    for _ in 0..24 {
        let m = 0.5 * (a + b);
        let g = gain_db(&mut filter(cutoff, 0.3, mode), m.exp());
        let above = g > -3.0103;
        // Low-pass: above −3 dB means below the corner.
        if above == (mode == 0) {
            a = m;
        } else {
            b = m;
        }
    }
    (0.5 * (a + b)).exp()
}

#[test]
fn low_pass_is_3_db_down_at_cutoff() {
    for fc in [100.0f32, 1000.0, 5000.0] {
        let c = corner(fc, 0, fc / 4.0, (fc * 4.0).min(20000.0));
        eprintln!("LP at {fc} Hz: −3 dB at {c:.1} Hz");
        assert!(
            (c / fc - 1.0).abs() < 0.10,
            "LP at {fc} Hz: −3 dB at {c:.1} Hz"
        );
        // Two octaves above it, down by about 24 dB (two poles).
        let g = gain_db(&mut filter(fc, 0.3, 0), fc * 4.0);
        assert!(g < -20.0, "LP at {fc} Hz: {g:.1} dB two octaves up");
        assert!(gain_db(&mut filter(fc, 0.3, 0), fc / 10.0).abs() < 0.2);
    }
}

#[test]
fn high_pass_and_band_pass_at_cutoff() {
    for fc in [200.0f32, 2000.0] {
        let c = corner(fc, 2, fc / 4.0, fc * 4.0);
        eprintln!("HP at {fc} Hz: −3 dB at {c:.1} Hz");
        assert!(
            (c / fc - 1.0).abs() < 0.10,
            "HP at {fc} Hz: −3 dB at {c:.1} Hz"
        );
        assert!(gain_db(&mut filter(fc, 0.3, 2), fc / 4.0) < -20.0);
        // Band-pass: unity at CUTOFF (normalised), falling either side.
        let mut f = filter(fc, 0.6, 1);
        let at = gain_db(&mut f, fc);
        assert!(at.abs() < 0.3, "BP at {fc} Hz: {at:.2} dB");
        assert!(gain_db(&mut filter(fc, 0.6, 1), fc / 8.0) < -12.0);
        assert!(gain_db(&mut filter(fc, 0.6, 1), fc * 8.0) < -12.0);
    }
}

#[test]
fn mix_zero_is_dry_and_full_settings_stay_bounded() {
    let x: Vec<f32> = (0..9600)
        .map(|i| ((i * 7919 % 1000) as f32 / 500.0 - 1.0) * 0.8)
        .collect();
    let mut f = filter(800.0, 0.3, 0);
    f.set_mix(0.0);
    assert!(run(&mut f, &x).iter().zip(&x).all(|(a, b)| a == b));
    // Full resonance and drive in every mode, with a cutoff jumping across the range:
    // finite and bounded.
    for mode in 0..3 {
        let mut f = filter(20.0, 1.0, mode);
        f.set_drive(1.0);
        let mut peak = 0.0f32;
        for (k, blk) in x.chunks(960).enumerate() {
            f.set_cutoff(if k % 2 == 0 { 20000.0 } else { 20.0 });
            for v in run(&mut f, blk) {
                assert!(v.is_finite());
                peak = peak.max(v.abs());
            }
        }
        assert!(peak < 40.0, "mode {mode}: peak {peak}");
    }
}

#[test]
fn cutoff_is_smoothed() {
    // A jump from 100 Hz to 10 kHz moves the filter over about 10 ms, not at once.
    let mut f = filter(100.0, 0.3, 0);
    f.set_cutoff(10000.0);
    run(&mut f, &[0.0; 48]);
    assert!(f.cutoff_smooth < 2000.0, "{}", f.cutoff_smooth);
    run(&mut f, &[0.0; 4800]);
    assert!((f.cutoff_smooth - 10000.0).abs() < 1.0);
}

#[test]
fn a_cutoff_set_before_any_audio_applies_at_once() {
    // A pedal loaded with its values (a scene, a reload) starts there, without a sweep
    // from the default.
    let mut f = Effect::new(SR, 0).unwrap();
    f.set_cutoff(100.0);
    assert_eq!(f.cutoff_smooth, 100.0);
    run(&mut f, &[0.0; 64]);
    f.set_cutoff(5000.0);
    assert_eq!(f.cutoff_smooth, 100.0);
}

#[test]
fn knobs_follow_their_laws() {
    let mut e = Sieve::new(SR, 0).unwrap();
    let idx = |id: &str| {
        (0..Sieve::param_count())
            .find(|&i| Sieve::param_id(i) == Some(id))
            .unwrap()
    };
    let p = e.pedal();
    // Defaults: FXboard's (1200 Hz, RESO 0.3, DRIVE 0, MIX 1, LP).
    assert!((p.cutoff - 1200.0).abs() < 0.5, "{}", p.cutoff);
    assert_eq!((p.reso, p.drive, p.mix, p.mode), (0.3, 0.0, 1.0, 0));
    e.set(idx("cutoff"), 0.0);
    assert!((e.pedal().cutoff - 20.0).abs() < 1e-3);
    e.set(idx("cutoff"), 1.0);
    assert!((e.pedal().cutoff - 20000.0).abs() < 0.5);
    e.set(idx("cutoff"), 0.5);
    assert!((e.pedal().cutoff - (20.0f32 * 20000.0).sqrt()).abs() < 0.1);
    for (v, m) in [(0.0, 0), (1.0, 1), (2.0, 2), (1.4, 1)] {
        e.set(idx("mode"), v);
        assert_eq!(e.pedal().mode, m);
    }
}
