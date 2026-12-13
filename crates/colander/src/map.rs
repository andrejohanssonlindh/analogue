//! Panel units to physical values: the `value` laws of spec/colander/controls.json.
//! A test (tests/controls_map.rs) checks every law here against the JSON, so the JSON
//! stays the single source of truth.

pub use kit::law::Law;

const fn law(id: &'static str, at_min: f32, at_max: f32, exp: bool) -> Law {
    Law::new(id, at_min, at_max, exp, 10.0)
}

pub const STEP_FRACTION: Law = law("seq1_step1", -1.0, 1.0, false);
pub const VCO_FREQ_HZ: Law = law("vco1_freq", 261.63, 4186.01, true);
pub const CUTOFF_HZ: Law = law("cutoff", 20.0, 20_000.0, true);
pub const RESONANCE: Law = law("resonance", 0.0, 1.0, false);
pub const VCF_EG_OCT: Law = law("vcf_eg_amount", -8.0, 8.0, false);
pub const VOLUME: Law = law("volume", 0.0, 1.0, false);
pub const TEMPO_HZ: Law = law("tempo", 0.333, 50.0, true);
pub const LEVEL: Law = law("vco1_level", 0.0, 1.0, false);
pub const ATTACK_S: Law = law("vcf_attack", 0.001, 10.0, true);
pub const DECAY_S: Law = law("vcf_decay", 0.005, 10.0, true);

/// Every law with the controls that share it, for the JSON check.
pub const LAWS: &[(Law, &[&str])] = &[
    (
        STEP_FRACTION,
        &[
            "seq1_step1",
            "seq1_step2",
            "seq1_step3",
            "seq1_step4",
            "seq2_step1",
            "seq2_step2",
            "seq2_step3",
            "seq2_step4",
        ],
    ),
    (VCO_FREQ_HZ, &["vco1_freq", "vco2_freq"]),
    (CUTOFF_HZ, &["cutoff"]),
    (RESONANCE, &["resonance"]),
    (VCF_EG_OCT, &["vcf_eg_amount"]),
    (VOLUME, &["volume"]),
    (TEMPO_HZ, &["tempo"]),
    (
        LEVEL,
        &[
            "vco1_level",
            "vco1_sub1_level",
            "vco1_sub2_level",
            "vco2_level",
            "vco2_sub1_level",
            "vco2_sub2_level",
        ],
    ),
    (ATTACK_S, &["vcf_attack", "vca_attack"]),
    (DECAY_S, &["vcf_decay", "vca_decay"]),
];
