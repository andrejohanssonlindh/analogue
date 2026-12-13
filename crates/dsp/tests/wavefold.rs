//! W2.3: dsp::wavefold — the smooth folder of D-116 rows 10–12 (A = 12 V, gain 1..32).
use dsp::oversample::{Factor, Oversampler};
use dsp::rng::Rng;
use dsp::wavefold::Wavefold;
use std::f64::consts::TAU;

#[path = "fft.rs"]
mod fft;

const A: f32 = 12.0;
const GAIN_MAX: f32 = 32.0;

fn gain(fold: f32) -> f32 {
    GAIN_MAX.powf(fold / 10.0)
}

/// Harmonic amplitudes 1..=n of a 5 V sine at 100 Hz folded at 192 kHz (1 s).
fn harmonics(fold: f32, bias: f32, n: usize) -> Vec<f64> {
    let fs = 192_000.0f64;
    let mut w = Wavefold::new(A);
    let g = gain(fold);
    let y: Vec<f32> = (0..fs as usize)
        .map(|i| w.process(5.0 * (TAU * 100.0 * i as f64 / fs).sin() as f32, g, bias))
        .collect();
    (1..=n)
        .map(|h| {
            let (mut c, mut s) = (0.0f64, 0.0f64);
            for (i, &v) in y.iter().enumerate() {
                let p = TAU * 100.0 * h as f64 * i as f64 / fs;
                c += f64::from(v) * p.cos();
                s += f64::from(v) * p.sin();
            }
            2.0 * (c * c + s * s).sqrt() / y.len() as f64
        })
        .collect()
}

fn db(x: f64) -> f64 {
    20.0 * x.log10()
}

#[test]
fn fold_0_is_clean() {
    let h = harmonics(0.0, 0.0, 15);
    let thd = h[1..].iter().map(|a| a * a).sum::<f64>().sqrt() / h[0];
    println!("FOLD 0: THD {:.3} %", 100.0 * thd);
    assert!(thd < 0.01);
}

#[test]
fn the_harmonic_count_rises_with_fold() {
    let mut last = 0;
    let mut counts = Vec::new();
    for k in 0..=10 {
        let h = harmonics(k as f32, 0.0, 60);
        let total = h.iter().map(|a| a * a).sum::<f64>().sqrt();
        let n = h.iter().filter(|&&a| db(a / total) > -40.0).count();
        counts.push(n);
        assert!(n >= last, "FOLD {k}: {n} harmonics after {last}");
        last = n;
    }
    println!("harmonics above −40 dB by FOLD 0..10: {counts:?}");
    assert!(counts[10] >= counts[0] + 5, "{counts:?}");
}

#[test]
fn bias_0_is_odd_and_bias_adds_even_harmonics() {
    for fold in [3.0, 6.0, 10.0] {
        let h = harmonics(fold, 0.0, 20);
        let total = h.iter().map(|a| a * a).sum::<f64>().sqrt();
        let worst_even = h
            .iter()
            .skip(1)
            .step_by(2)
            .map(|a| db(a / total))
            .fold(-400.0, f64::max);
        assert!(
            worst_even < -60.0,
            "FOLD {fold}, BIAS 0: even {worst_even:.1} dB"
        );
        let h = harmonics(fold, 1.0, 20);
        let total = h.iter().map(|a| a * a).sum::<f64>().sqrt();
        let best_even = h
            .iter()
            .skip(1)
            .step_by(2)
            .map(|a| db(a / total))
            .fold(-400.0, f64::max);
        assert!(
            best_even > -40.0,
            "FOLD {fold}, BIAS 1 V: even {best_even:.1} dB"
        );
    }
}

#[test]
fn the_curve_has_no_breakpoints() {
    // Second differences of the static curve bounded by its smooth bound g²/A · h².
    let w = Wavefold::new(A);
    let g = GAIN_MAX;
    let h = 1e-3f64;
    let mut worst = 0.0f64;
    let f = |x: f64| f64::from(w.curve(x as f32, g, 0.0));
    let mut x = -10.0;
    while x < 10.0 {
        let d2 = (f(x + h) - 2.0 * f(x) + f(x - h)) / (h * h);
        worst = worst.max(d2.abs());
        x += 0.01;
    }
    let bound = f64::from(g * g / A);
    assert!(worst <= 1.05 * bound + 50.0, "{worst:.1} vs {bound:.1}");
}

#[test]
fn full_fold_of_1_khz_at_48_khz_aliases_below_60_db() {
    // 4x oversampled, as an engine at 48 kHz runs it.
    let n = 1 << 15;
    let fs = 48_000.0f64;
    let bin = 683; // ≈ 1000.4 Hz, a whole number of periods
    let f0 = bin as f64 * fs / n as f64;
    let mut up = Oversampler::new(Factor::X4);
    let mut down = Oversampler::new(Factor::X4);
    let mut w = Wavefold::new(A);
    let mut y = vec![0.0f32; n + 4096];
    let mut hi = [0.0f32; 4];
    for (i, o) in y.iter_mut().enumerate() {
        let x = 5.0 * (TAU * f0 * i as f64 / fs).sin() as f32;
        up.upsample(&[x], &mut hi);
        for v in hi.iter_mut() {
            *v = w.process(*v, GAIN_MAX, 0.0);
        }
        let mut out = [0.0f32];
        down.downsample(&hi, &mut out);
        *o = out[0];
    }
    let tail = &y[4096..];
    let worst = fft::worst_nonharmonic_db(tail, bin, 20_000.0);
    println!("full fold, 1 kHz: worst non-harmonic {worst:.1} dB");
    assert!(worst < -60.0, "{worst:.1} dB");
}

#[test]
fn fuzz_stays_finite_and_bounded() {
    let mut r = Rng::stream(2026, 23);
    let mut w = Wavefold::new(A);
    for _ in 0..1_000_000 {
        let x = r.next_f32() * 40.0 - 20.0;
        let g = gain(r.next_f32() * 12.0 - 1.0);
        let b = r.next_f32() * 5.0 - 2.5;
        let y = w.process(x, g, b);
        assert!(y.is_finite() && y.abs() <= A * 1.0001, "{y}");
    }
    assert!(w.process(f32::NAN, 1.0, 0.0).is_finite());
}
