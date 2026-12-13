//! A sine VCO with thru-zero linear FM, and a triangle modulator that a gate holds.
//!
//! [`TzSine`]: the instantaneous frequency is `carrier · (1 + index · m)` with the
//! modulator `m` in −1..1. Above index 1 it passes through zero and the phase runs
//! backwards, so a modulator with zero mean leaves the mean frequency (the pitch centre)
//! at the carrier at every depth. Index 0 is the plain sine, sample for sample. The phase
//! is f64 (no drift over long notes); output ±`PEAK_V`.
//!
//! Run both oversampled (4x at 48 kHz: aliases below −100 dBFS at the full index, W2.1).
//!
//! [`HoldTri`]: a triangle, ±`PEAK_V`, starting at 0 V and rising. While its hold input
//! is high it stays there (phase 0), so it restarts from 0 V upward when the hold falls.
//! Its corners are band-limited (polyBLAMP), and so are the hold edges (polyBLEP): the
//! FM index multiplies the modulator's own aliases, which land at low, non-harmonic
//! frequencies.
//!
//! Fixed-size state only: no allocation.

use crate::blep::{Bandlimiter, PolyBlep4};

/// Output peak, volts.
pub const PEAK_V: f32 = 5.0;

/// 1 V/oct: `zero_hz · 2^v`.
#[inline]
pub fn hz(v: f32, zero_hz: f32) -> f32 {
    zero_hz * libm::exp2f(v)
}

#[derive(Clone, Copy, Debug)]
pub struct TzSine {
    inv_fs: f64,
    phase: f64,
    /// Whole turns run (signed), for measuring the mean frequency.
    turns: i64,
}

impl TzSine {
    /// `start_phase` in turns.
    pub fn new(sample_rate: f32, start_phase: f32) -> Self {
        Self {
            inv_fs: 1.0 / f64::from(sample_rate),
            phase: frac(f64::from(start_phase)),
            turns: 0,
        }
    }

    /// The phase run since the start, in turns (signed).
    pub fn total_turns(&self) -> f64 {
        self.turns as f64 + self.phase
    }

    /// One sample at `carrier_hz` with modulator `m` (−1..1, clamped) at `index` (≥ 0).
    #[inline]
    pub fn step(&mut self, carrier_hz: f32, index: f32, m: f32) -> f32 {
        let depth = f64::from(index.max(0.0)) * f64::from(m.clamp(-1.0, 1.0));
        let f = f64::from(carrier_hz) * (1.0 + depth);
        let f = if f.is_finite() { f } else { 0.0 };
        self.phase += f * self.inv_fs;
        let w = libm::floor(self.phase);
        self.phase -= w;
        self.turns += w as i64;
        PEAK_V * libm::sin(core::f64::consts::TAU * self.phase) as f32
    }
}

/// `x` modulo 1, in [0, 1).
fn frac(x: f64) -> f64 {
    x - libm::floor(x)
}

/// Triangle value at phase `p` (turns, [0, 1)), ±1: 0 at 0, +1 at 1/4, −1 at 3/4.
#[inline]
fn tri(p: f64) -> f64 {
    if p < 0.25 {
        4.0 * p
    } else if p < 0.75 {
        2.0 - 4.0 * p
    } else {
        4.0 * p - 4.0
    }
}

/// Slope of [`tri`] at `p`, per turn.
#[inline]
fn tri_slope(p: f64) -> f64 {
    if (0.25..0.75).contains(&p) { -4.0 } else { 4.0 }
}

#[derive(Clone, Debug)]
pub struct HoldTri {
    inv_fs: f64,
    phase: f64,
    held: bool,
    /// Phase increment of the last sample (turns per sample).
    dp: f64,
    bl: PolyBlep4,
}

impl HoldTri {
    /// Output delay of the corner corrections, samples.
    pub const LATENCY: usize = PolyBlep4::LATENCY;

    pub fn new(sample_rate: f32, start_phase: f32) -> Self {
        Self {
            inv_fs: 1.0 / f64::from(sample_rate),
            phase: frac(f64::from(start_phase)),
            held: false,
            dp: 0.0,
            bl: PolyBlep4::new(),
        }
    }

    pub fn phase(&self) -> f64 {
        self.phase
    }

    /// One sample at `f_hz` (≥ 0); `hold` keeps it at 0 V, rising. Band-limited corners
    /// (polyBLAMP) and hold edges (polyBLEP), `LATENCY` samples late.
    #[inline]
    pub fn step(&mut self, f_hz: f32, hold: bool) -> f32 {
        let f = f64::from(f_hz.max(0.0));
        let dp = if f.is_finite() {
            (f * self.inv_fs).min(0.5)
        } else {
            0.0
        };
        let pk = f64::from(PEAK_V);
        if hold {
            if !self.held {
                // At the start of this interval: down (or up) to 0 V, and flat.
                let v = tri(self.phase);
                self.bl.add_step(1.0, (-pk * v) as f32);
                self.bl
                    .add_corner(1.0, (-pk * tri_slope(self.phase) * self.dp) as f32);
                self.held = true;
            }
            self.phase = 0.0;
            self.dp = 0.0;
            return self.bl.process(0.0);
        }
        if self.held {
            // Released at the start of this interval: rising from 0 V.
            self.bl.add_corner(1.0, (pk * 4.0 * dp) as f32);
            self.held = false;
        } else if dp != self.dp {
            // A frequency change is a slope change at the start of the interval.
            let ds = pk * tri_slope(self.phase) * (dp - self.dp);
            self.bl.add_corner(1.0, ds as f32);
        }
        self.dp = dp;
        let p0 = self.phase;
        let p1 = p0 + dp;
        // Corners at 1/4 and 3/4 (and 5/4 after a wrap), as fractions of the interval.
        if dp > 0.0 {
            for (c, ds) in [(0.25, -8.0), (0.75, 8.0), (1.25, -8.0)] {
                if p0 < c && p1 >= c {
                    let x = (c - p0) / dp;
                    self.bl.add_corner((1.0 - x) as f32, (pk * ds * dp) as f32);
                }
            }
        }
        self.phase = frac(p1);
        self.bl.process((pk * tri(self.phase)) as f32)
    }
}
