//! CEM3340 exponential converter with tracking error, and the TUNE bias table (P4.1).
//!
//! Pitch CV is in volts at the oscillator summing node, 1 V/octave, 0 V = C0 (D-005).
//! [`ExpConverter::hz`] maps CV to frequency. At slop 0 it is exactly
//! `C0_HZ * 2^cv`. Slop scales the non-ideal terms (D-013), each set per oscillator from
//! the voice's [`ToleranceProfile`]:
//! - initial offset and scale error: corrected by TUNE;
//! - bulk emitter resistance: the generator current loses `I * r_e` of base drive, so the
//!   top octaves go flat (significant above 100 uA [S5 p4]); with 1000 pF the current is
//!   `f * 2 * Vcc * C / 3` = 10 nA per Hz [S5 p3; SD431];
//! - leakage current into the timing capacitor: a constant frequency added at the bottom.
//!
//! The comparator delay that also flattens the top octaves [S5 p4] belongs to the saw
//! core's reset time (P4.2), not to the converter. Pin 7 (HI FREQ) is grounded on the
//! voice board, so the chip's own high-frequency compensation is not used [SD431].
//!
//! [`BiasTable`] emulates the TUNE routine [S2 2-19, 2-20]: it measures each oscillator at
//! C3..C9, finds a bias in 14-bit DAC steps by successive approximation, extrapolates
//! C0..C2, and interpolates biases per semitone while playing. `calibrate` takes a
//! measuring function so that it can later tune the full oscillator (converter + core).

use crate::fastmath;
use crate::rng::ToleranceProfile;

/// C0 in Hz: A4 = 440 Hz equal temperament, 57 semitones down (D-005).
pub const C0_HZ: f32 = 16.351_598;
/// Oscillator DAC step: 14-bit DAC, 1/128 semitone [S2 2-8].
pub const DAC_STEP_V: f32 = 1.0 / 1536.0;
/// Octave points of the bias table: C0..C9 [S2 2-19].
pub const BIAS_POINTS: usize = 10;
/// Lowest octave TUNE measures; lower points are extrapolated [S2 2-20].
pub const FIRST_MEASURED_OCTAVE: usize = 3;

/// Generator current per Hz: 2 * Vcc * C_F / 3 with Vcc = 15 V, C_F = 1000 pF [S5 p3; SD431].
pub const AMPS_PER_HZ: f32 = 2.0 * 15.0 * 1.0e-9 / 3.0;
/// Thermal voltage kT/q at 20 C [S5 p3].
pub const V_T: f32 = 0.026;

/// Nominal tracking-error parameters at slop 1 (D-013, provisional).
pub mod nominal {
    /// Initial frequency offset sigma, volts (before TUNE).
    pub const OFFSET_SIGMA_V: f32 = 0.030;
    /// Scale-factor error sigma, fraction (after the SCALE trim).
    pub const SCALE_SIGMA: f32 = 0.002;
    /// Bulk emitter resistance, ohms (-5 cents at 100 uA).
    pub const R_BULK_OHM: f32 = 0.75;
    /// Spread of the bulk resistance, fraction of nominal.
    pub const R_BULK_SPREAD: f32 = 0.2;
    /// Capacitor and switch leakage, amps (about +2 cents at C0).
    pub const I_LEAK_A: f32 = 0.2e-9;
    /// Spread of the leakage, fraction of nominal.
    pub const I_LEAK_SPREAD: f32 = 0.5;
}

/// Tolerance-profile slots used per oscillator: [offset, scale, r_bulk, leak].
/// Oscillator 0 = OSC A, 1 = OSC B. Slots 0..8 of [`ToleranceProfile`] belong here.
pub const SLOTS: [[usize; 4]; 2] = [[0, 1, 2, 3], [4, 5, 6, 7]];

/// One oscillator's exponential converter. Plain data; `hz` does not allocate.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ExpConverter {
    offset_v: f32,
    scale: f32,
    /// r_e * AMPS_PER_HZ / V_T: fractional loss of exponent per Hz.
    k_bulk: f32,
    /// I_leak / AMPS_PER_HZ: frequency added by leakage, Hz.
    f_leak: f32,
}

