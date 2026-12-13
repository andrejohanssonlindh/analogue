//! W2.1: dsp::tzfm — the sine VCO with thru-zero FM and the held triangle (D-116 rows
//! 1–4, 6).
use dsp::oversample::{Factor, Oversampler};
use dsp::tzfm::{HoldTri, PEAK_V, TzSine, hz};

#[path = "fft.rs"]
mod fft;

/// D-116 rows 1, 2 and 6.
const VCO_HZ: (f32, f32) = (20.0, 5000.0);
const MOD_HZ: (f32, f32) = (0.05, 1300.0);
const INDEX_MAX: f32 = 5.0;

fn law(k: f32, (lo, hi): (f32, f32)) -> f32 {
    lo * (hi / lo).powf(k / 10.0)
}

fn cents(a: f64, b: f64) -> f64 {
    1200.0 * (a / b).log2()
}

/// Mean frequency over `seconds` from the phase run.
fn mean_hz(fs: f32, seconds: f64, mut f: impl FnMut(&mut TzSine)) -> f64 {
    let mut v = TzSine::new(fs, 0.0);
    let n = (seconds * f64::from(fs)) as usize;
    for _ in 0..n {
        f(&mut v);
    }
    v.total_turns() / (n as f64 / f64::from(fs))
}

#[test]
fn tracks_one_volt_per_octave_over_six_octaves() {
    for oct in 0..=6 {
        let want = 20.0 * 2f64.powi(oct);
        let f = hz(oct as f32, 20.0);
        let got = mean_hz(192_000.0, 1.0, |v| {
            v.step(f, 0.0, 0.0);
        });
        assert!(cents(got, want).abs() < 5.0, "octave {oct}: {got}");
    }
}

/// Frequency of a sine from its rising zero crossings.
fn zc_hz(x: &[f32], fs: f32) -> f64 {
    let z: Vec<f64> = (1..x.len())
        .filter(|&i| x[i - 1] < 0.0 && x[i] >= 0.0)
        .map(|i| (i - 1) as f64 + f64::from(-x[i - 1] / (x[i] - x[i - 1])))
        .collect();
    (z.len() - 1) as f64 * f64::from(fs) / (z[z.len() - 1] - z[0])
}

#[test]
fn knob_ends_of_both_oscillators() {
    for (k, want) in [(0.0, VCO_HZ.0), (10.0, VCO_HZ.1)] {
        let fs = 192_000.0;
        let mut v = TzSine::new(fs, 0.0);
        let x: Vec<f32> = (0..fs as usize)
            .map(|_| v.step(law(k, VCO_HZ), 0.0, 0.0))
            .collect();
        let got = zc_hz(&x, fs);
        assert!(
            (got / f64::from(want) - 1.0).abs() < 0.05,
            "VCO knob {k}: {got}"
        );
    }
    for (k, want, fs, secs) in [
        (0.0, MOD_HZ.0, 1000.0f32, 61.0f32),
        (10.0, MOD_HZ.1, 192_000.0, 1.0),
    ] {
        let mut t = HoldTri::new(fs, 0.0);
        let x: Vec<f32> = (0..(fs * secs) as usize)
            .map(|_| t.step(law(k, MOD_HZ), false))
            .collect();
        let got = zc_hz(&x, fs);
        assert!(
            (got / f64::from(want) - 1.0).abs() < 0.05,
            "MOD knob {k}: {got}"
        );
    }
}

#[test]
fn the_triangle_is_held_at_0_v_rising_while_the_gate_is_high() {
    let mut t = HoldTri::new(48_000.0, 0.6);
    for _ in 0..100 {
        t.step(440.0, false);
    }
    // The output is LATENCY samples late; after that the held value is 0 V.
    for i in 0..100 {
        let v = t.step(440.0, true);
        if i > HoldTri::LATENCY + 2 {
            assert!(v.abs() < 1e-5, "{i}: {v}");
        }
    }
    let r: Vec<f32> = (0..HoldTri::LATENCY + 8)
        .map(|_| t.step(440.0, false))
        .collect();
    let r = &r[HoldTri::LATENCY + 2..];
    assert!(
        r.windows(2).all(|w| w[1] > w[0]) && r[0] > 0.0,
        "rising from 0 V: {r:?}"
    );
    let peak = (0..48_000)
        .map(|_| t.step(440.0, false))
        .fold(0.0f32, |m, v| m.max(v.abs()));
    assert!((peak - PEAK_V).abs() < 0.1);
}

#[test]
fn thru_zero_fm_keeps_the_pitch_centre_at_every_depth() {
    let fs = 192_000.0f32;
    for ratio in [1.0f32, 2.0] {
        let fc = 440.0f32;
        let fm = fc / ratio;
        for d in 0..=10 {
            let index = INDEX_MAX * d as f32 / 10.0;
            let mut m = HoldTri::new(fs, 0.0);
            // A whole number of modulator periods.
            let secs = (2.0 * f64::from(fm)).round() / f64::from(fm);
            let got = mean_hz(fs, secs, |v| {
                let mv = m.step(fm, false) / PEAK_V;
                v.step(fc, index, mv);
            });
            assert!(
                cents(got, f64::from(fc)).abs() < 1.0,
                "{ratio}:1 index {index}: {got}"
            );
        }
    }
}

