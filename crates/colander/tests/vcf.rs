//! C2.5: mixer and filter against SPEC §1 (Mixer, Filter) and D-112 rows 11–14.
use colander::vcf::{OSC_POINT, Vcf, cutoff_hz, mix};
use dsp::oversample::{Factor, Oversampler};

#[path = "fft.rs"]
mod fft;

const FS: f32 = 192_000.0;

fn rms(x: &[f32]) -> f64 {
    (x.iter().map(|v| f64::from(*v).powi(2)).sum::<f64>() / x.len() as f64).sqrt()
}

/// Steady-state gain of a small sine through the filter at `fc`, dB.
fn gain_db(fc: f32, f: f32) -> f64 {
    let mut v = Vcf::new(FS);
    let a = 0.05f32;
    let n = (FS * 0.5) as usize;
    let mut out = Vec::with_capacity(n);
    for i in 0..n {
        let x = a * (2.0 * std::f32::consts::PI * f * i as f32 / FS).sin();
        out.push(v.process(x, fc, 0.0));
    }
    let tail = &out[n / 2..];
    20.0 * (rms(tail) / (f64::from(a) / 2f64.sqrt())).log10()
}

#[test]
fn the_ladder_falls_at_24_db_per_octave() {
    let fc = 500.0;
    let slope = gain_db(fc, 4.0 * fc) - gain_db(fc, 8.0 * fc);
    eprintln!("slope {slope:.2} dB/oct");
    assert!((slope - 24.0).abs() <= 1.5, "{slope} dB/oct");
    assert!(gain_db(fc, 30.0).abs() < 0.2, "pass band");
}

/// Self-oscillation after an impulse, decimated to 48 kHz, after `settle` s.
fn oscillate(fc: f32, r: f32, input_v: f32, settle: f32, n: usize) -> Vec<f32> {
    let mut v = Vcf::new(FS);
    let mut down = Oversampler::new(Factor::X4);
    let skip = (settle * 48_000.0) as usize;
    let (mut out, mut buf, mut o, mut t) =
        (Vec::with_capacity(n), [0.0f32; 4], [0.0f32; 1], 0usize);
    let f = cutoff_hz(fc, 0.0, 0.0, input_v);
    while out.len() < n {
        for b in buf.iter_mut() {
            *b = v.process(if t == 0 { 1.0 } else { 0.0 }, f, r);
            t += 1;
        }
        down.downsample(&buf, &mut o);
        if t / 4 > skip {
            out.push(o[0]);
        }
    }
    out
}

fn zc_hz(x: &[f32]) -> f64 {
    let mut c = Vec::new();
    for i in 1..x.len() {
        if x[i - 1] < 0.0 && x[i] >= 0.0 {
            c.push(i as f64 - 1.0 + f64::from(-x[i - 1] / (x[i] - x[i - 1])));
        }
    }
    (c.len() - 1) as f64 * 48_000.0 / (c[c.len() - 1] - c[0])
}

#[test]
fn self_oscillation_from_0_7_is_a_sine_at_the_cutoff() {
    assert_eq!(OSC_POINT, 0.7);
    let below = oscillate(1000.0, OSC_POINT - 0.03, 0.0, 1.0, 4800);
    assert!(
        rms(&below) < 1e-4,
        "rings on below the point: {}",
        rms(&below)
    );
    for r in [OSC_POINT + 0.02, 0.85, 1.0] {
        let x = oscillate(1000.0, r, 0.0, 1.0, 16_384);
        assert!(rms(&x) > 0.1, "r {r}: rms {}", rms(&x));
        let hz = zc_hz(&x);
        assert!((hz / 1000.0 - 1.0).abs() < 0.03, "r {r}: {hz} Hz");
        let p = fft::power(&x);
        let bin = |f: f64| (f * 16_384.0 / 48_000.0).round() as usize;
        let band = |f: f64| -> f64 {
            let b = bin(f);
            p[b.saturating_sub(4)..(b + 5).min(p.len())].iter().sum()
        };
        let harm: f64 = (2..=6).map(|h| band(hz * f64::from(h))).sum();
        let thd = (harm / band(hz)).sqrt();
        eprintln!(
            "r {r}: {hz:.1} Hz, rms {:.2} V, THD {:.2} %",
            rms(&x),
            100.0 * thd
        );
        assert!(thd < 0.03, "r {r}: THD {:.2} %", 100.0 * thd);
    }
}

