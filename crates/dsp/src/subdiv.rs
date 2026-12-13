//! A subharmonic divider: divide-by-N (1..16) of a VCO's cycle, its own saw and pulse
//! band-limited, phase-locked to the VCO.
//!
//! The divider counts the VCO's resets: its phase is (count + VCO phase) / N, and it
//! resets at the exact fraction of the sample at which the VCO's N-th reset fell, so it
//! never drifts from the VCO. A new N is loaded at that reset (the counter's reload), not
//! when it is set. Both outputs are ±5 V; the pulse is high while the phase is under the
//! duty, as the VCO's own pulse. Fed with a `saw_vco` running on the same band-limiter,
//! the outputs share the VCO's latency.

use crate::blep::{Bandlimiter, MinBlep};
use crate::saw_vco::SawOut;

/// Divisor range.
pub const MIN_DIV: u32 = 1;
pub const MAX_DIV: u32 = 16;

/// The divider on the voice oscillator's band-limiter (as `blosc::VoiceOsc`).
pub type SubDiv = BlSubDiv<MinBlep>;

#[derive(Clone, Debug)]
pub struct BlSubDiv<B: Bandlimiter> {
    n: u32,
    pending: u32,
    count: u32,
    /// The VCO phase and duty at the previous step (NaN before the first).
    prev_vco: f32,
    prev_duty: f32,
    phase: f32,
    high: bool,
    reset_at: Option<f32>,
    saw: B,
    pulse: B,
}

impl<B: Bandlimiter + Default> BlSubDiv<B> {
    /// A divider by `n` (held to 1..16), at the start of its cycle.
    pub fn new(n: u32) -> Self {
        let n = n.clamp(MIN_DIV, MAX_DIV);
        Self {
            n,
            pending: n,
            count: 0,
            prev_vco: f32::NAN,
            prev_duty: f32::NAN,
            phase: 0.0,
            high: true,
            reset_at: None,
            saw: B::default(),
            pulse: B::default(),
        }
    }
}

impl<B: Bandlimiter> BlSubDiv<B> {
    pub const LATENCY: usize = B::LATENCY;

    /// Sets the divisor (held to 1..16); it takes effect at the next reload.
    #[inline]
    pub fn set_div(&mut self, n: u32) {
        self.pending = n.clamp(MIN_DIV, MAX_DIV);
    }

    /// The divisor in effect.
    #[inline]
    pub fn div(&self) -> u32 {
        self.n
    }

    /// The divider's phase (0..1) after the last step.
    #[inline]
    pub fn phase(&self) -> f32 {
        self.phase
    }

    /// Fraction (0, 1] of the last step at which the divider reset, if it did.
    #[inline]
    pub fn last_reset(&self) -> Option<f32> {
        self.reset_at
    }

    /// One step: the VCO's phase after its step and its reset time in that step (if it
    /// reset), and the pulse duty (0..1).
    #[inline]
    pub fn step(&mut self, vco_phase: f32, vco_reset: Option<f32>, duty: f32) -> SawOut {
        let d1 = duty.clamp(0.0, 1.0);
        self.reset_at = None;
        if self.prev_vco.is_nan() {
            self.prev_vco = vco_phase;
            self.prev_duty = d1;
            self.phase = (self.count as f32 + vco_phase) / self.n as f32;
            self.high = self.phase < d1;
            return self.output();
        }
        let d0 = self.prev_duty;
        let s0 = self.phase;
        match vco_reset {
            None => {
                let s1 = (self.count as f32 + vco_phase) / self.n as f32;
                self.segment(0.0, s0, 1.0, s1, d0, d1);
                self.phase = s1;
            }
            Some(xr) => {
                self.count += 1;
                if self.count < self.n {
                    // The sub's phase runs on through the VCO's reset.
                    let s1 = (self.count as f32 + vco_phase) / self.n as f32;
                    self.segment(0.0, s0, 1.0, s1, d0, d1);
                    self.phase = s1;
                } else {
                    // Reload: up to 1 at xr, the jump, then from 0 at the new N.
                    let dx = d0 + (d1 - d0) * xr;
                    self.segment(0.0, s0, xr, 1.0, d0, dx);
                    let back = 1.0 - xr;
                    self.saw.add_step(back, -10.0);
                    self.count = 0;
                    self.n = self.pending;
                    self.reset_at = Some(xr);
                    if !self.high && dx > 0.0 {
                        self.high = true;
                        self.pulse.add_step(back, 10.0);
                    }
                    let s1 = vco_phase / self.n as f32;
                    self.segment(xr, 0.0, 1.0, s1, dx, d1);
                    self.phase = s1;
                }
            }
        }
        self.prev_vco = vco_phase;
        self.prev_duty = d1;
        self.output()
    }

    /// The phase runs linearly from `sa` at `xa` to `sb` at `xb` while the duty runs
    /// from `wa` to `wb`: a pulse edge where they cross.
    #[inline]
    fn segment(&mut self, xa: f32, sa: f32, xb: f32, sb: f32, wa: f32, wb: f32) {
        let high = sb < wb;
        if high == self.high {
            return;
        }
        // f(t) = (s - w), linear over the segment; its zero is the edge.
        let (fa, fb) = (sa - wa, sb - wb);
        let t = if fa != fb {
            (fa / (fa - fb)).clamp(0.0, 1.0)
        } else {
            1.0
        };
        let x = xa + (xb - xa) * t;
        self.pulse
            .add_step(1.0 - x, if high { 10.0 } else { -10.0 });
        self.high = high;
    }

    #[inline]
    fn output(&mut self) -> SawOut {
        SawOut {
            saw: self.saw.process(self.phase * 10.0 - 5.0),
            pulse: self.pulse.process(if self.high { 5.0 } else { -5.0 }),
        }
    }
}
