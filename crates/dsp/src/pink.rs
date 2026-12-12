//! Pink noise (−3 dB/octave), and a white/pink noise source (Kettle K2.2, D-061).
//!
//! White noise through Paul Kellet's "refined" filter: five one-poles plus a direct
//! term and two high-frequency correction terms. The one-pole corners are kept in hertz
//! (the published poles at 44.1 kHz: 8.0, 47.1, 221, 1004 and 4194 Hz), so the slope
//! stays the same at any sample rate. The output is scaled to the same power between
//! 20 Hz and 20 kHz as the white source, so switching colour does not jump in loudness
//! more than the colour itself does. Both colours use the PSD convention of `noise`:
//! unit RMS per sample at 48 kHz.

use crate::rng::WhiteNoise;

/// Kellet's poles at 44.1 kHz and the gains of the refined filter.
const KELLET_FS: f64 = 44_100.0;
const POLES: [f64; 5] = [0.99886, 0.99332, 0.96900, 0.86650, 0.55000];
const GAINS: [f64; 5] = [
    0.055_517_9,
    0.075_075_9,
    0.153_852,
    0.310_485_6,
    0.532_952_2,
];
const NYQ_POLE: f32 = -0.7616;
const NYQ_GAIN: f32 = -0.016_898;
const DIRECT: f32 = 0.5362;
const DELAYED: f32 = 0.115_926;

/// Uniform [-1, 1) noise scaled to unit RMS at 48 kHz, constant PSD at other rates.
fn white_amp(fs: f32) -> f32 {
    libm::sqrtf(3.0) * libm::sqrtf(fs / 48_000.0)
}

/// The pink filter (no noise source): linear, so it can be measured exactly.
#[derive(Clone, Debug)]
pub struct PinkFilter {
    p: [f32; 5],
    g: [f32; 5],
    s: [f32; 5],
    nyq: f32,
    delayed: f32,
    scale: f32,
}

impl PinkFilter {
    pub fn new(sample_rate: f32) -> Self {
        let fs = f64::from(sample_rate);
        let mut p = [0.0f32; 5];
        let mut g = [0.0f32; 5];
        for k in 0..5 {
            // Same corner in hertz; gain scaled to keep the pole's DC gain g / (1 - p).
            let pk = libm::pow(POLES[k], KELLET_FS / fs);
            p[k] = pk as f32;
            g[k] = (GAINS[k] * (1.0 - pk) / (1.0 - POLES[k])) as f32;
        }
        let mut f = Self {
            p,
            g,
            s: [0.0; 5],
            nyq: 0.0,
            delayed: 0.0,
            scale: 1.0,
        };
        // Equal power to white between 20 Hz and 20 kHz (init only, not in process()).
        let n = 2000;
        let mean: f64 = (0..n)
            .map(|i| {
                let hz = 20.0 + (20_000.0 - 20.0) * (f64::from(i) + 0.5) / f64::from(n);
                f.response_db(hz.min(0.49 * fs), sample_rate)
            })
            .map(|db| libm::pow(10.0, db / 10.0))
            .sum::<f64>()
            / f64::from(n);
        f.scale = (1.0 / libm::sqrt(mean)) as f32;
        f
    }

    /// Magnitude response at `hz`, dB (including the output scale).
    pub fn response_db(&self, hz: f64, sample_rate: f32) -> f64 {
        let w = 2.0 * core::f64::consts::PI * hz / f64::from(sample_rate);
        let z1 = (libm::cos(w), -libm::sin(w)); // z^-1
        let mut re = f64::from(DIRECT) + f64::from(DELAYED) * z1.0;
        let mut im = f64::from(DELAYED) * z1.1;
        let mut add_pole = |g: f64, p: f64| {
            // g / (1 - p z^-1)
            let (dr, di) = (1.0 - p * z1.0, -p * z1.1);
            let d2 = dr * dr + di * di;
            re += g * dr / d2;
            im -= g * di / d2;
        };
        for k in 0..5 {
            add_pole(f64::from(self.g[k]), f64::from(self.p[k]));
        }
        add_pole(f64::from(NYQ_GAIN), f64::from(NYQ_POLE));
        let s = f64::from(self.scale);
        10.0 * libm::log10((re * re + im * im) * s * s)
    }

