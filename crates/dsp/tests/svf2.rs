//! W2.4: dsp::svf2 — 2-pole state-variable LP/BP with morph (D-116 rows 14–15).
use dsp::rng::Rng;
use dsp::svf2::{Q_MIN, Svf2, SvfOut};

#[path = "fft.rs"]
mod fft;

const FS: f32 = 96_000.0;
const N: usize = 1 << 17;
/// Q at the top of the RESONANCE knob (D-116 row 14).
const Q_MAX: f32 = 12.0;

/// Magnitude responses (LP, BP) from a small impulse, per FFT bin.
fn response(fc: f32, q: f32) -> (Vec<f64>, Vec<f64>) {
    let mut f = Svf2::new(FS);
    let amp = 1e-3f32;
    let mut lp = vec![0.0f32; N];
    let mut bp = vec![0.0f32; N];
    for i in 0..N {
        let o = f.process(if i == 0 { amp } else { 0.0 }, fc, q);
        lp[i] = o.lp / amp;
        bp[i] = o.bp / amp;
    }
    let mag = |x: &[f32]| {
        let mut re: Vec<f64> = x.iter().map(|&v| f64::from(v)).collect();
        let mut im = vec![0.0; N];
        fft::fft(&mut re, &mut im);
        re.iter()
            .zip(&im)
            .map(|(r, i)| (r * r + i * i).sqrt())
            .collect::<Vec<_>>()
    };
    (mag(&lp), mag(&bp))
}

fn bin(hz: f64) -> usize {
    (hz * N as f64 / f64::from(FS)).round() as usize
}

fn db(x: f64) -> f64 {
    20.0 * x.log10()
}

#[test]
fn low_pass_falls_12_db_and_band_pass_6_db_per_octave() {
    let (lp, _) = response(200.0, 0.707);
    let slope = db(lp[bin(2000.0)] / lp[bin(4000.0)]);
    assert!((slope - 12.0).abs() <= 1.0, "LP {slope:.2} dB/oct");
    let (_, bp) = response(500.0, 0.707);
    let above = db(bp[bin(4000.0)] / bp[bin(8000.0)]);
    let below = db(bp[bin(31.25)] / bp[bin(15.625)]);
    assert!(
        (above - 6.0).abs() <= 1.0 && (below - 6.0).abs() <= 1.0,
        "BP {above:.2} / {below:.2}"
    );
}

#[test]
fn low_pass_dc_gain_does_not_depend_on_q_and_band_pass_peaks_at_unity() {
    for q in [Q_MIN, 0.707, 2.0, 6.0, Q_MAX] {
        let (lp, bp) = response(1000.0, q);
        assert!(db(lp[1]).abs() < 0.5, "Q {q}: LP DC {:.3} dB", db(lp[1]));
        let peak = bp.iter().take(N / 2).cloned().fold(0.0, f64::max);
        assert!(db(peak).abs() < 0.1, "Q {q}: BP peak {:.3} dB", db(peak));
    }
}

#[test]
fn maximum_resonance_peaks_at_q_and_rings_down() {
    let (lp, _) = response(1000.0, Q_MAX);
    let peak = lp.iter().take(N / 2).cloned().fold(0.0, f64::max);
    assert!(
        (peak / f64::from(Q_MAX) - 1.0).abs() < 0.10,
        "peak {peak:.2}"
    );
    // The impulse response decays: no self-oscillation.
    let mut f = Svf2::new(FS);
    let mut tail = 0.0f32;
    let mut head = 0.0f32;
    for i in 0..(FS as usize) {
        let y = f
            .process(if i == 0 { 1.0 } else { 0.0 }, 1000.0, Q_MAX)
            .lp
            .abs();
        if i < 1000 {
            head = head.max(y);
        } else if i > FS as usize - 1000 {
            tail = tail.max(y);
        }
    }
    assert!(tail < 1e-6 * head, "tail {tail:e} vs head {head:e}");
}

#[test]
fn cutoff_ends_sit_at_20_hz_and_20_khz() {
    for fc in [20.0f32, 20_000.0] {
        let (lp, _) = response(fc, std::f32::consts::FRAC_1_SQRT_2);
        // The −3 dB point of the Butterworth low-pass is the cutoff.
        let k = (1..N / 2).find(|&k| db(lp[k]) < -3.0103).unwrap();
        let hz = k as f64 * f64::from(FS) / N as f64;
        assert!(
            (hz / f64::from(fc) - 1.0).abs() < 0.10,
            "{fc}: −3 dB at {hz:.1} Hz"
        );
    }
}

#[test]
fn morph_at_noon_is_the_mean_of_lp_and_bp() {
    let mut f = Svf2::new(FS);
    let mut rng = Rng::stream(7, 1);
    for _ in 0..10_000 {
        let o: SvfOut = f.process(rng.next_f32() * 10.0 - 5.0, 800.0, 3.0);
        assert_eq!(o.morph(0.0), o.lp);
        assert_eq!(o.morph(1.0), o.bp);
        assert!((o.morph(0.5) - 0.5 * (o.lp + o.bp)).abs() < 1e-5);
    }
}

#[test]
fn a_five_volt_signal_passes_the_low_pass_clean() {
    // A ±5 V, 50 Hz sine far below the cutoff: unity gain, no distortion from the
    // integrators' saturation (harmonics 2..10 below −80 dB).
    let mut f = Svf2::new(FS);
    let n = FS as usize; // 50 whole periods
    let y: Vec<f32> = (0..2 * n)
        .map(|i| {
            f.process(
                5.0 * (std::f32::consts::TAU * 50.0 * i as f32 / FS).sin(),
                10_000.0,
                0.707,
            )
            .lp
        })
        .skip(n)
        .collect();
    let amp = |h: f64| {
        let (mut c, mut s) = (0.0f64, 0.0f64);
        for (i, &v) in y.iter().enumerate() {
            let w = std::f64::consts::TAU * 50.0 * h * i as f64 / f64::from(FS);
            c += f64::from(v) * w.cos();
            s += f64::from(v) * w.sin();
        }
        2.0 * (c * c + s * s).sqrt() / n as f64
    };
    let a1 = amp(1.0);
    assert!((db(a1 / 5.0)).abs() < 0.01, "gain {:.4} dB", db(a1 / 5.0));
    for h in 2..=10 {
        let r = db(amp(f64::from(h)) / a1);
        assert!(r < -80.0, "harmonic {h}: {r:.1} dB");
    }
}

#[test]
fn stable_under_audio_rate_cutoff_and_resonance_modulation() {
    let mut rng = Rng::stream(2026, 24);
    for fs in [44_100.0f32, 96_000.0, 192_000.0] {
        let mut f = Svf2::new(fs);
        let mut peak = 0.0f32;
        for _ in 0..1_000_000 {
            let fc = 5.0 * 4000f32.powf(rng.next_f32());
            let q = Q_MIN + rng.next_f32() * (Q_MAX - Q_MIN);
            let x = rng.next_f32() * 20.0 - 10.0;
            let o = f.process(x, fc, q);
            assert!(o.lp.is_finite() && o.bp.is_finite());
            peak = peak.max(o.lp.abs()).max(o.bp.abs());
        }
        assert!(peak < 200.0, "{fs}: peak {peak}");
        println!("{fs}: peak {peak:.1} V");
    }
}
