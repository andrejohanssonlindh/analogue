//! The quantizer and the SEQ CV path (W3.4): a stored voltage goes through CV RANGE, then
//! the quantizer [WM p.11, p.36], to the SEQ CV jack and the SEQ AMT sums (SPEC §2).
//!
//! - 16 modes [WM p.38]; the note sets of modes 7, 9, 15 and 16 and the tie rule are
//!   D-117 row 31's. One quantizer serves both sequencers; a new unit ships in Major
//!   [WM p.16].
//! - Scales snap on `kit::quantize` (1 V/oct, nearest degree, ties to the lower).
//! - The root is 0 V plus the MIDI transpose (D-117 row 36), Hang Drum's a 5th below.
//! - CV RANGE is `map::cv_range_gain` (D-117 row 30); the unipolar setting maps the CV
//!   outputs only (D-117 row 32, D-130).

use crate::map;
use kit::quantize::Scale;

/// One quantizer mode: its name, its degrees in cents from the root, and the root's
/// offset from the reference, cents.
#[derive(Clone, Copy, Debug)]
pub struct Mode {
    pub name: &'static str,
    pub degrees: &'static [f32],
    pub root_cents: f32,
}

const fn mode(name: &'static str, degrees: &'static [f32]) -> Mode {
    Mode {
        name,
        degrees,
        root_cents: 0.0,
    }
}

/// The 16 modes in panel order (mode 1 first) [WM p.38].
pub const MODES: [Mode; 16] = [
    mode("Unquantized", &[]),
    mode(
        "Chromatic",
        &[
            0.0, 100.0, 200.0, 300.0, 400.0, 500.0, 600.0, 700.0, 800.0, 900.0, 1000.0, 1100.0,
        ],
    ),
    mode("Major", &[0.0, 200.0, 400.0, 500.0, 700.0, 900.0, 1100.0]),
    mode("Pentatonic", &[0.0, 200.0, 400.0, 700.0, 900.0]),
    mode(
        "Melodic Minor",
        &[0.0, 200.0, 300.0, 500.0, 700.0, 900.0, 1100.0],
    ),
    mode(
        "Harmonic Minor",
        &[0.0, 200.0, 300.0, 500.0, 700.0, 800.0, 1100.0],
    ),
    mode(
        "Diminished 6th",
        &[0.0, 200.0, 400.0, 500.0, 700.0, 800.0, 900.0, 1100.0],
    ),
    mode("Whole Tone", &[0.0, 200.0, 400.0, 600.0, 800.0, 1000.0]),
    mode("Hirajoshi Pentatonic", &[0.0, 200.0, 300.0, 700.0, 800.0]),
    mode("7 Sus 4", &[0.0, 500.0, 700.0, 1000.0]),
    mode("Major 7th", &[0.0, 400.0, 700.0, 1100.0]),
    mode("Major 13th", &[0.0, 200.0, 400.0, 700.0, 900.0, 1100.0]),
    mode("Minor 7th", &[0.0, 300.0, 700.0, 1000.0]),
    mode("Minor 11th", &[0.0, 200.0, 300.0, 500.0, 700.0, 1000.0]),
    Mode {
        name: "Hang Drum",
        degrees: &[0.0, 200.0, 300.0, 500.0, 700.0, 800.0, 1000.0],
        root_cents: -700.0,
    },
    mode("Quads", &[0.0, 300.0, 600.0, 900.0]),
];

/// Mode 3, Major (0-based index).
pub const DEFAULT_MODE: usize = 2;
/// Mode 1, Unquantized (0-based index).
pub const UNQUANTIZED: usize = 0;

/// The root of `mode`, volts, with a transpose of `transpose_v`.
#[inline]
pub fn root_v(mode: usize, transpose_v: f32) -> f32 {
    transpose_v + MODES[mode.min(MODES.len() - 1)].root_cents / kit::quantize::CENTS_PER_V
}

/// `v` on `mode`'s nearest note; mode 1 passes it through and ignores the transpose.
#[inline]
pub fn quantize(mode: usize, v: f32, transpose_v: f32) -> f32 {
    let m = &MODES[mode.min(MODES.len() - 1)];
    if m.degrees.is_empty() {
        return v;
    }
    Scale::octave(m.degrees).quantize(v, root_v(mode, transpose_v))
}

/// A stored voltage through CV RANGE (knob `range_k`), then the quantizer.
#[inline]
pub fn seq_cv(stored_v: f32, range_k: f32, mode: usize, transpose_v: f32) -> f32 {
    quantize(mode, stored_v * map::cv_range_gain(range_k), transpose_v)
}

/// The unipolar CV-out setting's map: −5..+5 V onto 0..+5 V, order kept.
#[inline]
pub fn unipolar(v: f32) -> f32 {
    (v + 5.0) * 0.5
}