    #[inline]
    pub fn process(&mut self, white: f32) -> f32 {
        let mut y = DIRECT * white + self.delayed;
        for k in 0..5 {
            self.s[k] = self.p[k] * self.s[k] + self.g[k] * white;
            y += self.s[k];
        }
        self.nyq = NYQ_POLE * self.nyq + NYQ_GAIN * white;
        self.delayed = DELAYED * white;
        (y + self.nyq) * self.scale
    }
}

/// Seeded white or pink noise, PSD convention of `noise`.
#[derive(Clone, Debug)]
pub struct ColourNoise {
    src: WhiteNoise,
    amp: f32,
    pink: PinkFilter,
}

impl ColourNoise {
    pub fn new(seed: u64, sample_rate: f32) -> Self {
        Self {
            src: WhiteNoise::new(seed),
            amp: white_amp(sample_rate),
            pink: PinkFilter::new(sample_rate),
        }
    }

    /// One sample, white or pink. The pink filter runs either way, so switching colour
    /// does not restart it.
    #[inline]
    pub fn process(&mut self, pink: bool) -> f32 {
        let w = self.amp * self.src.uniform();
        let p = self.pink.process(w);
        if pink { p } else { w }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Least-squares slope of the response in dB per octave over 50 Hz..10 kHz.
    fn slope_db_per_oct(fs: f32) -> (f64, f64) {
        let f = PinkFilter::new(fs);
        let pts: Vec<(f64, f64)> = (0..=60)
            .map(|i| {
                let hz = 50.0 * libm::pow(200.0, f64::from(i) / 60.0);
                (libm::log2(hz), f.response_db(hz, fs))
            })
            .collect();
        let n = pts.len() as f64;
        let (mx, my) = (
            pts.iter().map(|p| p.0).sum::<f64>() / n,
            pts.iter().map(|p| p.1).sum::<f64>() / n,
        );
        let sxy: f64 = pts.iter().map(|p| (p.0 - mx) * (p.1 - my)).sum();
        let sxx: f64 = pts.iter().map(|p| (p.0 - mx) * (p.0 - mx)).sum();
        let slope = sxy / sxx;
        let worst = pts
            .iter()
            .map(|p| (p.1 - (my + slope * (p.0 - mx))).abs())
            .fold(0.0, f64::max);
        (slope, worst)
    }

    #[test]
    fn pink_slope_is_minus_three_db_per_octave() {
        for fs in [44_100.0, 48_000.0, 96_000.0, 192_000.0] {
            let (slope, worst) = slope_db_per_oct(fs);
            assert!((slope + 3.0).abs() <= 0.5, "{fs}: slope {slope}");
            assert!(worst < 1.0, "{fs}: ripple {worst} dB");
        }
    }

    #[test]
    fn filter_response_matches_its_output() {
        // A 1 kHz sine through the filter has the gain response_db says.
        let fs = 48_000.0f32;
        let mut f = PinkFilter::new(fs);
        let (mut num, mut den) = (0.0f64, 0.0f64);
        for i in 0..96_000 {
            let x = libm::sinf(2.0 * core::f32::consts::PI * 1000.0 * i as f32 / fs);
            let y = f.process(x);
            if i >= 48_000 {
                num += f64::from(y * y);
                den += f64::from(x * x);
            }
        }
        let got = 10.0 * libm::log10(num / den);
        let want = PinkFilter::new(fs).response_db(1000.0, fs);
        assert!((got - want).abs() < 0.05, "{got} vs {want}");
    }

    #[test]
    fn seeded_and_white_is_unit_rms_at_48k() {
        let (mut a, mut b) = (ColourNoise::new(9, 48_000.0), ColourNoise::new(9, 48_000.0));
        let mut sum = 0.0f64;
        for _ in 0..48_000 {
            let x = a.process(false);
            assert_eq!(x, b.process(false));
            sum += f64::from(x * x);
        }
        let rms = (sum / 48_000.0).sqrt();
        assert!((rms - 1.0).abs() < 0.02, "{rms}");
    }
}
