//! Panel units to physical values: the `value` laws of spec/whisk/controls.json (D-116,
//! D-117). A test (tests/controls_map.rs) checks every law here against the JSON, so the
//! JSON stays the single source of truth.

pub use kit::law::{Law, Shape};

const fn law(id: &'static str, at_min: f32, at_max: f32, exp: bool) -> Law {
    Law::new(id, at_min, at_max, exp, 10.0)
}

pub const VCO_HZ: Law = law("vco_freq", 20.0, 5000.0, true);
pub const MOD_HZ: Law = law("mod_vco_freq", 0.05, 1300.0, true);
/// EG1 (or the FOLD / CUTOFF jack) amounts, V/V (bipolar).
pub const EG_AMT: Law = law("vco_eg1_amt", -1.0, 1.0, false);
/// SEQ amounts, V/V.
pub const SEQ_AMT: Law = law("vco_seq1_amt", 0.0, 1.0, false);
/// Thru-zero FM index (peak deviation over the carrier).
pub const FM_INDEX: Law = law("fm_amt", 0.0, 5.0, false);
/// Mixer channel gain: 0 / 1 / 4 at CCW / noon / CW (D-116 row 9).
pub const LEVEL: Law = law("vco_level", 0.0, 4.0, false).shaped(Shape::Squared);
/// NOISE TONE −1..1: −6 dB/oct at −1, white at 0, +3 dB/oct at +1 (D-116 row 8).
pub const NOISE_TILT: Law = law("noise_tone", -1.0, 1.0, false);
/// The folder's gain g in A·sin(g·(x + bias)/A) (D-116 row 10).
pub const FOLD_GAIN: Law = law("fold", 1.0, 32.0, true);
pub const BIAS_V: Law = law("bias", -2.5, 2.5, false);
pub const CUTOFF_HZ: Law = law("cutoff", 20.0, 20_000.0, true);
pub const Q: Law = law("resonance", 0.5, 12.0, true);
/// 0..1 fractions: FILTER MODE, BLEND, EG TRIG MIX, VOLUME, U MIX 1 LVL, CV RANGE's t.
pub const FRACTION: Law = law("filter_mode", 0.0, 1.0, false);
pub const TEMPO_HZ: Law = law("tempo", 0.5, 40.0, true);
pub const CORRUPT_P: Law = law("corrupt_1", 0.0, 0.5, false);
pub const DECAY_S: Law = law("eg1_decay", 0.01, 6.0, true);

/// Every law with the controls that share it, for the JSON check.
pub const LAWS: &[(Law, &[&str])] = &[
    (VCO_HZ, &["vco_freq"]),
    (MOD_HZ, &["mod_vco_freq"]),
    (
        EG_AMT,
        &[
            "vco_eg1_amt",
            "mod_vco_eg1_amt",
            "fold_eg1_amt",
            "cutoff_eg1_amt",
        ],
    ),
    (
        SEQ_AMT,
        &[
            "vco_seq1_amt",
            "mod_vco_seq2_amt",
            "fold_seq1_amt",
            "cutoff_seq2_amt",
        ],
    ),
    (FM_INDEX, &["fm_amt"]),
    (
        LEVEL,
        &["vco_level", "noise_level", "ring_level", "mod_vco_level"],
    ),
    (NOISE_TILT, &["noise_tone"]),
    (FOLD_GAIN, &["fold"]),
    (BIAS_V, &["bias"]),
    (CUTOFF_HZ, &["cutoff"]),
    (Q, &["resonance"]),
    (
        FRACTION,
        &[
            "filter_mode",
            "blend",
            "eg_trig_mix",
            "volume",
            "umix1_level",
            "seq1_cv_range",
            "seq2_cv_range",
        ],
    ),
    (TEMPO_HZ, &["tempo"]),
    (CORRUPT_P, &["corrupt_1", "corrupt_2"]),
    (DECAY_S, &["eg1_decay", "eg2_decay"]),
];

/// CORRUPT at knob `k` (0..10): (value-change probability of an on bit, flip
/// probability), D-117 row 26: 0.05·k, and 0.1·(k − 5) from noon.
#[inline]
pub fn corrupt_probabilities(k: f32) -> (f32, f32) {
    let k = k.clamp(0.0, 10.0);
    (CORRUPT_P.at(k), (0.1 * (k - 5.0)).max(0.0))
}

/// MIDI clock ticks per step for divisions 1..16 (D-117 row 35), and the default (6).
pub const MIDI_TICKS_PER_STEP: [u8; 16] = [96, 72, 48, 36, 32, 24, 18, 16, 12, 9, 8, 6, 4, 3, 2, 1];
pub const MIDI_DEFAULT_DIVISION: usize = 11;

/// CV RANGE at knob `k` (0..10): the stored voltage's gain t^1.5, t = k/10 (D-117 row 30).
#[inline]
pub fn cv_range_gain(k: f32) -> f32 {
    let t = FRACTION.at(k).clamp(0.0, 1.0);
    t * libm::sqrtf(t)
}

/// NOISE TONE's tilt (−1..1) as dB per octave, linear over each half (D-116 row 8).
#[inline]
pub fn tilt_db_per_oct(t: f32) -> f32 {
    let t = t.clamp(-1.0, 1.0);
    if t < 0.0 { 6.0 * t } else { 3.0 * t }
}
