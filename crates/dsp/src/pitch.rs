//! Oscillator pitch CVs from the panel: FREQ knobs, OSC B FINE, LO FREQ and KEYBOARD
//! switches (P4.9). Volts at 1 V/octave, 0 V = C0 (D-005); `expconv` turns them into Hz.
//!
//! Knob codes are the stored 0..=120 values (D-007). FREQ: round(code·48/120) semitones,
//! 0–4 V. FINE: 0–1 semitone linear in code. With OSC B LO FREQ on, B SUM gets −7.5 V and
//! the FREQ knob spans 0–9 V linearly in code [S2 2-8; D-017]. With OSC B KEYBOARD off,
//! the keyboard CV does not reach OSC B (D-017).

/// Highest stored knob code (D-007).
pub const MAX_CODE: u8 = 120;
/// FREQ knob range, semitones [S3 2-4; S3 2-5].
pub const FREQ_SEMITONES: u32 = 48;
/// LO FREQ offset into B SUM CV, volts [S2 2-8].
pub const LO_FREQ_OFFSET_V: f32 = -7.5;
/// OSC B FREQ knob span with LO FREQ on, volts [S2 2-8; D-017].
pub const LO_FREQ_KNOB_V: f32 = 9.0;

/// OSC A/B FREQ knob CV in normal range: semitone steps over 4 octaves.
#[inline]
pub fn freq_knob_v(code: u8) -> f32 {
    let code = u32::from(code.min(MAX_CODE));
    let semis = (code * FREQ_SEMITONES * 2 + u32::from(MAX_CODE)) / (2 * u32::from(MAX_CODE));
    semis as f32 / 12.0
}

/// OSC B FINE CV: 0–1 semitone, linear in code.
#[inline]
pub fn fine_v(code: u8) -> f32 {
    f32::from(code.min(MAX_CODE)) / f32::from(MAX_CODE) / 12.0
}

/// OSC B switch settings.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OscBMode {
    pub keyboard: bool,
    pub lo_freq: bool,
}

impl Default for OscBMode {
    fn default() -> Self {
        Self {
            keyboard: true,
            lo_freq: false,
        }
    }
}

/// OSC A pitch CV from the keyboard CV `key_v` and FREQ code (before tune bias and
/// modulation).
#[inline]
pub fn osc_a_cv(key_v: f32, freq_code: u8) -> f32 {
    key_v + freq_knob_v(freq_code)
}

/// OSC B pitch CV from the keyboard CV, FREQ and FINE codes and the switches (before tune
/// bias and modulation).
#[inline]
pub fn osc_b_cv(key_v: f32, freq_code: u8, fine_code: u8, mode: OscBMode) -> f32 {
    let key = if mode.keyboard { key_v } else { 0.0 };
    let knob = if mode.lo_freq {
        LO_FREQ_OFFSET_V + f32::from(freq_code.min(MAX_CODE)) * LO_FREQ_KNOB_V / f32::from(MAX_CODE)
    } else {
        freq_knob_v(freq_code)
    };
    key + knob + fine_v(fine_code)
}

/// OSC B pitch CV from panel knob values (0..10) instead of codes, for smooth knob mode
/// (P9.3): FREQ stays semitone-stepped (rev3 FREQ is stepped in semitones [S3 2-4]); with
/// LO FREQ the FREQ knob and FINE are continuous. With knob = code / 12 this equals
/// `osc_b_cv` to float rounding.
#[inline]
pub fn osc_b_cv_knobs(key_v: f32, freq: f32, fine: f32, mode: OscBMode) -> f32 {
    let key = if mode.keyboard { key_v } else { 0.0 };
    let freq = freq.clamp(0.0, 10.0);
    let knob = if mode.lo_freq {
        LO_FREQ_OFFSET_V + freq * LO_FREQ_KNOB_V / 10.0
    } else {
        freq_knob_v(libm::roundf(freq * 12.0) as u8)
    };
    key + knob + fine.clamp(0.0, 10.0) / 10.0 / 12.0
}

#[cfg(test)]
mod tests {
    use super::*;

    const KBD_OFF: OscBMode = OscBMode {
        keyboard: false,
        lo_freq: false,
    };

    #[test]
    fn freq_knob_is_four_octaves_in_semitones() {
        assert_eq!(freq_knob_v(0), 0.0);
        assert_eq!(freq_knob_v(120), 4.0);
        assert_eq!(freq_knob_v(60), 2.0);
        for c in 0..=MAX_CODE {
            let s = freq_knob_v(c) * 12.0;
            assert!((s - s.round()).abs() < 1e-5);
        }
    }

    #[test]
    fn keyboard_off_ignores_the_key() {
        for key in [0.0, 1.0, 2.5, 5.0] {
            assert_eq!(osc_b_cv(key, 60, 0, KBD_OFF), 2.0);
        }
        assert_eq!(osc_b_cv(3.0, 60, 0, OscBMode::default()), 5.0);
    }

    #[test]
    fn lo_freq_spans_minus_7_5_to_1_5_volts() {
        let lo = OscBMode {
            keyboard: false,
            lo_freq: true,
        };
        assert_eq!(osc_b_cv(5.0, 0, 0, lo), -7.5);
        assert!((osc_b_cv(5.0, 120, 0, lo) - 1.5).abs() < 1e-6);
        assert!((osc_b_cv(0.0, 0, 120, lo) - (-7.5 + 1.0 / 12.0)).abs() < 1e-6);
    }

    #[test]
    fn knob_values_match_codes() {
        for mode in [
            OscBMode::default(),
            KBD_OFF,
            OscBMode {
                keyboard: true,
                lo_freq: true,
            },
        ] {
            for c in 0..=MAX_CODE {
                let k = f32::from(c) / 12.0;
                let a = osc_b_cv(1.25, c, c, mode);
                let b = osc_b_cv_knobs(1.25, k, k, mode);
                assert!((a - b).abs() < 1e-5, "{c} {mode:?}: {a} vs {b}");
            }
        }
        // Between codes: FREQ steps in semitones, FINE and LO FREQ move continuously.
        let m = OscBMode::default();
        assert_eq!(
            osc_b_cv_knobs(0.0, 5.01, 0.0, m),
            osc_b_cv_knobs(0.0, 5.0, 0.0, m)
        );
        assert!(osc_b_cv_knobs(0.0, 5.0, 0.04, m) > osc_b_cv_knobs(0.0, 5.0, 0.0, m));
        let lo = OscBMode {
            keyboard: true,
            lo_freq: true,
        };
        assert!(osc_b_cv_knobs(0.0, 5.01, 0.0, lo) > osc_b_cv_knobs(0.0, 5.0, 0.0, lo));
    }
}
