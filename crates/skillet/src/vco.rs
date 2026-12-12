//! The VCO (S2.2, SPEC §1.1, D-083 rows 1–3, 5): one band-limited core
//! (`dsp::blosc::VoiceOsc`) giving the saw and the pulse, both ±5 V.
//!
//! Pitch is a sum of volts at 1 V/oct with 0 V = C4 (261.63 Hz) [SM p.63]: FREQUENCY
//! (±1.1 oct over its travel, row 1), the KB CV, the 1V/OCT jack and the VCO modulation.
//! The exponential converter has a floor of 1 Hz and a ceiling of 16 kHz (row 2). LIN FM
//! adds f0 × v / 5 V and is not through-zero: the frequency stops at 0 (row 3). The pulse
//! duty is 0..1; at 0 or 1 the pulse stays at one level (silent), as the original's
//! modulation can make it [SM p.12–13].

use dsp::blosc::VoiceOsc;
use dsp::osc::{PULSE_HIGH_V, PW_FULL_V, SAW_PEAK_V};

/// 0 V of pitch, Hz: C4 [SM p.63].
pub const C4_HZ: f32 = 261.625_58;
/// FREQUENCY span either side of centre, octaves (row 1).
pub const FREQ_SPAN_OCT: f32 = 1.1;
/// The exponential converter's floor and ceiling, Hz (row 2).
pub const MIN_HZ: f32 = 1.0;
pub const MAX_HZ: f32 = 16_000.0;
/// LIN FM: volts for a 100 % frequency deviation (row 3).
pub const LIN_FM_V: f32 = 5.0;

/// The VCO's outputs, volts.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct VcoOut {
    pub saw: f32,
    pub pulse: f32,
}

/// FREQUENCY knob (0..10, centre 5) as volts of pitch.
#[inline]
pub fn frequency_knob_v(knob: f32) -> f32 {
    (knob - 5.0) / 5.0 * FREQ_SPAN_OCT
}

/// Frequency for `pitch_v` (1 V/oct from C4) and `lin_fm_v` at the LIN FM jack.
#[inline]
pub fn hz(pitch_v: f32, lin_fm_v: f32) -> f32 {
    let f0 = (C4_HZ * libm::exp2f(pitch_v)).clamp(MIN_HZ, MAX_HZ);
    (f0 * (1.0 + lin_fm_v / LIN_FM_V)).clamp(0.0, MAX_HZ)
}

#[derive(Clone, Debug)]
pub struct Vco {
    osc: VoiceOsc,
}

impl Vco {
    /// A VCO at `rate` (the voice's oversampled rate), starting at `phase` (0..1).
    pub fn new(rate: f32, phase: f32) -> Self {
        Self {
            osc: VoiceOsc::new(rate, phase, 0.5 * PW_FULL_V),
        }
    }

    /// One sample at `hz` with pulse duty `duty` (0..1).
    #[inline]
    pub fn step(&mut self, hz: f32, duty: f32) -> VcoOut {
        let o = self.osc.step(hz, duty.clamp(0.0, 1.0) * PW_FULL_V);
        VcoOut {
            saw: o.saw - 0.5 * SAW_PEAK_V,
            pulse: o.pulse * (10.0 / PULSE_HIGH_V) - 5.0,
        }
    }
}
