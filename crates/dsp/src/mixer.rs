//! Per-voice mixer (P7.1) [SD431; SPEC §5.3; D-034].
//!
//! Each oscillator has one CA3280 OTA with its linearising diodes off (Id to −15 V), so
//! the stage is the plain differential pair: I_out = Iabc · tanh(v_d / 2V_T).
//! - OSC A: saw through R4364 150 kΩ into 330 Ω on the + input; pulse through R4366
//!   200 kΩ into 330 Ω on the − input (so the pulse is mixed inverted).
//! - OSC B: saw through R4241 150 kΩ / R4310 330 Ω on +; pulse R4250 200 kΩ and the
//!   level-shifted triangle R4285 150 kΩ into R4371 330 Ω on − (schematic reading, D-034).
//! - Iabc follows the MIX OSC A / B AMT CV: gain linear in the knob [S2 2-9; S2 2-16].
//! - The two OTA output currents and the common noise (through R4367 100 kΩ) sum into
//!   the filter input, DC-coupled: a unipolar saw brings its mean level into the filter.
//!
//! Units: the output is in voice units, scaled so that a small differential input of
//! 11 mV (half the 22 mV p-p a 10 V saw gives) at full knob is 1 voice unit. A full-level
//! saw alone is then 0 .. 1.884 voice units.

/// Thermal voltage, volts.
pub const V_T: f32 = 0.0259;
/// Divider gains into the OTA inputs (330 Ω shunt).
pub const DIV_150K: f32 = 330.0 / (150.0e3 + 330.0);
pub const DIV_200K: f32 = 330.0 / (200.0e3 + 330.0);
/// OTA input that maps to 1 voice unit at full knob (small-signal), volts.
pub const V_REF: f32 = 0.011;
/// Triangle level shifter U451 (TL082): non-inverting input from the triangle (R4253 /
/// R4252 1 MΩ bias from TRI REF), inverting input R4254 100 kΩ from the "5-V TRI REF" with
/// R4255 100 kΩ feedback: out = 2·tri − V_ref [SD431; D-034]. The 0..5 V triangle becomes
/// ±5 V, centred on ground, so it reaches the OTA at the saw's level.
pub const TRI_REF_V: f32 = 5.0;

/// Level-shifted OSC B triangle, volts.
#[inline]
pub fn tri_shift(tri_v: f32) -> f32 {
    2.0 * tri_v - TRI_REF_V
}
/// Noise level at NOISE 10, voice units RMS (UNVERIFIED placeholder, D-034).
pub const NOISE_FULL_VU: f32 = 0.5;

/// OTA (Id off) at full Iabc: input volts to voice units.
#[inline]
pub fn ota(vd: f32) -> f32 {
    (2.0 * V_T / V_REF) * libm::tanhf(vd / (2.0 * V_T))
}

/// Waveform switches of one oscillator's mixer section.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Waves {
    pub saw: bool,
    pub pulse: bool,
    /// OSC B only.
    pub tri: bool,
}

/// OSC A section: outputs in volts (`osc::OscOut`), knob 0..10.
#[inline]
pub fn osc_a(saw_v: f32, pulse_v: f32, w: Waves, knob: f32) -> f32 {
    let p = if w.saw { saw_v * DIV_150K } else { 0.0 };
    let n = if w.pulse { pulse_v * DIV_200K } else { 0.0 };
    knob.clamp(0.0, 10.0) / 10.0 * ota(p - n)
}

/// OSC B section.
#[inline]
pub fn osc_b(saw_v: f32, pulse_v: f32, tri_v: f32, w: Waves, knob: f32) -> f32 {
    let p = if w.saw { saw_v * DIV_150K } else { 0.0 };
    let mut n = if w.pulse { pulse_v * DIV_200K } else { 0.0 };
    if w.tri {
        n += tri_shift(tri_v) * DIV_150K;
    }
    knob.clamp(0.0, 10.0) / 10.0 * ota(p - n)
}

