//! Noise sources (P7.2) per the schematics, as seeded white noise (the 5837 noise IC's
//! sequence length and clock are UNVERIFIED, D-008).
//!
//! - [`AudioNoise`]: the common audio noise [SD430]. U427 (5837) → C458 0.1 µF (changed
//!   from 2.2 µF, revision block) → R4131 200 kΩ into R4152 10 kΩ at the NOISE VCA input:
//!   a one-pole high-pass at 1 / (2π · 210 kΩ · 0.1 µF) = 7.58 Hz, then the NOISE VCA and
//!   a buffer to all five filters (fully correlated). Flat above that: white [S3 2-6].
//! - [`WheelNoise`]: the wheel-mod "pink" noise [SD354]. U375 (5837) → R395 47 kΩ into an
//!   inverting LM348 with R393 100 kΩ ∥ C372 0.01 µF: a one-pole low-pass at
//!   1 / (2π · 100 kΩ · 0.01 µF) = 159.2 Hz, gain −100/47. DC-coupled; R394 300 kΩ from
//!   +15 V offsets the chip's DC level, so the model is zero-mean.
//!
//! Both start from white noise with the power spectral density of unit-RMS white noise at
//! `REF_FS` (48 kHz), whatever the sample rate, so levels in a given band do not change
//! between 44.1, 48 and 96 kHz: per sample the RMS is sqrt(fs / 48 kHz). Levels are set
//! where they are used (mixer P7.1, wheel-mod P8.2). One-poles are TPT with prewarped
//! corners.

use crate::rng::WhiteNoise;

/// C458 · (R4131 + R4152): audio noise high-pass corner, Hz.
pub const AUDIO_HP_HZ: f32 = 1.0 / (2.0 * core::f32::consts::PI * 210.0e3 * 0.1e-6);
/// R393 · C372: wheel-mod noise low-pass corner, Hz.
pub const WHEEL_LP_HZ: f32 = 1.0 / (2.0 * core::f32::consts::PI * 100.0e3 * 0.01e-6);
/// Inverting gain of the wheel-mod noise stage, R393 / R395.
pub const WHEEL_GAIN: f32 = -100.0 / 47.0;

/// sqrt(3): uniform [-1, 1) scaled to unit RMS.
const UNIT_RMS: f32 = 1.732_050_8;
/// Sample rate at which the white source is unit RMS per sample.
pub const REF_FS: f32 = 48_000.0;

/// Uniform-noise scale for a constant PSD across sample rates.
fn white_amp(fs: f32) -> f32 {
    UNIT_RMS * libm::sqrtf(fs / REF_FS)
}

/// RMS of [`WheelNoise`] (any sample rate): the bilinear one-pole's noise gain at
/// `REF_FS`, sum h² = b²·2/(1 − a), times the stage gain.
pub fn wheel_rms() -> f32 {
    let g = libm::tanf(core::f32::consts::PI * WHEEL_LP_HZ / REF_FS);
    let (a, b) = ((1.0 - g) / (1.0 + g), g / (1.0 + g));
    libm::fabsf(WHEEL_GAIN) * b * libm::sqrtf(2.0 / (1.0 - a))
}

/// One-pole TPT low-pass state.
#[derive(Clone, Debug)]
struct OnePole {
    g: f32,
    s: f32,
}

impl OnePole {
    fn new(fc: f32, fs: f32) -> Self {
        let g = libm::tanf(core::f32::consts::PI * (fc / fs).min(0.49));
        Self {
            g: g / (1.0 + g),
            s: 0.0,
        }
    }

    /// Returns the low-pass output.
    #[inline]
    fn lp(&mut self, x: f32) -> f32 {
        let v = (x - self.s) * self.g;
        let y = v + self.s;
        self.s = y + v;
        y
    }
}

/// Common audio noise: white with the 7.58 Hz coupling high-pass; before it, unit RMS at
/// 48 kHz (constant PSD at any rate).
#[derive(Clone, Debug)]
pub struct AudioNoise {
    src: WhiteNoise,
    hp: OnePole,
    amp: f32,
}

