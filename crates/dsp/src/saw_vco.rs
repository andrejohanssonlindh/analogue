//! A saw-and-pulse VCO on the band-limited core (`blosc`): both outputs ±5 V, the pulse
//! width set in volts (−5..+5 V gives 1..99 % duty, 0 V a square), pitch at an exact
//! 1 V/oct from a reference frequency.
//!
//! The duty is held inside 1..99 %, so the pulse never stops; the core's own phase and
//! reset time are exposed for phase-locked dividers.

use crate::blosc::VoiceOsc;
use crate::osc::{PULSE_HIGH_V, PW_FULL_V, SAW_PEAK_V};

/// Duty at the PWM ends.
pub const DUTY_MIN: f32 = 0.01;
pub const DUTY_MAX: f32 = 0.99;
/// PWM volts for the full duty swing either side of 50 %.
pub const PWM_SPAN_V: f32 = 5.0;

/// Outputs, volts.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SawOut {
    pub saw: f32,
    pub pulse: f32,
}

/// Duty (0..1) for `pwm_v` at the PWM input.
#[inline]
pub fn duty(pwm_v: f32) -> f32 {
    (0.5 + (DUTY_MAX - 0.5) * pwm_v / PWM_SPAN_V).clamp(DUTY_MIN, DUTY_MAX)
}

/// Frequency of `pitch_v` at 1 V/oct, with 0 V at `zero_hz`.
#[inline]
pub fn hz(pitch_v: f32, zero_hz: f32) -> f32 {
    zero_hz * libm::exp2f(pitch_v)
}

#[derive(Clone, Debug)]
pub struct SawVco {
    osc: VoiceOsc,
}

impl SawVco {
    /// A VCO at `rate` Hz (usually oversampled), starting at `phase` (0..1).
    pub fn new(rate: f32, phase: f32) -> Self {
        Self {
            osc: VoiceOsc::new(rate, phase, 0.5 * PW_FULL_V),
        }
    }

    /// One sample at `f_hz` with `pwm_v` at the PWM input.
    #[inline]
    pub fn step(&mut self, f_hz: f32, pwm_v: f32) -> SawOut {
        self.step_duty(f_hz, duty(pwm_v))
    }

    /// One sample at `f_hz` with pulse duty `d` (0..1, used as given).
    #[inline]
    pub fn step_duty(&mut self, f_hz: f32, d: f32) -> SawOut {
        let o = self.osc.step(f_hz, d.clamp(0.0, 1.0) * PW_FULL_V);
        SawOut {
            saw: o.saw - 0.5 * SAW_PEAK_V,
            pulse: o.pulse * (10.0 / PULSE_HIGH_V) - 5.0,
        }
    }

    /// The core's phase (0..1) after the last step.
    #[inline]
    pub fn phase(&self) -> f32 {
        self.osc.phase()
    }

    /// Fraction (0, 1] of the last step at which the saw reset, if it did.
    #[inline]
    pub fn last_reset(&self) -> Option<f32> {
        self.osc.last_reset()
    }

    /// The outputs' delay from the band-limiting, samples.
    pub const LATENCY: usize = VoiceOsc::LATENCY;
}
