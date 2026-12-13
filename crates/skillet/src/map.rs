//! Panel units to physical values: the `value` laws of spec/skillet/controls.json.
//! tests/controls_map.rs checks every law against the JSON and against the voice
//! modules that apply them (`vco`, `modsrc`, `eg`, `mods`).

pub use kit::law::{Law, Shape};

const fn law(id: &'static str, at_min: f32, at_max: f32, exp: bool) -> Law {
    Law::new(id, at_min, at_max, exp, 10.0)
}

pub const VCO_FREQ_OCT: Law = law("vco_frequency", -1.1, 1.1, false);
pub const PULSE_WIDTH_PCT: Law = law("vco_pulse_width", 2.0, 98.0, false);
pub const MIX: Law = law("mix", 0.0, 1.0, false);
pub const CUTOFF_HZ: Law = law("vcf_cutoff", 20.0, 20_000.0, true);
pub const RESONANCE: Law = law("vcf_resonance", 0.0, 1.0, false);
/// VOLUME: the kit's audio taper, −40 dB at 10 % (row 18).
pub const VOLUME: Law = law("volume", 0.0, 1.0, false).shaped(Shape::Audio);
pub const GLIDE_S: Law = law("glide", 0.001, 3.0, true);
/// VCO MOD AMOUNT: squared taper (row 4).
pub const VCO_MOD: Law = law("vco_mod_amount", 0.0, 1.0, false).shaped(Shape::Squared);
pub const VCF_MOD: Law = law("vcf_mod_amount", 0.0, 1.0, false);
pub const TEMPO_BPM: Law = law("tempo", 20.0, 300.0, true);
pub const LFO_HZ: Law = law("lfo_rate", 0.1, 350.0, true);
pub const ATTACK_S: Law = law("eg_attack", 0.001_25, 3.0, true);
pub const DECAY_S: Law = law("eg_decay", 0.001_25, 7.0, true);
pub const VC_MIX: Law = law("vc_mix", 0.0, 1.0, false);

/// Every law with the controls that use it, for the JSON check.
pub const LAWS: &[(Law, &[&str])] = &[
    (VCO_FREQ_OCT, &["vco_frequency"]),
    (PULSE_WIDTH_PCT, &["vco_pulse_width"]),
    (MIX, &["mix"]),
    (CUTOFF_HZ, &["vcf_cutoff"]),
    (RESONANCE, &["vcf_resonance"]),
    (VOLUME, &["volume"]),
    (GLIDE_S, &["glide"]),
    (VCO_MOD, &["vco_mod_amount"]),
    (VCF_MOD, &["vcf_mod_amount"]),
    (TEMPO_BPM, &["tempo"]),
    (LFO_HZ, &["lfo_rate"]),
    (ATTACK_S, &["eg_attack"]),
    (DECAY_S, &["eg_decay"]),
    (VC_MIX, &["vc_mix"]),
];
