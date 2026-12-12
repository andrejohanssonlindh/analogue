//! S2.3: LFO, noise, MIX and VC MIX against SPEC §1.3–1.4 and D-083 rows 6–9, D-084 row 21.
use dsp::oversample::{Factor, Oversampler};
use skillet::modsrc::{AcCouple, Lfo, MIX2_NORMAL_V, Noise, crossfade, lfo_hz, travel};

#[path = "fft.rs"]
mod fft;

/// LFO frequency measured from the triangle's upward crossings of 0, at 48 kHz (1x).
fn measure(hz: f32, secs: f32) -> f64 {
    let mut l = Lfo::new(48_000.0, 0.0);
    let n = (secs * 48_000.0) as usize;
    let x: Vec<f32> = (0..n).map(|_| l.step(hz).tri).collect();
    let mut c = Vec::new();
    for i in 1..n {
        if x[i - 1] < 0.0 && x[i] >= 0.0 {
            c.push(i as f64 - 1.0 + f64::from(-x[i - 1] / (x[i] - x[i - 1])));
        }
    }
    (c.len() - 1) as f64 * 48_000.0 / (c[c.len() - 1] - c[0])
}

#[test]
fn lfo_rate_law_knob_ends_and_cv_span() {
    let lo = measure(lfo_hz(0.0, 0.0), 40.0);
    let hi = measure(lfo_hz(10.0, 0.0), 1.0);
    let c_lo = measure(lfo_hz(5.0, -5.0), 40.0);
    let c_hi = measure(lfo_hz(5.0, 5.0), 1.0);
    eprintln!(
        "LFO: knob {lo:.3}..{hi:.1} Hz; centre ±5 V {c_lo:.3}..{c_hi:.1} Hz; centre {}",
        lfo_hz(5.0, 0.0)
    );
    for (got, want) in [(lo, 0.1), (hi, 350.0), (c_lo, 0.18), (c_hi, 190.0)] {
        assert!((got / want - 1.0).abs() < 0.10, "{got} vs {want}");
    }
    assert_eq!(lfo_hz(10.0, 5.0), 600.0);
}

#[test]
fn lfo_waves_are_plus_minus_5_volts_square_high_while_triangle_rises() {
    let mut l = Lfo::new(48_000.0, 0.0);
    let x: Vec<_> = (0..48_000).map(|_| l.step(10.0)).collect();
    let (mut agree, mut n) = (0, 0);
    for w in x.windows(2).skip(100) {
        let rising = w[1].tri > w[0].tri;
        if w[1].square.abs() > 4.0 {
            n += 1;
            if (w[1].square > 0.0) == rising {
                agree += 1;
            }
        }
    }
    assert!(agree as f64 / n as f64 > 0.99, "{agree}/{n}");
    // Levels from the 1st and 99th percentiles (a band-limited edge overshoots briefly).
    let span = |f: fn(&skillet::modsrc::LfoOut) -> f32| {
        let mut v: Vec<f32> = x.iter().map(f).collect();
        v.sort_by(f32::total_cmp);
        (v[v.len() / 100], v[v.len() * 99 / 100])
    };
    for (name, (lo, hi)) in [("tri", span(|o| o.tri)), ("square", span(|o| o.square))] {
        assert!(
            (lo + 5.0).abs() < 0.3 && (hi - 5.0).abs() < 0.3,
            "{name}: {lo}..{hi}"
        );
    }
}

#[test]
fn lfo_square_at_300_hz_aliases_below_minus_60_db() {
    // At 2x and decimated, as the voice runs it; an exact bin.
    let n = 16_384usize;
    let bin = 102usize;
    let f0 = bin as f64 * 48_000.0 / n as f64; // 298.8 Hz
    let mut l = Lfo::new(96_000.0, 0.0);
    let mut d = Oversampler::new(Factor::X2);
    let mut o = [0.0f32; 1];
    let mut x = Vec::with_capacity(n + 4800);
    for _ in 0..n + 4800 {
        let a = l.step(f0 as f32).square;
        let b = l.step(f0 as f32).square;
        d.downsample(&[a, b], &mut o);
        x.push(o[0]);
    }
    let db = fft::worst_nonharmonic_db(&x[4800..], bin, 20_000.0);
    eprintln!("300 Hz square: worst non-harmonic {db:.1} dB");
    assert!(db < -60.0, "{db}");
}

#[test]
fn noise_is_flat_and_1_7_volts_rms() {
    let mut nz = Noise::new(9);
    let n = 1 << 20;
    let x: Vec<f32> = (0..n).map(|_| nz.step()).collect();
    let rms = (x.iter().map(|v| f64::from(*v).powi(2)).sum::<f64>() / n as f64).sqrt();
    assert!((rms - 1.7).abs() < 0.02, "{rms}");
    let bands = fft::band_levels_db(
        &x,
        48_000.0,
        &[50.0, 100.0, 300.0, 1000.0, 3000.0, 10_000.0],
    );
    eprintln!("noise bands {bands:?}");
    let mean = bands.iter().sum::<f64>() / bands.len() as f64;
    assert!(bands.iter().all(|b| (b - mean).abs() < 1.0), "{bands:?}");
}

#[test]
fn mixers_crossfade_linearly_and_vc_mix_unpatched_is_0_to_5_volts() {
    // MIX: ±5 V at centre spans the crossfade.
    assert_eq!(travel(5.0, -5.0), 0.0);
    assert_eq!(travel(5.0, 5.0), 1.0);
    assert_eq!(travel(0.0, 0.0), 0.0);
    // VC MIX unpatched: MIX 1 = 0 V, MIX 2 = +5 V, linear within 1 %.
    for k in 0..=10 {
        let v = crossfade(0.0, MIX2_NORMAL_V, travel(k as f32, 0.0));
        assert!((v - 0.5 * k as f32).abs() <= 0.01 * 5.0, "{k}: {v}");
    }
    // AC coupling: DC goes, 100 Hz passes.
    let mut ac = AcCouple::new(5.0, 48_000.0);
    let tail: f32 = (0..48_000).map(|_| ac.step(3.0)).last().unwrap();
    assert!(tail.abs() < 1e-3, "{tail}");
    let mut ac = AcCouple::new(5.0, 48_000.0);
    let y: Vec<f32> = (0..48_000)
        .map(|i| ac.step((2.0 * std::f32::consts::PI * 100.0 * i as f32 / 48_000.0).sin()))
        .collect();
    let pk = y[24_000..].iter().fold(0.0f32, |m, v| m.max(v.abs()));
    assert!((pk - 1.0).abs() < 0.01, "{pk}");
}