impl AudioNoise {
    pub fn new(seed: u64, sample_rate: f32) -> Self {
        Self {
            src: WhiteNoise::new(seed),
            hp: OnePole::new(AUDIO_HP_HZ, sample_rate),
            amp: white_amp(sample_rate),
        }
    }

    #[inline]
    pub fn process(&mut self) -> f32 {
        let x = self.amp * self.src.uniform();
        x - self.hp.lp(x)
    }
}

/// Wheel-mod noise: white through the 159 Hz low-pass and the inverting gain.
#[derive(Clone, Debug)]
pub struct WheelNoise {
    src: WhiteNoise,
    lp: OnePole,
    amp: f32,
}

impl WheelNoise {
    pub fn new(seed: u64, sample_rate: f32) -> Self {
        Self {
            src: WhiteNoise::new(seed),
            lp: OnePole::new(WHEEL_LP_HZ, sample_rate),
            amp: white_amp(sample_rate),
        }
    }

    #[inline]
    pub fn process(&mut self) -> f32 {
        WHEEL_GAIN * self.lp.lp(self.amp * self.src.uniform())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn corners_from_component_values() {
        assert!((AUDIO_HP_HZ - 7.579).abs() < 0.01, "{AUDIO_HP_HZ}");
        assert!((WHEEL_LP_HZ - 159.15).abs() < 0.05, "{WHEEL_LP_HZ}");
    }

    /// Constant PSD across sample rates: the wheel noise (band-limited to 159 Hz) has the
    /// same RMS at 44.1, 48 and 96 kHz, equal to `wheel_rms()`.
    #[test]
    fn level_independent_of_sample_rate() {
        for fs in [44_100.0f32, 48_000.0, 96_000.0] {
            let mut w = WheelNoise::new(7, fs);
            let n = (60.0 * fs) as usize;
            let sq: f64 = (0..n).map(|_| f64::from(w.process()).powi(2)).sum();
            let rms = (sq / n as f64).sqrt() as f32;
            assert!(
                (rms / wheel_rms() - 1.0).abs() < 0.02,
                "{fs} {rms} {}",
                wheel_rms()
            );
        }
        assert!((wheel_rms() - 0.2161).abs() < 2e-3, "{}", wheel_rms());
    }

    /// Audio noise: band power 100 Hz-2 kHz equal at 44.1, 48 and 96 kHz (P7.2a). The
    /// band filter is four one-pole low-passes at 2 kHz (−86 dB by 24 kHz, so the rates'
    /// different upper bands do not count) minus a 100 Hz low-pass: effectively the same
    /// analysis filter at every rate, so only the source's PSD can differ.
    #[test]
    fn audio_noise_band_level_independent_of_sample_rate() {
        let band = |fs: f32| {
            let mut a = AudioNoise::new(11, fs);
            let mut hi = [
                OnePole::new(2_000.0, fs),
                OnePole::new(2_000.0, fs),
                OnePole::new(2_000.0, fs),
                OnePole::new(2_000.0, fs),
            ];
            let mut lo = OnePole::new(100.0, fs);
            let n = (30.0 * fs) as usize;
            let mut sq = 0.0f64;
            for _ in 0..n {
                let x = a.process();
                let y = hi.iter_mut().fold(x, |v, f| f.lp(v));
                let b = y - lo.lp(y);
                sq += f64::from(b) * f64::from(b);
            }
            sq / n as f64
        };
        let p48 = band(48_000.0);
        for fs in [44_100.0f32, 96_000.0] {
            let r = band(fs) / p48;
            assert!((r - 1.0).abs() < 0.02, "{fs} {r}");
        }
    }

    #[test]
    fn seeded_and_reproducible() {
        let mut a = AudioNoise::new(7, 48_000.0);
        let mut b = AudioNoise::new(7, 48_000.0);
        let mut c = AudioNoise::new(8, 48_000.0);
        let (mut same, mut diff) = (true, false);
        for _ in 0..1000 {
            let (x, y, z) = (a.process(), b.process(), c.process());
            same &= x == y;
            diff |= x != z;
        }
        assert!(same && diff);
    }
}
