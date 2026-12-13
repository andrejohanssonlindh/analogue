//! W2.2: dsp::ringmod, dsp::tilt and dsp::softmix at the values of D-116 rows 7–9.
use dsp::ringmod::RingMod;
use dsp::softmix::SoftMix;
use dsp::tilt::TiltNoise;
use std::f64::consts::TAU;

#[path = "fft.rs"]
mod fft;

const FS: f32 = 48_000.0;
/// D-116 row 7.
const RING: RingMod = RingMod::new(5.0, 4.8, 5.0);
/// D-116 row 9.
const MIX: SoftMix = SoftMix::new(4.0, 5.0, 6.0, 4.8, 5.0);

/// Amplitude of the component at `hz` in `x` (whole periods assumed, 1 s at FS).
fn amp(x: &[f32], hz: f64) -> f64 {
    let (mut c, mut s) = (0.0f64, 0.0f64);
    for (i, &v) in x.iter().enumerate() {
        let w = TAU * hz * i as f64 / f64::from(FS);
        c += f64::from(v) * w.cos();
        s += f64::from(v) * w.sin();
    }
    2.0 * (c * c + s * s).sqrt() / x.len() as f64
}

fn sine(hz: f64, v: f32) -> Vec<f32> {
    (0..FS as usize)
        .map(|i| v * (TAU * hz * i as f64 / f64::from(FS)).sin() as f32)
        .collect()
}

fn db(x: f64) -> f64 {
    20.0 * x.log10()
}

#[test]
fn ring_gives_sum_and_difference_and_suppresses_the_carriers() {
    let (a, b) = (sine(440.0, 5.0), sine(1000.0, 5.0));
    let y: Vec<f32> = a
        .iter()
        .zip(&b)
        .map(|(&a, &b)| RING.process(a, b))
        .collect();
    let side = amp(&y, 560.0).min(amp(&y, 1440.0));
    assert!((side - 2.5).abs() < 0.1, "sidebands {side:.3} V");
    for c in [440.0, 1000.0] {
        let r = db(amp(&y, c) / side);
        assert!(r < -40.0, "carrier {c}: {r:.1} dB");
    }
    assert!(y.iter().all(|v| v.abs() <= 5.0));
}

/// Welch PSD (Hann, 8192, half overlap) of `x`; the slope in dB/oct of a least-squares
/// line through third-octave band levels from 50 Hz to 10 kHz.
fn slope(x: &[f32]) -> f64 {
    const L: usize = 8192;
    let w: Vec<f64> = (0..L)
        .map(|i| 0.5 - 0.5 * (TAU * i as f64 / L as f64).cos())
        .collect();
    let mut psd = vec![0.0f64; L / 2];
    let mut n = 0;
    let mut i = 0;
    while i + L <= x.len() {
        let mut re: Vec<f64> = (0..L).map(|k| f64::from(x[i + k]) * w[k]).collect();
        let mut im = vec![0.0; L];
        fft::fft(&mut re, &mut im);
        for k in 0..L / 2 {
            psd[k] += re[k] * re[k] + im[k] * im[k];
        }
        n += 1;
        i += L / 2;
    }
    let hz = |k: usize| k as f64 * f64::from(FS) / L as f64;
    let (mut xs, mut ys) = (Vec::new(), Vec::new());
    let mut f = 50.0f64;
    while f * 2f64.powf(1.0 / 6.0) <= 10_000.0 {
        let (lo, hi) = (f / 2f64.powf(1.0 / 6.0), f * 2f64.powf(1.0 / 6.0));
        let band: Vec<f64> = (1..L / 2)
            .filter(|&k| hz(k) >= lo && hz(k) < hi)
            .map(|k| psd[k] / n as f64)
            .collect();
        xs.push(f.log2());
        ys.push(10.0 * (band.iter().sum::<f64>() / band.len() as f64).log10());
        f *= 2f64.powf(1.0 / 3.0);
    }
    let m = xs.len() as f64;
    let (mx, my) = (xs.iter().sum::<f64>() / m, ys.iter().sum::<f64>() / m);
    let sxy: f64 = xs.iter().zip(&ys).map(|(x, y)| (x - mx) * (y - my)).sum();
    let sxx: f64 = xs.iter().map(|x| (x - mx) * (x - mx)).sum();
    sxy / sxx
}

