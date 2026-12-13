//! The pitch path (C2.4, SPEC §1, D-111 rows 1, 5, 9, 10, 31, D-112 row 28).
//!
//! Volts at 1 V/oct with 0 V = C4. VCO FREQ (0.4 V per panel unit), a sequencer step
//! (±SEQ OCT volts) and the MIDI transpose sum and are quantized together (root C);
//! fine tune (±50 cents) follows, and the sum stops at 10 kHz. The CV input adds after
//! the ceiling, unquantized; the VCO 1 input is normalled to VCO 2.

use kit::quantize::Scale;

/// 0 V: C4, Hz.
pub const C4_HZ: f32 = 261.625_58;
/// The internal path's ceiling, Hz (row 5).
pub const CEILING_HZ: f32 = 10_000.0;
/// VCO FREQ: volts (octaves) per panel unit, from 0 V at the knob's minimum (row 1).
pub const KNOB_V_PER_UNIT: f32 = 0.4;
/// The CV inputs' range, volts (SPEC §3).
pub const CV_MAX_V: f32 = 5.0;
/// SEQ OCT spans, octaves, by the control's value (±5, ±2, ±1; row 31).
pub const SEQ_OCT_SPAN: [f32; 3] = [5.0, 2.0, 1.0];

// Degrees in cents (row 9).
const ET12: [f32; 12] = [
    0.0, 100.0, 200.0, 300.0, 400.0, 500.0, 600.0, 700.0, 800.0, 900.0, 1000.0, 1100.0,
];
const ET8: [f32; 7] = [0.0, 200.0, 400.0, 500.0, 700.0, 900.0, 1100.0];
/// 1, 16/15, 9/8, 6/5, 5/4, 4/3, 45/32, 3/2, 8/5, 5/3, 9/5, 15/8.
const JI12: [f32; 12] = [
    0.0,
    111.731_3,
    203.91,
    315.641_3,
    386.313_7,
    498.045,
    590.223_7,
    701.955,
    813.686_3,
    884.358_7,
    1_017.596_3,
    1_088.268_7,
];
/// 1, 9/8, 5/4, 4/3, 3/2, 5/3, 15/8 [CM p.16].
const JI8: [f32; 7] = [
    0.0,
    203.91,
    386.313_7,
    498.045,
    701.955,
    884.358_7,
    1_088.268_7,
];

/// The QUANTIZE modes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Quantize {
    Off,
    Et12,
    Et8,
    Ji12,
    Ji8,
}

impl Quantize {
    /// From the control's value (0 Off, 1 12-ET, 2 8-ET, 3 12-JI, 4 8-JI).
    pub fn from_value(v: f32) -> Self {
        match libm::roundf(v) as i32 {
            1 => Quantize::Et12,
            2 => Quantize::Et8,
            3 => Quantize::Ji12,
            4 => Quantize::Ji8,
            _ => Quantize::Off,
        }
    }

    fn scale(self) -> Option<Scale<'static>> {
        match self {
            Quantize::Off => None,
            Quantize::Et12 => Some(Scale::octave(&ET12)),
            Quantize::Et8 => Some(Scale::octave(&ET8)),
            Quantize::Ji12 => Some(Scale::octave(&JI12)),
            Quantize::Ji8 => Some(Scale::octave(&JI8)),
        }
    }
}

/// `v` on the scale of `q`, root C (0 V); unchanged when off.
#[inline]
pub fn quantize(q: Quantize, v: f32) -> f32 {
    match q.scale() {
        Some(s) => s.quantize(v, 0.0),
        None => v,
    }
}

/// VCO FREQ (0..10) as volts above C4.
#[inline]
pub fn knob_v(knob: f32) -> f32 {
    KNOB_V_PER_UNIT * knob
}

/// A STEP knob's fraction (−1..1) as volts over the SEQ OCT span (`seq_oct` its value).
#[inline]
pub fn step_v(fraction: f32, seq_oct: f32) -> f32 {
    let i = (libm::roundf(seq_oct) as i32).clamp(0, 2) as usize;
    fraction * SEQ_OCT_SPAN[i]
}

/// The two VCOs' CV input volts: VCO 2's input follows VCO 1's unless patched.
#[inline]
pub fn cv_inputs(vco1: Option<f32>, vco2: Option<f32>) -> [f32; 2] {
    let a = vco1.unwrap_or(0.0).clamp(-CV_MAX_V, CV_MAX_V);
    let b = vco2.map_or(a, |v| v.clamp(-CV_MAX_V, CV_MAX_V));
    [a, b]
}

/// One VCO's pitch sources, volts (fine tune in cents).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Pitch {
    pub knob_v: f32,
    pub step_v: f32,
    pub transpose_v: f32,
    pub fine_cents: f32,
    pub cv_v: f32,
}

impl Pitch {
    /// Frequency, Hz, under quantize mode `q`.
    #[inline]
    pub fn hz(&self, q: Quantize) -> f32 {
        let v =
            quantize(q, self.knob_v + self.step_v + self.transpose_v) + self.fine_cents / 1200.0;
        let f = (C4_HZ * libm::exp2f(v)).min(CEILING_HZ);
        f * libm::exp2f(self.cv_v)
    }
}
