//! Filter cutoff control law (P5.6): the FILT FREQ summer of one voice [SPEC 4.1, 4.2,
//! 4.4]. Volts at 1 V/octave; `filter::cutoff_hz` turns the total into the cutoff
//! parameter (with the self-oscillation trim, D-022). The voice evaluates this per sample,
//! so audio-rate poly-mod reaches the filter coefficients without smoothing.
//!
//! Inputs into the summer:
//! - CUTOFF knob: 0-10 V in 120 steps of one semitone (code / 12 V) [S2 4-11; D-007].
//! - Keyboard CV (C0 = 0 V, D-005) when FILT KBD is on: 100 % tracking [S3 2-7; S2 2-9].
//! - Filter envelope through the ENV AMOUNT VCA, positive only: amount 10 with the envelope
//!   at peak = `ENV_AMOUNT_FULL_OCT` [D-008].
//! - Poly-mod bus (P-MOD FILT, 54.9 kOhm) and wheel-mod bus (FILT MSUM, 13.3 kOhm): depths
//!   from the summing resistors and the provisional bus levels in spec/routing.json
//!   [SD431; SD354; D-008]. tests/python/test_p5_cutoff.py checks these constants
//!   against that file.

/// Highest stored knob code (D-007).
pub const MAX_CODE: u8 = 120;
/// Envelope amount 10, envelope at peak: octaves [D-008].
pub const ENV_AMOUNT_FULL_OCT: f32 = 8.0;
/// Poly-mod bus at its full level (6 V, D-008) into the filter summer: 100 kOhm / 54.9 kOhm.
pub const PMOD_BUS_MAX_V: f32 = 6.0;
pub const PMOD_FILTER_GAIN: f32 = 100.0 / 54.9;
/// Wheel-mod bus at full wheel, LFO at full level (0.55 V, D-008): 100 kOhm / 13.3 kOhm.
pub const WMOD_BUS_MAX_V: f32 = 0.55;
pub const WMOD_FILTER_GAIN: f32 = 100.0 / 13.3;

/// CUTOFF knob CV for a stored code: one semitone per code, 0-10 V.
#[inline]
pub fn cutoff_knob_v(code: u8) -> f32 {
    f32::from(code.min(MAX_CODE)) / 12.0
}

/// Stored code as a panel value (0..10), for `FilterCvIn`.
#[inline]
pub fn code_knob(code: u8) -> f32 {
    cutoff_knob_v(code)
}

/// One voice's filter CV inputs, sampled per audio sample.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct FilterCvIn {
    /// CUTOFF knob, panel units 0..10 (= volts). A stored code c is c / 12 (`code_knob`);
    /// smooth knob mode passes the continuous value (P9.3).
    pub cutoff_knob: f32,
    /// FILT KBD switch.
    pub kbd: bool,
    /// Keyboard CV of the voice, volts (C0 = 0 V).
    pub key_v: f32,
    /// ENV AMOUNT knob, panel units 0..10.
    pub env_amount: f32,
    /// Filter envelope output, 0..1.
    pub env: f32,
    /// Poly-mod bus as a fraction of its full level (-1..1: OSC B is bipolar, the filter
    /// envelope unipolar; the amount knobs are applied by the caller). Applied only
    /// when the poly-mod FILTER destination is on.
    pub pmod: f32,
    /// Wheel-mod bus as a fraction of its full level (-1..1), FILTER destination on.
    pub wmod: f32,
}