#[test]
fn noise_tone_slopes_at_the_ends_and_noon() {
    for tilt in [-6.0f32, -3.0, 0.0, 1.5, 3.0] {
        let mut n = TiltNoise::new(11, FS, 2.5);
        n.set_tilt(tilt);
        let x: Vec<f32> = (0..20 * FS as usize).map(|_| n.process()).collect();
        let s = slope(&x);
        println!("tilt {tilt:+}: slope {s:+.2} dB/oct");
        assert!((s - f64::from(tilt)).abs() <= 0.5, "tilt {tilt}: {s:.2}");
    }
}

#[test]
fn noise_level_is_2_5_v_rms_at_every_tilt() {
    // A red spectrum keeps its power near its 5 Hz corner, so one short run is a noisy
    // estimate: the mean power of 5 seeds × 40 s.
    for tilt in [-6.0f32, 0.0, 3.0] {
        let mut p = 0.0f64;
        let len = 40 * FS as usize;
        for seed in 1..=5 {
            let mut n = TiltNoise::new(seed, FS, 2.5);
            n.set_tilt(tilt);
            p += (0..len)
                .map(|_| f64::from(n.process()).powi(2))
                .sum::<f64>()
                / len as f64;
        }
        let rms = (p / 5.0).sqrt();
        println!("tilt {tilt:+}: {rms:.3} V RMS");
        assert!(
            (rms / 2.5 - 1.0).abs() < 0.03,
            "tilt {tilt}: {rms:.3} V RMS"
        );
    }
}

#[test]
fn a_five_volt_sine_passes_at_noon_and_distorts_above() {
    assert_eq!(MIX.gain(5.0), 1.0);
    assert_eq!(MIX.gain(0.0), 0.0);
    assert!((MIX.gain(10.0) - 4.0).abs() < 1e-6);
    // D-116 row 9 as amended in W1.3: a square law over the whole knob, 4·(k/10)².
    assert!((MIX.gain(2.5) - 0.25).abs() < 1e-6);
    assert!((MIX.gain(7.5) - 2.25).abs() < 1e-6);
    let x = sine(100.0, 5.0);
    let thd = |knob: f32| {
        let g = MIX.gain(knob);
        let y: Vec<f32> = x
            .iter()
            .map(|&v| MIX.mix([v, 0.0, 0.0, 0.0], [g, 1.0, 1.0, 1.0]))
            .collect();
        let a1 = amp(&y, 100.0);
        let h: f64 = (2..20)
            .map(|k| amp(&y, 100.0 * f64::from(k)).powi(2))
            .sum::<f64>()
            .sqrt();
        (a1, h / a1, y.iter().fold(0.0f32, |m, v| m.max(v.abs())))
    };
    let (a1, t, _) = thd(5.0);
    assert!(db(a1 / 5.0).abs() < 0.1, "noon gain {:.3} dB", db(a1 / 5.0));
    assert!(t < 0.01, "noon THD {:.3} %", 100.0 * t);
    let mut last = t;
    for k in 1..=10 {
        let knob = 5.0 + 0.5 * k as f32;
        let (_, t, peak) = thd(knob);
        assert!(
            t > last,
            "THD at {knob}: {:.2} % after {:.2} %",
            100.0 * t,
            100.0 * last
        );
        assert!(peak <= 5.0, "bounded: {peak}");
        last = t;
    }
}

#[test]
fn the_mix_never_exceeds_its_limit() {
    let mut r = dsp::rng::Rng::stream(5, 5);
    for _ in 0..200_000 {
        let x = [0; 4].map(|_| r.next_f32() * 20.0 - 10.0);
        let g = [0; 4].map(|_| MIX.gain(r.next_f32() * 10.0));
        let y = MIX.mix(x, g);
        assert!(y.abs() <= 5.0, "{y}");
    }
}