/// Common noise (`noise::AudioNoise` output: unit RMS at 48 kHz, constant PSD at any rate)
/// at NOISE knob 0..10. The NOISE VCA
/// is a 3280 too; its level is linear in the knob CV.
#[inline]
pub fn noise(n: f32, knob: f32) -> f32 {
    NOISE_FULL_VU * knob.clamp(0.0, 10.0) / 10.0 * n
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::osc::{PULSE_HIGH_V, SAW_PEAK_V, TRI_PEAK_V};

    fn db(x: f32) -> f32 {
        20.0 * x.log10()
    }

    const ON: Waves = Waves {
        saw: true,
        pulse: true,
        tri: true,
    };
    const SAW: Waves = Waves {
        saw: true,
        pulse: false,
        tri: false,
    };
    const PULSE: Waves = Waves {
        saw: false,
        pulse: true,
        tri: false,
    };
    const TRI: Waves = Waves {
        saw: false,
        pulse: false,
        tri: true,
    };

    /// SPEC §5.3: OTA input levels saw 10 V → 22 mV p-p, pulse 13.5 V → 22 mV p-p,
    /// triangle (after the gain-2 shifter, ±5 V) → 22 mV p-p, centred on 0 V.
    #[test]
    fn input_levels_per_spec() {
        assert!((SAW_PEAK_V * DIV_150K * 1e3 - 21.95).abs() < 0.05);
        assert!((PULSE_HIGH_V * DIV_200K * 1e3 - 22.24).abs() < 0.05);
        let pp = tri_shift(TRI_PEAK_V) - tri_shift(0.0);
        assert!((pp * DIV_150K * 1e3 - 21.95).abs() < 0.05);
        assert_eq!(tri_shift(TRI_PEAK_V / 2.0), 0.0);
    }

    /// Saw, pulse and triangle about equal at the mixer output (D-034).
    #[test]
    fn waveform_levels() {
        let pp = |f: &dyn Fn(f32) -> f32| f(1.0) - f(0.0);
        let saw = pp(&|s| osc_b(s * SAW_PEAK_V, 0.0, 0.0, SAW, 10.0));
        let pulse = -pp(&|s| osc_b(0.0, s * PULSE_HIGH_V, 0.0, PULSE, 10.0));
        let tri = -pp(&|s| osc_b(0.0, 0.0, s * TRI_PEAK_V, TRI, 10.0));
        assert!(db(pulse / saw).abs() < 0.3, "{}", db(pulse / saw));
        // Equal at the OTA input; the unipolar saw (0..22 mV) is compressed more than the
        // centred triangle (±11 mV), so the triangle comes out about 0.37 dB louder.
        assert!((db(tri / saw) - 0.37).abs() < 0.05, "{}", db(tri / saw));
    }

    /// Level linear in the knob CV.
    #[test]
    fn linear_in_knob() {
        let full = osc_a(7.0, 0.0, SAW, 10.0);
        for k in [0.0f32, 1.0, 2.5, 5.0, 8.3] {
            assert!((osc_a(7.0, 0.0, SAW, k) - full * k / 10.0).abs() < 1e-6);
        }
        assert_eq!(osc_a(7.0, 13.5, ON, 0.0), 0.0);
    }

    /// SPEC §5.3: at ±11 mV the OTA compresses by about 1-2 %. A unipolar 0..22 mV saw
    /// compresses more at its top end (the stage is DC-coupled; D-034).
    #[test]
    fn stage_saturation() {
        let c = 1.0 - ota(0.011) / 1.0;
        assert!((0.01..=0.02).contains(&c), "{c}");
        let top = osc_a(SAW_PEAK_V, 0.0, SAW, 10.0);
        assert!((top - 1.8842).abs() < 5e-4, "{top}");
        // Odd-symmetric stage.
        assert_eq!(ota(-0.02), -ota(0.02));
    }

    /// The pulse enters the inverting input: saw and pulse highs subtract.
    #[test]
    fn pulse_is_inverted() {
        assert!(osc_a(0.0, PULSE_HIGH_V, PULSE, 10.0) < 0.0);
        let both = osc_a(SAW_PEAK_V, PULSE_HIGH_V, ON, 10.0);
        assert!(both.abs() < 0.05, "{both}");
    }
}
