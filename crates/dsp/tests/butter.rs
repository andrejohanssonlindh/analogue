//! dsp::butter: the Butterworth magnitude |H|² = 1 / (1 + (f/fc)^(4S)), measured.
use dsp::butter::ButterLp;

fn gain_db(fs: f32, fc: f32, f: f32) -> f64 {
    let mut lp = ButterLp::<4>::new(fs, fc);
    let n = (fs * 0.5) as usize;
    let w = 2.0 * std::f64::consts::PI * f64::from(f) / f64::from(fs);
    let (mut si, mut so) = (0.0f64, 0.0f64);
    for i in 0..n {
        let x = (w * i as f64).sin() as f32;
        let y = lp.process(x);
        if i > n / 2 {
            si += f64::from(x).powi(2);
            so += f64::from(y).powi(2);
        }
    }
    10.0 * (so / si).log10()
}

#[test]
fn eighth_order_butterworth_magnitude() {
    for fs in [100_001.0f32, 192_000.0, 384_000.0] {
        let fc = 24_000.0f32;
        for f in [100.0f32, 10_000.0, 20_000.0, 24_000.0, 30_000.0, 40_000.0] {
            // The bilinear transform's warp: analog f' = fs/π · tan(π f/fs), same for fc.
            let warp = |x: f32| (std::f64::consts::PI * f64::from(x) / f64::from(fs)).tan();
            let want = -10.0 * (1.0 + (warp(f) / warp(fc)).powi(16)).log10();
            let got = gain_db(fs, fc, f);
            assert!(
                (got - want).abs() < 0.1,
                "{fs} Hz, {f} Hz: {got:.2} vs {want:.2} dB"
            );
        }
    }
}

#[test]
fn dc_is_unity_and_impulse_settles() {
    let mut lp = ButterLp::<4>::new(96_000.0, 20_000.0);
    let mut y = 0.0;
    for _ in 0..10_000 {
        y = lp.process(1.0);
    }
    assert!((y - 1.0).abs() < 1e-5, "{y}");
    lp.reset();
    let tail: f32 = (0..10_000)
        .map(|i| lp.process(if i == 0 { 1.0 } else { 0.0 }))
        .skip(5_000)
        .map(f32::abs)
        .sum();
    assert!(tail < 1e-6, "{tail}");
}