#[test]
fn the_cutoff_input_is_one_volt_per_octave() {
    // The law, and on the oscillating filter.
    assert!((cutoff_hz(1000.0, 0.0, 0.0, 1.0) / 2000.0 - 1.0).abs() < 1e-5);
    assert!((cutoff_hz(1000.0, 0.0, 0.0, -2.0) / 250.0 - 1.0).abs() < 1e-5);
    let base = zc_hz(&oscillate(500.0, 0.9, 0.0, 0.5, 16_384));
    for v in [1.0f32, 2.0, -1.0] {
        let f = zc_hz(&oscillate(500.0, 0.9, v, 0.5, 16_384));
        let ratio = f / base / 2f64.powf(f64::from(v));
        eprintln!(
            "{v:+} V: {f:.1} Hz (ratio error {:+.2} %)",
            100.0 * (ratio - 1.0)
        );
        assert!((ratio - 1.0).abs() < 0.02, "{v} V: {f} vs {base}");
    }
    // ±5 V jack range (SPEC §3).
    assert_eq!(
        cutoff_hz(1000.0, 0.0, 0.0, 9.0),
        cutoff_hz(1000.0, 0.0, 0.0, 5.0)
    );
}

#[test]
fn the_eg_amount_is_bipolar_up_to_8_octaves() {
    // The 8 V EG at full amount: ±8 octaves; centre none; half the EG half the span.
    assert!((cutoff_hz(100.0, 8.0, 8.0, 0.0) / 25_600.0 - 1.0).abs() < 1e-5);
    assert!((cutoff_hz(10_000.0, 8.0, -8.0, 0.0) / (10_000.0 / 256.0) - 1.0).abs() < 1e-5);
    assert_eq!(cutoff_hz(1000.0, 8.0, 0.0, 0.0), 1000.0);
    assert!((cutoff_hz(1000.0, 4.0, 2.0, 0.0) / 2000.0 - 1.0).abs() < 1e-5);
}

#[test]
fn the_mixer_is_linear_when_moderate_and_saturates_near_full() {
    let src = [5.0, 0.0, 0.0, 0.0, 0.0, 0.0];
    // Small signals pass linearly; one source at half level loses under 3 %.
    let y = mix(src, [0.02, 0.0, 0.0, 0.0, 0.0, 0.0]);
    assert!((y / 0.1 - 1.0).abs() < 1e-3, "{y}");
    let y = mix(src, [0.5, 0.0, 0.0, 0.0, 0.0, 0.0]);
    assert!((y / 2.5 - 1.0).abs() < 0.03, "{y}");
    // All six at full: bounded by the 9 V limit and well short of the 30 V sum.
    let y = mix([5.0; 6], [1.0; 6]);
    assert!(y < 9.0 && y > 8.5, "{y}");
    // Zero levels: silence.
    assert_eq!(mix([5.0; 6], [0.0; 6]), 0.0);
}

#[test]
fn four_hundred_random_settings_stay_bounded() {
    let mut s = 0x2545_f491_u32;
    let mut rnd = move || {
        s ^= s << 13;
        s ^= s >> 17;
        s ^= s << 5;
        s as f32 / u32::MAX as f32
    };
    for case in 0..400 {
        let mut v = Vcf::new(FS);
        let levels = [rnd(), rnd(), rnd(), rnd(), rnd(), rnd()];
        let fc = 20.0 * 1000f32.powf(rnd());
        let r = rnd();
        let amt = 16.0 * rnd() - 8.0;
        let jack = 10.0 * rnd() - 5.0;
        let freqs = [
            55.0 + 2000.0 * rnd(),
            30.0 * rnd() + 5.0,
            300.0 * rnd() + 20.0,
        ];
        let mut peak = 0.0f32;
        for i in 0..(FS as usize / 20) {
            let t = i as f32 / FS;
            let sq = |f: f32| if (t * f).fract() < 0.5 { 5.0 } else { -5.0 };
            let saw = |f: f32| 10.0 * (t * f).fract() - 5.0;
            let src = [
                saw(freqs[0]),
                sq(freqs[1]),
                saw(freqs[2]),
                sq(freqs[0] * 1.01),
                saw(freqs[1]),
                sq(freqs[2]),
            ];
            let eg = 8.0 * (-t * 20.0).exp();
            let y = v.process(mix(src, levels), cutoff_hz(fc, eg, amt, jack), r);
            assert!(y.is_finite(), "case {case}");
            peak = peak.max(y.abs());
        }
        assert!(peak < 25.0, "case {case}: peak {peak}");
    }
}
