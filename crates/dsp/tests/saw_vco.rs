//! C2.1: dsp::saw_vco — saw and pulse at ±5 V, PW 1..99 % over −5..+5 V, exact 1 V/oct.
use dsp::oversample::{Factor, Oversampler};
use dsp::saw_vco::{SawVco, duty, hz};

#[path = "fft.rs"]
mod fft;

const RATE: f32 = 192_000.0; // 4x of 48 kHz
const C4: f32 = 261.625_58;

/// Saw and pulse at `f` with PWM `pwm_v` for `secs`, decimated to 48 kHz.
fn run(f: f32, pwm_v: f32, secs: f32) -> (Vec<f32>, Vec<f32>) {
    let mut v = SawVco::new(RATE, 0.0);
    let (mut ds, mut dp) = (Oversampler::new(Factor::X4), Oversampler::new(Factor::X4));
    let n = (secs * 48_000.0) as usize;
    let (mut saw, mut pulse) = (Vec::with_capacity(n), Vec::with_capacity(n));
    let (mut a, mut b) = ([0.0f32; 1], [0.0f32; 1]);
    let (mut s4, mut p4) = ([0.0f32; 4], [0.0f32; 4]);
    for _ in 0..n {
        for k in 0..4 {
            let o = v.step(f, pwm_v);
            s4[k] = o.saw;
            p4[k] = o.pulse;
        }
        ds.downsample(&s4, &mut a);
        dp.downsample(&p4, &mut b);
        saw.push(a[0]);
        pulse.push(b[0]);
    }
    (saw, pulse)
}

/// Frequency from the saw's resets (downward crossings of 0), interpolated, Hz.
fn period_hz(x: &[f32]) -> f64 {
    let skip = x.len() / 10;
    let mut c = Vec::new();
    for i in skip + 1..x.len() {
        if x[i - 1] >= 0.0 && x[i] < 0.0 && x[i - 1] - x[i] > 2.0 {
            c.push(i as f64 - 1.0 + f64::from(x[i - 1] / (x[i - 1] - x[i])));
        }
    }
    (c.len() - 1) as f64 * 48_000.0 / (c[c.len() - 1] - c[0])
}

#[test]
fn one_volt_per_octave_is_exact_and_tracks_within_5_cents_c2_to_c9() {
    // The law itself: 0 V at the reference, an octave per volt.
    for v in -6..=6 {
        let r = f64::from(hz(v as f32, C4)) / (f64::from(C4) * 2f64.powi(v));
        assert!((r - 1.0).abs() < 1e-6, "{v} V: ratio {r}");
    }
    // The oscillator: C2 (−2 V) to C9 (+5 V).
    for v in [-2.0f32, -1.0, 0.0, 1.0, 2.0, 3.0, 4.0, 5.0] {
        let want = f64::from(C4) * 2f64.powf(f64::from(v));
        let secs = (60.0 / want).max(0.25) as f32;
        let got = period_hz(&run(hz(v, C4), 0.0, secs).0);
        let cents = 1200.0 * (got / want).log2();
        eprintln!("{v:+} V: {got:.2} Hz ({cents:+.2} cents)");
        assert!(cents.abs() < 5.0, "{v} V: {cents} cents");
    }
}

#[test]
fn outputs_are_plus_minus_5_volts_and_the_saw_rises() {
    let (saw, pulse) = run(220.0, 0.0, 0.5);
    let span = |x: &[f32]| {
        let mut v = x[2400..].to_vec();
        v.sort_by(f32::total_cmp);
        (v[v.len() / 100], v[v.len() * 99 / 100])
    };
    for (name, x) in [("saw", &saw), ("pulse", &pulse)] {
        let (lo, hi) = span(x);
        assert!(
            (lo + 5.0).abs() < 0.3 && (hi - 5.0).abs() < 0.3,
            "{name}: {lo}..{hi}"
        );
    }
    let rising = saw.windows(2).skip(2400).filter(|w| w[1] > w[0]).count();
    assert!(rising > saw.len() * 8 / 10);
}

#[test]
fn pwm_volts_give_duty_1_to_99_percent() {
    assert_eq!(duty(0.0), 0.5);
    assert!((duty(-5.0) - 0.01).abs() < 1e-6 && (duty(5.0) - 0.99).abs() < 1e-6);
    // Beyond ±5 V the duty stays at its ends: the pulse never goes silent.
    assert_eq!(duty(-9.0), duty(-5.0));
    assert_eq!(duty(9.0), duty(5.0));
    for (pwm, want) in [(-5.0f32, 0.01f32), (-2.5, 0.255), (0.0, 0.5), (5.0, 0.99)] {
        let p = run(55.0, pwm, 1.0).1;
        let high = p[4800..].iter().filter(|v| **v > 0.0).count() as f32 / (p.len() - 4800) as f32;
        eprintln!("{pwm:+} V: duty {high:.4}");
        assert!((high - want).abs() < 0.005, "{pwm} V: {high}");
    }
}

#[test]
fn aliasing_of_a_4k_saw_at_4x_below_minus_60_db() {
    let n = 16_384usize;
    let f0 = 1365.0 * 48_000.0 / n as f64; // 3999.0 Hz, on a bin
    let x = run(f0 as f32, 0.0, (n + 4800) as f32 / 48_000.0).0;
    let db = fft::worst_nonharmonic_db(&x[x.len() - n..], 1365, 20_000.0);
    eprintln!("4 kHz saw: worst non-harmonic {db:.1} dB");
    assert!(db < -60.0, "{db} dB");
}

#[test]
fn phase_and_reset_are_exposed_for_dividers() {
    let mut v = SawVco::new(RATE, 0.0);
    let f = 1000.0;
    let mut resets = 0;
    for _ in 0..(RATE as usize) {
        v.step(f, 0.0);
        if let Some(x) = v.last_reset() {
            assert!(x > 0.0 && x <= 1.0);
            resets += 1;
        }
        assert!((0.0..1.0).contains(&v.phase()));
    }
    assert!((resets - 1000i32).abs() <= 1, "{resets}");
}