impl ExpConverter {
    /// The ideal converter: `C0_HZ * 2^cv`.
    pub const IDEAL: Self = Self {
        offset_v: 0.0,
        scale: 1.0,
        k_bulk: 0.0,
        f_leak: 0.0,
    };

    /// Converter for oscillator `osc` (0 = A, 1 = B) of a voice, with every non-ideal
    /// term scaled by `slop` (0 = ideal, 1 = typical, 2 = worn).
    pub fn new(profile: &ToleranceProfile, osc: usize, slop: f32) -> Self {
        use nominal::*;
        let s = SLOTS[osc.min(1)];
        let r_bulk = slop * R_BULK_OHM * (1.0 + profile.offset(s[2], R_BULK_SPREAD)).max(0.0);
        let i_leak = slop * I_LEAK_A * (1.0 + profile.offset(s[3], I_LEAK_SPREAD)).max(0.0);
        Self {
            offset_v: slop * profile.offset(s[0], OFFSET_SIGMA_V),
            scale: 1.0 + slop * profile.offset(s[1], SCALE_SIGMA),
            k_bulk: r_bulk * AMPS_PER_HZ / V_T,
            f_leak: i_leak / AMPS_PER_HZ,
        }
    }

    /// Converter with only the bulk-resistance term (for reports and tests).
    pub fn bulk_only(r_bulk_ohm: f32) -> Self {
        Self {
            k_bulk: r_bulk_ohm * AMPS_PER_HZ / V_T,
            ..Self::IDEAL
        }
    }

    /// Frequency in Hz for a summing-node CV in volts. Never negative.
    #[inline]
    pub fn hz(&self, cv: f32) -> f32 {
        let f = C0_HZ * fastmath::exp2((cv + self.offset_v) * self.scale);
        // exp(-x) to second order; x <= 0.02 below 50 kHz at 1 ohm, error < 1.4e-6.
        let x = self.k_bulk * f;
        (f * (1.0 - x + 0.5 * x * x) + self.f_leak).max(0.0)
    }
}

/// TUNE result for one oscillator: bias in DAC steps at C0..C9.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BiasTable {
    codes: [i32; BIAS_POINTS],
}

impl Default for BiasTable {
    fn default() -> Self {
        Self::ZERO
    }
}

impl BiasTable {
    /// No correction.
    pub const ZERO: Self = Self {
        codes: [0; BIAS_POINTS],
    };

    /// Largest correction the search covers: +/-16 semitones.
    pub const MAX_CODE: i32 = 2048;

    /// Runs TUNE: for octaves C3..C9 finds the bias code whose measured frequency is
    /// closest to the target (binary search on a monotonic oscillator), then extrapolates
    /// C0..C2 linearly from C3 and C4. `measure(cv)` returns the frequency in Hz.
    /// Not for the audio thread (it runs the measuring function ~12 times per point).
    pub fn calibrate(mut measure: impl FnMut(f32) -> f32) -> Self {
        let mut codes = [0i32; BIAS_POINTS];
        for (oct, code) in codes.iter_mut().enumerate().skip(FIRST_MEASURED_OCTAVE) {
            let target = C0_HZ as f64 * libm::exp2(oct as f64);
            let mut at = |c: i32| measure(oct as f32 + c as f32 * DAC_STEP_V) as f64;
            // Largest code with f(code) <= target (successive approximation).
            let (mut lo, mut hi) = (-Self::MAX_CODE, Self::MAX_CODE);
            while hi - lo > 1 {
                let mid = (lo + hi) / 2;
                if at(mid) <= target {
                    lo = mid;
                } else {
                    hi = mid;
                }
            }
            let err = |c: i32, f: f64| (libm::log2(f / target), c);
            let (el, _) = err(lo, at(lo));
            let (eh, _) = err(hi, at(hi));
            *code = if el.abs() <= eh.abs() { lo } else { hi };
        }
        let (c3, c4) = (
            codes[FIRST_MEASURED_OCTAVE],
            codes[FIRST_MEASURED_OCTAVE + 1],
        );
        for (oct, code) in codes.iter_mut().enumerate().take(FIRST_MEASURED_OCTAVE) {
            *code = c3 - (c4 - c3) * (FIRST_MEASURED_OCTAVE - oct) as i32;
        }
        Self { codes }
    }

