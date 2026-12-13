//! Mixer and filter (C2.5, SPEC §1, D-112 rows 11–14).
//!
//! - Mixer: six linear levels (0..1) into a sum that saturates softly at 9 V
//!   (`dsp::softsat`, the percussion mixer's limit).
//! - Filter: the transistor ladder (`dsp::ladder_bjt`), LP only, self-oscillating from
//!   0.7 of the RESONANCE travel; drive scale 10 V.
//! - Cutoff: the knob's frequency (exponential 20 Hz..20 kHz) moved by the VCF EG (0..8 V)
//!   times VCF EG AMT (±8 octaves at the 8 V peak) and the CUTOFF input (±5 V at 1 V/oct).

use dsp::ladder_bjt::{LadderBjt, LadderConfig, Mode};
use dsp::softsat::{MIXER_LIMIT_V, saturate};

/// RESONANCE at which the filter self-oscillates (row 13).
pub const OSC_POINT: f32 = 0.7;
/// The EG's peak, volts.
pub const EG_PEAK_V: f32 = 8.0;
/// The CUTOFF input's range, volts.
pub const INPUT_MAX_V: f32 = 5.0;
/// The modulated cutoff's limits, Hz (the ladder itself stops below Nyquist).
pub const MIN_HZ: f32 = 5.0;
pub const MAX_HZ: f32 = 40_000.0;

/// The ladder's laws (row 13).
pub fn ladder_config() -> LadderConfig {
    LadderConfig {
        lp_osc_point: OSC_POINT,
        ..LadderConfig::default()
    }
}

/// The six sources (VCO 1, its SUB 1, SUB 2, VCO 2, its SUB 1, SUB 2), volts, at their
/// levels (0..1), through the mixer's soft limit.
#[inline]
pub fn mix(src: [f32; 6], levels: [f32; 6]) -> f32 {
    let mut sum = 0.0;
    for (s, l) in src.iter().zip(levels) {
        sum += s * l;
    }
    saturate(sum, MIXER_LIMIT_V)
}

/// Cutoff, Hz: the knob's `knob_hz`, the VCF EG `eg_v` at `amount_oct` (octaves at the
/// 8 V peak, negative closes) and `input_v` at the CUTOFF jack.
#[inline]
pub fn cutoff_hz(knob_hz: f32, eg_v: f32, amount_oct: f32, input_v: f32) -> f32 {
    let oct = amount_oct * eg_v / EG_PEAK_V + input_v.clamp(-INPUT_MAX_V, INPUT_MAX_V);
    (knob_hz * libm::exp2f(oct)).clamp(MIN_HZ, MAX_HZ)
}

#[derive(Clone, Debug)]
pub struct Vcf {
    ladder: LadderBjt,
    fs: f32,
}

impl Vcf {
    /// A filter at `fs` Hz (the voice's oversampled rate).
    pub fn new(fs: f32) -> Self {
        Self {
            ladder: LadderBjt::with_config(ladder_config()),
            fs,
        }
    }

    /// One sample of `x` volts at cutoff `fc_hz` and resonance `r` (0..1).
    #[inline]
    pub fn process(&mut self, x: f32, fc_hz: f32, r: f32) -> f32 {
        self.ladder.set(fc_hz, self.fs, r, Mode::LowPass);
        self.ladder.process(x)
    }
}
