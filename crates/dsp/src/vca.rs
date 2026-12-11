//! Final VCA (P6.3): CA3280 OTA with its linearising diodes active, gain set by the
//! amplifier envelope through a 2N4250 voltage-to-current converter [SD431; S2 2-9;
//! SPEC §5.2; D-031].
//!
//! Circuit (SD431): input from the post-gain filter output (TL082, gain 3.4) through
//! R4548 20 kΩ; Id from +15 V through R4546 68 kΩ; Iabc from the AMP ENV GEN output
//! through R4496 3.3 kΩ into the emitter of Q410 (PNP, base grounded) and R4533 3.3 kΩ
//! from its collector. So:
//! - control: Iabc = (V_env - V_EB) / 3.3 kΩ, zero below V_EB (no current until the
//!   envelope passes about 0.6 V), with the junction's exponential toe;
//! - signal: with the diodes active the OTA is linear in its input current
//!   (I_out = Iabc · I_in / Id) until |I_in| reaches Id, then it limits.
//! - bleed: a small fixed feedthrough when the VCA is closed.
//!
//! Units: input and output in voice units; the output is normalised to unit small-signal
//! gain at full envelope (the output level is calibrated in P7.3). Values marked
//! UNVERIFIED in SPEC §7 are provisional (D-031).

/// Envelope output at full level, volts (UNVERIFIED, D-031: the SUSTAIN CV is 0-5 V).
pub const ENV_PEAK_V: f32 = 5.0;
/// Q410 emitter-base voltage where the control current starts, volts (D-031).
pub const V_EB: f32 = 0.6;
/// Thermal voltage, volts: width of the turn-on toe.
pub const V_T: f32 = 0.0259;
/// Diode bias current: (15 V - two junctions) / 68 kΩ, amps (D-031).
pub const ID_A: f32 = (15.0 - 2.0 * 0.6) / 68.0e3;
/// Signal input resistor R4548 and the TL082 gain ahead of it.
pub const R_IN: f32 = 20.0e3;
pub const PRE_GAIN: f32 = 3.4;
/// Volts at the filter output per voice unit (UNVERIFIED, D-031): the V3320 clips at
/// 12 V pp [S10 p4], taken at the section saturation scale STAGE_SAT (7 voice units).
pub const VOLTS_PER_VU: f32 = 6.0 / crate::filter::STAGE_SAT;
/// Input level, in voice units, at which the input current reaches Id (≈ 1.39).
pub const HEADROOM_VU: f32 = R_IN * ID_A / PRE_GAIN / VOLTS_PER_VU;
/// Knee sharpness of the current limit (UNVERIFIED, D-031).
pub const KNEE_N: f32 = 4.0;
/// Feedthrough with the VCA closed, re full-envelope gain (UNVERIFIED, D-031).
pub const BLEED_DB: f32 = -80.0;

/// Gain (0..1 at full envelope) for envelope level `env` (0..1 of ENV_PEAK_V): linear in
/// the envelope voltage above V_EB, with the junction's exponential toe below it.
#[inline]
pub fn env_gain(env: f32) -> f32 {
    let v = ENV_PEAK_V * env.max(0.0);
    let z = (v - V_EB) / V_T;
    // softplus(z) = ln(1 + e^z), overflow-safe.
    let sp = if z > 20.0 {
        z
    } else {
        libm::log1pf(libm::expf(z))
    };
    sp * V_T / (ENV_PEAK_V - V_EB)
}

/// Current-limit shape: linear for small u, |sat(u)| < 1, odd.
#[inline]
pub fn sat(u: f32) -> f32 {
    let u2 = u * u;
    u / libm::sqrtf(libm::sqrtf(1.0 + u2 * u2))
}

/// One final VCA. Stateless apart from its constants; a struct so per-voice tolerances can
/// be added later.
#[derive(Clone, Debug)]
pub struct FinalVca {
    headroom: f32,
    bleed: f32,
}

impl Default for FinalVca {
    fn default() -> Self {
        Self {
            headroom: HEADROOM_VU,
            bleed: libm::powf(10.0, BLEED_DB / 20.0),
        }
    }
}

impl FinalVca {
    pub fn new() -> Self {
        Self::default()
    }

    /// Filter output `x` (voice units) through the VCA at envelope level `env` (0..1).
    #[inline]
    pub fn process(&self, x: f32, env: f32) -> f32 {
        env_gain(env) * self.headroom * sat(x / self.headroom) + self.bleed * x
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn db(x: f32) -> f32 {
        20.0 * x.abs().log10()
    }

    /// SPEC §5.2: gain linear in the envelope voltage (above the converter's turn-on).
    #[test]
    fn gain_is_linear_in_envelope_voltage() {
        let vca = FinalVca::new();
        let x = 0.01;
        for i in 0..=20 {
            let env = 0.25 + 0.75 * i as f32 / 20.0;
            let g = (vca.process(x, env) - vca.bleed * x) / x;
            let want = (ENV_PEAK_V * env - V_EB) / (ENV_PEAK_V - V_EB);
            assert!((g - want).abs() < 1e-3, "env {env}: {g} vs {want}");
        }
        assert!((vca.process(x, 1.0) / x - 1.0).abs() < 2e-4);
    }

    /// Below the converter's turn-on the VCA is closed apart from the bleed.
    #[test]
    fn closed_below_turn_on_except_for_bleed() {
        let vca = FinalVca::new();
        let x = 1.0;
        let off = (V_EB - 0.15) / ENV_PEAK_V;
        assert!(env_gain(off) < 1e-2 * 1e-2, "{}", env_gain(off));
        assert!((db(vca.process(x, 0.0)) - BLEED_DB).abs() < 0.01);
        // Turn-on point: gain rises from the toe without a step.
        let mut prev = 0.0;
        for i in 0..=400 {
            let g = env_gain(0.2 * i as f32 / 400.0);
            assert!(g >= prev && g - prev < 2e-3, "{i}: {prev} -> {g}");
            prev = g;
        }
    }

    /// Diode-linearised OTA: linear well below Id, limited above it, odd-symmetric.
    #[test]
    fn saturation() {
        let vca = FinalVca::new();
        assert!((HEADROOM_VU - 1.39).abs() < 0.02, "{HEADROOM_VU}");
        // Small signal: 0.1 of headroom is within 0.01 dB of linear.
        let x = 0.1 * HEADROOM_VU;
        assert!(db(vca.process(x, 1.0) / x).abs() < 0.01);
        // Nominal oscillator peak (1 voice unit) compresses mildly; 4x is limited.
        let c1 = db(vca.process(1.0, 1.0));
        assert!(c1 < 0.0 && c1 > -1.5, "{c1}");
        let big = vca.process(100.0, 1.0);
        assert!(big < HEADROOM_VU * 1.0001 + 100.0 * vca.bleed, "{big}");
        for v in [0.3f32, 1.0, 3.0] {
            assert_eq!(vca.process(-v, 0.7), -vca.process(v, 0.7));
        }
    }
}