/// Total filter CV, volts (1 V/octave).
#[inline]
pub fn filter_cv(i: &FilterCvIn) -> f32 {
    let key = if i.kbd { i.key_v } else { 0.0 };
    let env_amt = i.env_amount.clamp(0.0, 10.0) / 10.0;
    i.cutoff_knob.clamp(0.0, 10.0)
        + key
        + env_amt * i.env.max(0.0) * ENV_AMOUNT_FULL_OCT
        + i.pmod * PMOD_BUS_MAX_V * PMOD_FILTER_GAIN
        + i.wmod * WMOD_BUS_MAX_V * WMOD_FILTER_GAIN
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::filter::{CAL_CV_V, SELF_OSC_TRIM_CENTS, cutoff_hz};

    fn hz_untrimmed(v: f32) -> f32 {
        cutoff_hz(v) / libm::exp2f(SELF_OSC_TRIM_CENTS / 1200.0)
    }

    #[test]
    fn knob_range_and_tracking() {
        let mut i = FilterCvIn::default();
        // CUTOFF 0-10 with KBD off: 8.18 Hz - 8.37 kHz (C-1 to C9) [S2 4-14; controls.json].
        assert!((hz_untrimmed(filter_cv(&i)) - 8.175_799).abs() < 1e-3);
        i.cutoff_knob = code_knob(120);
        assert!((hz_untrimmed(filter_cv(&i)) - 8372.018).abs() < 0.05);
        // Calibration point: CUTOFF CV 2.000 V (code 24), KBD on, A3 (3.75 V) = 5.75 V.
        i.cutoff_knob = code_knob(24);
        i.kbd = true;
        i.key_v = 3.75;
        assert!((filter_cv(&i) - CAL_CV_V).abs() < 1e-6);
        // One octave up the keyboard is one octave of cutoff; KBD off ignores the key.
        i.key_v = 4.75;
        assert!((filter_cv(&i) - CAL_CV_V - 1.0).abs() < 1e-6);
        i.kbd = false;
        assert!((filter_cv(&i) - 2.0).abs() < 1e-6);
    }

    #[test]
    fn envelope_and_mod_depths() {
        let base = FilterCvIn::default();
        let d = |i: FilterCvIn| filter_cv(&i) - filter_cv(&base);
        let full_env = FilterCvIn {
            env_amount: 10.0,
            env: 1.0,
            ..base
        };
        assert!((d(full_env) - 8.0).abs() < 1e-6);
        // Positive only: a negative envelope value adds nothing.
        assert_eq!(
            d(FilterCvIn {
                env: -1.0,
                ..full_env
            }),
            0.0
        );
        // routing.json expected depths: 10.929 and 4.135 octaves.
        assert!((d(FilterCvIn { pmod: 1.0, ..base }) - 10.929).abs() < 5e-3);
        assert!((d(FilterCvIn { wmod: -1.0, ..base }) + 4.135).abs() < 5e-3);
    }
}

/// Cutoff smoother (P8.3, D-038): two one-pole low-passes in series on the cutoff in Hz,
/// at `CUTOFF_SMOOTH_HZ`, run at the filter's own rate. Audio-rate poly-mod with corners
/// (OSC B saw resets, triangle peaks) through the exponential law moves the cutoff over
/// tens of kHz within a sample, and the ladder folds what it makes of that around its
/// Nyquist. Smoothing the cutoff in Hz bounds that; DC gain 1, so static cutoffs are
/// unchanged.
pub const CUTOFF_SMOOTH_HZ: f32 = 10_000.0;

#[derive(Clone, Debug)]
pub struct CutoffSmoother {
    a: f32,
    s1: f32,
    s2: f32,
}

impl CutoffSmoother {
    /// `rate`: the filter's sample rate; `initial_hz`: starting cutoff.
    pub fn new(rate: f32, initial_hz: f32) -> Self {
        let a = 1.0 - libm::expf(-2.0 * core::f32::consts::PI * CUTOFF_SMOOTH_HZ / rate);
        Self {
            a,
            s1: initial_hz,
            s2: initial_hz,
        }
    }

    #[inline]
    pub fn process(&mut self, hz: f32) -> f32 {
        self.s1 += self.a * (hz - self.s1);
        self.s2 += self.a * (self.s1 - self.s2);
        self.s2
    }
}

#[cfg(test)]
mod smoother_tests {
    use super::*;

    /// Static cutoff passes exactly; a 2 kHz modulation loses about 0.3 dB, a 10 kHz one
    /// 6 dB (two poles at 10 kHz).
    #[test]
    fn smoother_response() {
        let mut s = CutoffSmoother::new(192_000.0, 1000.0);
        for _ in 0..1000 {
            assert!((s.process(1000.0) - 1000.0).abs() < 1e-3);
        }
        for (f, db) in [(1920.0f32, -0.31), (10_000.0, -6.0)] {
            let mut s = CutoffSmoother::new(192_000.0, 0.0);
            let mut peak: f32 = 0.0;
            for n in 0..192_000 {
                let y = s.process(libm::sinf(
                    2.0 * core::f32::consts::PI * f * n as f32 / 192_000.0,
                ));
                if n > 96_000 {
                    peak = peak.max(y.abs());
                }
            }
            let got = 20.0 * peak.log10();
            assert!((got - db).abs() < 0.15, "{f} {got}");
        }
    }
}
