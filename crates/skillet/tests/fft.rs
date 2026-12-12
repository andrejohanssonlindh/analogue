//! Spectrum helpers shared by the voice tests.
#![allow(dead_code)]

pub fn fft(re: &mut [f64], im: &mut [f64]) {
    let n = re.len();
    let mut j = 0;
    for i in 1..n {
        let mut bit = n >> 1;
        while j & bit != 0 {
            j ^= bit;
            bit >>= 1;
        }
        j |= bit;
        if i < j {
            re.swap(i, j);
            im.swap(i, j);
        }
    }
    let mut len = 2;
    while len <= n {
        let a = -2.0 * std::f64::consts::PI / len as f64;
        for s in (0..n).step_by(len) {
            for k in 0..len / 2 {
                let (wr, wi) = ((a * k as f64).cos(), (a * k as f64).sin());
                let (xr, xi) = (re[s + k + len / 2], im[s + k + len / 2]);
                let (tr, ti) = (xr * wr - xi * wi, xr * wi + xi * wr);
                re[s + k + len / 2] = re[s + k] - tr;
                im[s + k + len / 2] = im[s + k] - ti;
                re[s + k] += tr;
                im[s + k] += ti;
            }
        }
        len <<= 1;
    }
}

/// Hann-windowed power spectrum of `x` (length a power of two), bins 0..n/2.
pub fn power(x: &[f32]) -> Vec<f64> {
    let n = x.len();
    let mut re: Vec<f64> = x
        .iter()
        .enumerate()
        .map(|(i, v)| {
            f64::from(*v) * (0.5 - 0.5 * (2.0 * std::f64::consts::PI * i as f64 / n as f64).cos())
        })
        .collect();
    let mut im = vec![0.0; n];
    fft(&mut re, &mut im);
    (0..n / 2).map(|i| re[i] * re[i] + im[i] * im[i]).collect()
}

/// The largest component that is not within 3 bins of a harmonic of `bin`, up to
/// `top_hz` at 48 kHz, in dB against the fundamental. `x.len()` is a power of two.
pub fn worst_nonharmonic_db(x: &[f32], bin: usize, top_hz: f64) -> f64 {
    let p = power(x);
    let n = x.len();
    let near = |b: usize| {
        let h = (b as f64 / bin as f64).round();
        h >= 1.0 && (b as f64 - h * bin as f64).abs() <= 3.0
    };
    let top = (top_hz * n as f64 / 48_000.0) as usize;
    let worst = (4..top)
        .filter(|b| !near(*b))
        .map(|b| p[b])
        .fold(0.0, f64::max);
    10.0 * (worst / p[bin]).log10()
}

/// Mean level (dB, arbitrary reference) of third-octave bands around each centre,
/// averaged over 8192-point frames of `x` at `rate`.
pub fn band_levels_db(x: &[f32], rate: f64, centres: &[f64]) -> Vec<f64> {
    let n = 8192;
    let frames = x.len() / n;
    let mut acc = vec![0.0f64; n / 2];
    for f in 0..frames {
        let p = power(&x[f * n..(f + 1) * n]);
        for (a, v) in acc.iter_mut().zip(p) {
            *a += v;
        }
    }
    centres
        .iter()
        .map(|c| {
            let lo = (c / 2f64.powf(1.0 / 6.0) * n as f64 / rate) as usize;
            let hi = ((c * 2f64.powf(1.0 / 6.0) * n as f64 / rate) as usize).max(lo + 1);
            let mean = acc[lo..hi].iter().sum::<f64>() / (hi - lo) as f64;
            10.0 * mean.log10()
        })
        .collect()
}
