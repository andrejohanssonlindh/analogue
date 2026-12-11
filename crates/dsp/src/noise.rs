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
//! Both are unit-RMS white noise before the filter; levels are set where they are used
//! (mixer P7.1, wheel-mod P8.2). One-poles are TPT with prewarped corners.

use crate::rng::WhiteNoise;

/// C458 · (R4131 + R4152): audio noise high-pass corner, Hz.
pub const AUDIO_HP_HZ: f32 = 1.0 / (2.0 * core::f32::consts::PI * 210.0e3 * 0.1e-6);
/// R393 · C372: wheel-mod noise low-pass corner, Hz.
pub const WHEEL_LP_HZ: f32 = 1.0 / (2.0 * core::f32::consts::PI * 100.0e3 * 0.01e-6);
/// Inverting gain of the wheel-mod noise stage, R393 / R395.
pub const WHEEL_GAIN: f32 = -100.0 / 47.0;

/// sqrt(3): uniform [-1, 1) scaled to unit RMS.
const UNIT_RMS: f32 = 1.732_050_8;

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

/// Common audio noise: white with the 7.58 Hz coupling high-pass, unit RMS before it.
#[derive(Clone, Debug)]
pub struct AudioNoise {
    src: WhiteNoise,
    hp: OnePole,
}

impl AudioNoise {
    pub fn new(seed: u64, sample_rate: f32) -> Self {
        Self {
            src: WhiteNoise::new(seed),
            hp: OnePole::new(AUDIO_HP_HZ, sample_rate),
        }
    }

    #[inline]
    pub fn process(&mut self) -> f32 {
        let x = UNIT_RMS * self.src.uniform();
        x - self.hp.lp(x)
    }
}

/// Wheel-mod noise: white through the 159 Hz low-pass and the inverting gain.
#[derive(Clone, Debug)]
pub struct WheelNoise {
    src: WhiteNoise,
    lp: OnePole,
}

impl WheelNoise {
    pub fn new(seed: u64, sample_rate: f32) -> Self {
        Self {
            src: WhiteNoise::new(seed),
            lp: OnePole::new(WHEEL_LP_HZ, sample_rate),
        }
    }

    #[inline]
    pub fn process(&mut self) -> f32 {
        WHEEL_GAIN * self.lp.lp(UNIT_RMS * self.src.uniform())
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
