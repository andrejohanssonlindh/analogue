//! Noise with a variable spectral tilt: white noise through a chain of first-order
//! shelves, one every two octaves from 10 Hz (centres 10, 40, 160, 640, 2560, 10240 Hz).
//! Each shelf steps the level by two octaves' worth of the tilt; with poles and zeros
//! alternating evenly the chain approximates a constant slope across the audio band
//! (−6 dB/oct is the exact one-pole low-pass limit, where zeros meet poles). The output
//! is normalized to an RMS level for every tilt (the power is integrated from the
//! response when the tilt changes, not per sample).
//!
//! Fixed-size state only: no allocation.

use crate::rng::WhiteNoise;

const SECTIONS: usize = 6;
const LOWEST_HZ: f64 = 10.0;
/// Frequency points of the power integral.
const POWER_POINTS: usize = 2048;

#[derive(Clone, Copy, Debug, Default)]
struct Shelf {
    b0: f32,
    b1: f32,
    a1: f32,
    z: f32,
}

impl Shelf {
    /// H(s) = (s + wz)/(s + wp) by the bilinear transform, both corners prewarped.
    fn new(zero_hz: f64, pole_hz: f64, fs: f64) -> Self {
        let top = 0.45 * fs;
        let w = |hz: f64| 2.0 * fs * libm::tan(core::f64::consts::PI * hz.min(top) / fs);
        let (wz, wp, k) = (w(zero_hz), w(pole_hz), 2.0 * fs);
        let n = k + wp;
        Self {
            b0: ((k + wz) / n) as f32,
            b1: ((wz - k) / n) as f32,
            a1: ((wp - k) / n) as f32,
            z: 0.0,
        }
    }

    #[inline]
    fn process(&mut self, x: f32) -> f32 {
        let y = self.b0 * x + self.z;
        self.z = self.b1 * x - self.a1 * y;
        y
    }

    /// |H|² at angular frequency `w` (radians per sample).
    fn power(&self, w: f64) -> f64 {
        let (c, s) = (libm::cos(w), libm::sin(w));
        let (b0, b1, a1) = (f64::from(self.b0), f64::from(self.b1), f64::from(self.a1));
        let sq = |x: f64| x * x;
        let num = sq(b0 + b1 * c) + sq(b1 * s);
        let den = sq(1.0 + a1 * c) + sq(a1 * s);
        num / den
    }
}

#[derive(Clone, Debug)]
pub struct TiltNoise {
    fs: f64,
    white: WhiteNoise,
    shelves: [Shelf; SECTIONS],
    gain: f32,
    rms_v: f32,
    tilt: f32,
}

impl TiltNoise {
    /// White (tilt 0) at `rms_v` volts RMS.
    pub fn new(seed: u64, sample_rate: f32, rms_v: f32) -> Self {
        let mut n = Self {
            fs: f64::from(sample_rate),
            white: WhiteNoise::new(seed),
            shelves: [Shelf::default(); SECTIONS],
            gain: rms_v,
            rms_v,
            tilt: f32::NAN,
        };
        n.set_tilt(0.0);
        n
    }

    /// Spectral slope, dB per octave (negative: more low end). A repeated value is free.
    pub fn set_tilt(&mut self, db_per_oct: f32) {
        if db_per_oct == self.tilt || !db_per_oct.is_finite() {
            return;
        }
        self.tilt = db_per_oct;
        // Level ratio across one shelf (two octaves), as amplitude.
        let rho = libm::pow(10.0, 2.0 * f64::from(db_per_oct) / 20.0);
        let r = libm::sqrt(rho);
        let mut fc = LOWEST_HZ;
        for s in self.shelves.iter_mut() {
            let z = s.z;
            *s = Shelf::new(fc / r, fc * r, self.fs);
            s.z = z;
            fc *= 4.0;
        }
        // Mean |H|² over 0..Nyquist = the output power for unit white. Integrated on a
        // log-frequency grid (a strongly tilted response has its power at the bottom),
        // with the response below the grid's first point taken as flat.
        let nyq = 0.5 * self.fs;
        let (lo, ln_span) = (0.01, libm::log(nyq / 0.01));
        let power = |hz: f64| -> f64 {
            let w = core::f64::consts::PI * hz / nyq;
            self.shelves.iter().map(|s| s.power(w)).product()
        };
        let mut p = lo * power(lo);
        let mut prev = (lo, p / lo);
        for i in 1..=POWER_POINTS {
            let f = lo * libm::exp(ln_span * i as f64 / POWER_POINTS as f64);
            let v = power(f);
            p += 0.5 * (v + prev.1) * (f - prev.0);
            prev = (f, v);
        }
        p /= nyq;
        self.gain = (f64::from(self.rms_v) / libm::sqrt(p)) as f32;
    }

    pub fn tilt(&self) -> f32 {
        self.tilt
    }

    /// One sample, volts.
    #[inline]
    pub fn process(&mut self) -> f32 {
        let mut x = self.white.gaussian();
        for s in &mut self.shelves {
            x = s.process(x);
        }
        x * self.gain
    }
}