#[test]
fn fm_depth_zero_is_exactly_the_plain_sine() {
    let mut a = TzSine::new(48_000.0, 0.1);
    let mut b = TzSine::new(48_000.0, 0.1);
    let mut m = HoldTri::new(48_000.0, 0.3);
    for _ in 0..48_000 {
        let mv = m.step(97.0, false) / PEAK_V;
        assert_eq!(a.step(1000.0, 0.0, mv), b.step(1000.0, 0.0, 0.0));
    }
}

/// Runs `src` at 4x of 48 kHz and decimates to 48 kHz; returns the power spectrum of
/// `n` samples after the filters settle, and the full-scale (PEAK_V sine) bin power.
fn spectrum_4x(n: usize, mut src: impl FnMut() -> f32) -> (Vec<f64>, f64) {
    let mut down = Oversampler::new(Factor::X4);
    let mut y = vec![0.0f32; n + 4096];
    for o in y.iter_mut() {
        let mut q = [0.0f32; 4];
        for h in q.iter_mut() {
            *h = src();
        }
        let mut out = [0.0f32];
        down.downsample(&q, &mut out);
        *o = out[0];
    }
    let full = (f64::from(PEAK_V) * n as f64 / 4.0).powi(2);
    (fft::power(&y[4096..]), full)
}

/// Worst bin below 20 kHz that is not within 3 bins of a multiple of `bin`, dBFS.
fn worst_alias(p: &[f64], full: f64, bin: usize, n: usize) -> f64 {
    let near_harmonic = |b: usize| {
        let h = (b as f64 / bin as f64).round();
        (b as f64 - h * bin as f64).abs() <= 3.0
    };
    let top = (20_000.0 * n as f64 / 48_000.0) as usize;
    let worst = (4..top)
        .filter(|&b| !near_harmonic(b))
        .map(|b| p[b])
        .fold(0.0, f64::max);
    10.0 * (worst / full).log10()
}

#[test]
fn a_5_khz_carrier_at_the_maximum_index_aliases_below_60_dbfs() {
    // FM ratios 1:1 and 2:1, both on whole bins; every other line is an alias.
    let n = 1 << 15;
    let bin = 3414; // ≈ 5001 Hz
    for ratio in [1usize, 2] {
        let fc = bin as f32 * 48_000.0 / n as f32;
        let fs = 4.0 * 48_000.0;
        let (mut v, mut m) = (TzSine::new(fs, 0.0), HoldTri::new(fs, 0.0));
        let fm = fc / ratio as f32;
        let (p, full) = spectrum_4x(n, || {
            let mv = m.step(fm, false) / PEAK_V;
            v.step(fc, INDEX_MAX, mv)
        });
        let db = worst_alias(&p, full, bin / ratio, n);
        println!("5 kHz, {ratio}:1, index {INDEX_MAX}, 4x: worst alias {db:.1} dBFS");
        assert!(db < -60.0, "{ratio}:1 {db:.1} dBFS");
    }
}

#[test]
fn the_mod_vco_triangle_at_its_top_end_aliases_below_80_dbfs() {
    let n = 1 << 15;
    let bin = 887; // ≈ 1299 Hz
    let f = bin as f32 * 48_000.0 / n as f32;
    let mut m = HoldTri::new(4.0 * 48_000.0, 0.0);
    let (p, full) = spectrum_4x(n, || m.step(f, false));
    let db = worst_alias(&p, full, bin, n);
    println!("MOD VCO 1.3 kHz, 4x: worst alias {db:.1} dBFS");
    assert!(db < -80.0, "{db:.1} dBFS");
}

#[test]
fn fuzz_with_audio_rate_holds_and_wild_inputs_stays_bounded() {
    let mut s = 0x2545_F491_4F6C_DD1Du64;
    let mut rnd = || {
        s ^= s << 13;
        s ^= s >> 7;
        s ^= s << 17;
        (s >> 40) as f32 / (1u64 << 24) as f32
    };
    let fs = 192_000.0;
    let (mut v, mut m) = (TzSine::new(fs, 0.0), HoldTri::new(fs, 0.0));
    let (mut peak_v, mut peak_m) = (0.0f32, 0.0f32);
    for i in 0..400_000 {
        let wild = i % 9973 == 0;
        let f = if wild {
            [f32::NAN, f32::INFINITY, -1e9, 1e9][i % 4]
        } else {
            20_000.0 * rnd()
        };
        let hold = rnd() < 0.02;
        let mv = m.step(f, hold);
        let idx = if wild { f32::NAN } else { 10.0 * rnd() };
        let o = v.step(f, idx, mv / PEAK_V);
        assert!(o.is_finite() && mv.is_finite(), "{i}");
        peak_v = peak_v.max(o.abs());
        peak_m = peak_m.max(mv.abs());
    }
    println!("fuzz peaks: VCO {peak_v:.2} V, MOD {peak_m:.2} V");
    assert!(peak_v <= PEAK_V + 1e-3 && peak_m < 1.5 * PEAK_V);
}