    /// Bias codes at C0..C9.
    pub fn codes(&self) -> &[i32; BIAS_POINTS] {
        &self.codes
    }

    /// Bias in volts for a computer-side pitch CV (keyboard + knob, volts): interpolated
    /// between octave points per semitone and rounded to a DAC step. CVs outside C0..C9
    /// extrapolate the nearest segment.
    #[inline]
    pub fn bias_v(&self, cv: f32) -> f32 {
        let semis = libm::roundf(cv * 12.0) as i32;
        let oct = (semis.div_euclid(12)).clamp(0, BIAS_POINTS as i32 - 2);
        let frac = (semis - 12 * oct) as f32 / 12.0;
        let (a, b) = (self.codes[oct as usize], self.codes[oct as usize + 1]);
        libm::roundf(a as f32 + (b - a) as f32 * frac) * DAC_STEP_V
    }
}

/// Pitch error in cents of `hz` against equal temperament at `cv` volts above C0.
pub fn cents_error(hz: f32, cv: f32) -> f64 {
    1200.0 * libm::log2(hz as f64 / (C0_HZ as f64 * libm::exp2(cv as f64)))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn semis() -> impl Iterator<Item = f32> {
        (0..=96).map(|s| s as f32 / 12.0)
    }

    #[test]
    fn c0_and_a4_reference() {
        let c = ExpConverter::IDEAL;
        assert!((c.hz(0.0) - 16.3516).abs() < 1e-3);
        assert!((c.hz(4.75) - 440.0).abs() < 2e-3, "{}", c.hz(4.75));
    }

    #[test]
    fn ideal_and_slop0_are_exact_1v_per_octave() {
        let p = ToleranceProfile::generate(9, 2);
        for conv in [ExpConverter::IDEAL, ExpConverter::new(&p, 1, 0.0)] {
            assert_eq!(conv, ExpConverter::IDEAL);
            for cv in semis() {
                assert!(cents_error(conv.hz(cv), cv).abs() < 0.01);
            }
        }
    }

    #[test]
    fn bulk_resistance_goes_flat_at_the_top() {
        let c = ExpConverter::bulk_only(nominal::R_BULK_OHM);
        // 100 uA = 10 kHz: -5 cents by construction (D-013).
        let cv = libm::log2f(10_000.0 / C0_HZ);
        let e = cents_error(c.hz(cv), cv);
        assert!((e + 5.0).abs() < 0.1, "{e}");
        // C3 = 131 Hz = 1.3 uA: -0.065 cents.
        assert!(cents_error(c.hz(3.0), 3.0) > -0.1);
    }

    #[test]
    fn calibrate_ideal_gives_zero_table() {
        let conv = ExpConverter::IDEAL;
        assert_eq!(BiasTable::calibrate(|cv| conv.hz(cv)), BiasTable::ZERO);
        assert_eq!(BiasTable::ZERO.bias_v(5.0), 0.0);
    }

    #[test]
    fn calibrate_corrects_offset_exactly() {
        // A pure offset of 40 DAC steps is corrected to the step at every point.
        let conv = ExpConverter {
            offset_v: 40.0 * DAC_STEP_V,
            ..ExpConverter::IDEAL
        };
        let t = BiasTable::calibrate(|cv| conv.hz(cv));
        assert!(t.codes().iter().all(|&c| c == -40), "{:?}", t.codes());
    }

    #[test]
    fn bias_interpolates_per_semitone_and_extrapolates() {
        let mut t = BiasTable::ZERO;
        t.codes = [0, 0, 0, 0, 12, 24, 24, 24, 24, 36];
        assert_eq!(t.bias_v(3.5), 6.0 * DAC_STEP_V);
        assert_eq!(t.bias_v(4.0), 12.0 * DAC_STEP_V);
        assert_eq!(t.bias_v(10.0), 48.0 * DAC_STEP_V);
        assert_eq!(t.bias_v(-1.0), 0.0);
    }

    #[test]
    fn same_seed_same_converter() {
        let p = ToleranceProfile::generate(77, 3);
        assert_eq!(ExpConverter::new(&p, 0, 1.0), ExpConverter::new(&p, 0, 1.0));
        assert_ne!(ExpConverter::new(&p, 0, 1.0), ExpConverter::new(&p, 1, 1.0));
    }
}
