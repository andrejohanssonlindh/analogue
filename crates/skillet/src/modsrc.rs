//! LFO, noise and the two mixers (S2.3, SPEC §1.3–1.4 and §3, D-083 rows 6–9,
//! D-084 row 21).
//!
//! - LFO: one band-limited core (`dsp::blosc`) giving a triangle and a square, both
//!   ±5 V; the square is high while the triangle rises (row 7). Rate exponential over the
//!   knob, 0.1–350 Hz (centre 5.92 Hz), the jack adding 1 oct/V, ceiling 600 Hz (row 6).
//!   Free running: nothing resets it.
//! - Noise: white, Gaussian, 1.7 V RMS (row 8), seeded.
//! - MIX: a linear crossfade from the VCO wave (0) to noise or EXT. AUDIO (1); MIX CV
//!   adds 0.1 of the travel per volt; the sum is AC coupled into the filter by a 5 Hz
//!   one-pole high-pass (row 9).
//! - VC MIX: a DC crossfade from MIX 1 (normal 0 V) to MIX 2 (normal +5.0 V); the CTRL
//!   jack adds 0.1 of the travel per volt (row 21).

use dsp::blosc::VoiceOsc;
use dsp::osc::{PULSE_HIGH_V, PW_FULL_V, TRI_PEAK_V};
use dsp::rng::WhiteNoise;

pub const LFO_MIN_HZ: f32 = 0.1;
pub const LFO_MAX_KNOB_HZ: f32 = 350.0;
pub const LFO_CEILING_HZ: f32 = 600.0;
pub const NOISE_RMS_V: f32 = 1.7;
pub const AC_COUPLING_HZ: f32 = 5.0;
/// Travel per volt at MIX CV and VC MIX CTRL.
pub const TRAVEL_PER_V: f32 = 0.1;
/// MIX 2's normal, volts (row 21).
pub const MIX2_NORMAL_V: f32 = 5.0;

/// LFO rate for the knob (0..10) and the LFO RATE jack (volts).
#[inline]
pub fn lfo_hz(knob: f32, cv: f32) -> f32 {
    let k = knob.clamp(0.0, 10.0) / 10.0;
    (LFO_MIN_HZ * libm::powf(LFO_MAX_KNOB_HZ / LFO_MIN_HZ, k) * libm::exp2f(cv)).min(LFO_CEILING_HZ)
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct LfoOut {
    pub tri: f32,
    pub square: f32,
}

#[derive(Clone, Debug)]
pub struct Lfo {
    osc: VoiceOsc,
}

impl Lfo {
    pub fn new(rate: f32, phase: f32) -> Self {
        Self {
            osc: VoiceOsc::new(rate, phase, 0.5 * PW_FULL_V),
        }
    }

    #[inline]
    pub fn step(&mut self, hz: f32) -> LfoOut {
        let o = self.osc.step(hz, 0.5 * PW_FULL_V);
        // The core's triangle falls while its pulse is high: the square is the inverse.
        LfoOut {
            tri: o.tri * (10.0 / TRI_PEAK_V) - 5.0,
            square: 5.0 - o.pulse * (10.0 / PULSE_HIGH_V),
        }
    }
}

/// White Gaussian noise at `NOISE_RMS_V`.
#[derive(Clone, Debug)]
pub struct Noise {
    src: WhiteNoise,
}

impl Noise {
    pub fn new(seed: u64) -> Self {
        Self {
            src: WhiteNoise::new(seed),
        }
    }

    #[inline]
    pub fn step(&mut self) -> f32 {
        NOISE_RMS_V * self.src.gaussian()
    }
}

/// A crossfade position from a knob (0..10) and a CV (volts), 0..1.
#[inline]
pub fn travel(knob: f32, cv: f32) -> f32 {
    (knob / 10.0 + cv * TRAVEL_PER_V).clamp(0.0, 1.0)
}

/// Linear crossfade from `a` (at 0) to `b` (at 1).
#[inline]
pub fn crossfade(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

/// One-pole high-pass (the MIX's AC coupling).
#[derive(Clone, Copy, Debug)]
pub struct AcCouple {
    a: f32,
    x1: f32,
    y1: f32,
}

impl AcCouple {
    pub fn new(hz: f32, rate: f32) -> Self {
        let a = 1.0 / (1.0 + 2.0 * core::f32::consts::PI * hz / rate);
        Self {
            a,
            x1: 0.0,
            y1: 0.0,
        }
    }

    #[inline]
    pub fn step(&mut self, x: f32) -> f32 {
        let y = self.a * (self.y1 + x - self.x1);
        self.x1 = x;
        self.y1 = y;
        y
    }
}
