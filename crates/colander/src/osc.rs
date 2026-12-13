//! One oscillator section (C2.3, SPEC §1, D-111 rows 2–4, 6–8): a VCO (`dsp::saw_vco`) and
//! its two subharmonic dividers (`dsp::subdiv`), the WAVE switch and the PWM input.
//!
//! - WAVE up (Square): pulses from all three, the duty from the PWM input (0 V = 50 %).
//! - WAVE middle (Pwm): the VCO's pulse, its width from the PWM input or, unpatched, the
//!   SUB 1 saw (±5 V, as if it were patched there, row 3); both subs give saws.
//! - WAVE down (Saw): saws from all three.
//!
//! The PWM input sets the VCO and both subs (one duty); a sub's divisor takes effect at
//! its reload (row 6). Every output is ±5 V.

use dsp::saw_vco::{SawVco, duty};
use dsp::subdiv::{MAX_DIV, SubDiv};

/// SUB input and sequencer steps: integer steps per volt (row 7).
pub const SUB_STEPS_PER_V: f32 = 1.6;

/// The WAVE switch.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Wave {
    Square,
    Pwm,
    Saw,
}

impl Wave {
    /// From the control's value (0 Square, 1 PWM, 2 Saw).
    pub fn from_value(v: f32) -> Self {
        match libm::roundf(v) as i32 {
            i32::MIN..=0 => Wave::Square,
            1 => Wave::Pwm,
            _ => Wave::Saw,
        }
    }
}

/// Divisor 1..16 from the SUB FREQ knob's index (0 = /16 .. 15 = /1) and the volts added
/// at the SUB input's scaling (the jack plus a sequencer step, row 8): positive volts give
/// a smaller divisor, to the nearest integer.
#[inline]
pub fn sub_div(knob_index: f32, volts: f32) -> u32 {
    let top = (MAX_DIV - 1) as f32;
    let idx = libm::roundf(knob_index + SUB_STEPS_PER_V * volts).clamp(0.0, top);
    MAX_DIV - idx as u32
}

/// The section's outputs, volts.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct OscOut {
    pub vco: f32,
    pub sub1: f32,
    pub sub2: f32,
}

#[derive(Clone, Debug)]
pub struct Osc {
    vco: SawVco,
    sub: [SubDiv; 2],
}

impl Osc {
    /// A section at `rate` Hz (the voice's oversampled rate), the VCO at `phase` (0..1).
    pub fn new(rate: f32, phase: f32) -> Self {
        Self {
            vco: SawVco::new(rate, phase),
            sub: [SubDiv::new(1), SubDiv::new(1)],
        }
    }

    /// The SUB 1 saw before band-limiting, volts: the PWM normal.
    #[inline]
    pub fn sub1_saw_v(&self) -> f32 {
        self.sub[0].phase() * 10.0 - 5.0
    }

    /// One sample at `hz`, with `pwm` the PWM jack's volts when patched and `div` the
    /// subs' divisors.
    #[inline]
    pub fn step(&mut self, hz: f32, wave: Wave, pwm: Option<f32>, div: [u32; 2]) -> OscOut {
        let pwm_v = match (pwm, wave) {
            (Some(v), _) => v,
            (None, Wave::Pwm) => self.sub1_saw_v(),
            (None, _) => 0.0,
        };
        let d = duty(pwm_v);
        let v = self.vco.step_duty(hz, d);
        let (ph, rs) = (self.vco.phase(), self.vco.last_reset());
        self.sub[0].set_div(div[0]);
        self.sub[1].set_div(div[1]);
        // The subs' own pulse width: the jack (or 50 %); they give saws in PWM mode.
        let sd = duty(pwm.unwrap_or(0.0));
        let s1 = self.sub[0].step(ph, rs, sd);
        let s2 = self.sub[1].step(ph, rs, sd);
        match wave {
            Wave::Square => OscOut {
                vco: v.pulse,
                sub1: s1.pulse,
                sub2: s2.pulse,
            },
            Wave::Pwm => OscOut {
                vco: v.pulse,
                sub1: s1.saw,
                sub2: s2.saw,
            },
            Wave::Saw => OscOut {
                vco: v.saw,
                sub1: s1.saw,
                sub2: s2.saw,
            },
        }
    }
}
