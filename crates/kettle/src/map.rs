//! Panel units to physical values: the `value` laws of spec/kettle/controls.json.
//! A test (tests/controls_map.rs) checks every law here against the JSON, so the JSON
//! stays the single source of truth.

/// Value law of a 0..`max` knob: `at_min` and `at_max` at the ends, exponential or linear.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Law {
    pub id: &'static str,
    pub at_min: f32,
    pub at_max: f32,
    pub exp: bool,
    pub panel_max: f32,
}

impl Law {
    /// Physical value at panel position `k`.
    #[inline]
    pub fn at(&self, k: f32) -> f32 {
        let t = (k / self.panel_max).clamp(0.0, 1.0);
        if self.exp {
            self.at_min * libm::powf(self.at_max / self.at_min, t)
        } else {
            self.at_min + (self.at_max - self.at_min) * t
        }
    }
}

const fn law(id: &'static str, at_min: f32, at_max: f32, exp: bool) -> Law {
    Law {
        id,
        at_min,
        at_max,
        exp,
        panel_max: 10.0,
    }
}

pub const VCO_DECAY_S: Law = law("vco_decay", 0.001, 6.0, true);
pub const VCO_FREQ_HZ: Law = law("vco1_freq", 8.176, 8372.0, true);
pub const VCO_EG_OCT: Law = law("vco1_eg_amount", -5.0, 5.0, false);
pub const FM_DEPTH: Law = law("fm_amount", 0.0, 1.0, false);
pub const LEVEL: Law = law("vco1_level", 0.0, 1.0, false);
pub const CUTOFF_HZ: Law = law("vcf_cutoff", 20.0, 20_000.0, true);
pub const RESONANCE: Law = law("vcf_resonance", 0.0, 1.0, false);
pub const VCF_NOISE_MOD: Law = law("vcf_noise_mod", 0.0, 1.0, false);
pub const VCF_DECAY_S: Law = law("vcf_decay", 0.01, 10.0, true);
pub const VCF_EG_OCT: Law = law("vcf_eg_amount", -8.0, 8.0, false);
pub const VCA_DECAY_S: Law = law("vca_decay", 0.01, 10.0, true);
pub const VOLUME: Law = law("volume", 0.0, 1.0, false);
pub const TEMPO_HZ: Law = law("tempo", 0.7, 700.0, true);
pub const STEP_PITCH_ST: Law = law("pitch_1", -60.0, 60.0, false);
pub const STEP_VELOCITY: Law = law("velocity_1", 0.0, 1.0, false);

/// Every law with the controls that share it, for the JSON check.
pub const LAWS: &[(Law, &[&str])] = &[
    (VCO_DECAY_S, &["vco_decay"]),
    (VCO_FREQ_HZ, &["vco1_freq", "vco2_freq"]),
    (VCO_EG_OCT, &["vco1_eg_amount", "vco2_eg_amount"]),
    (FM_DEPTH, &["fm_amount"]),
    (LEVEL, &["vco1_level", "vco2_level", "noise_level"]),
    (CUTOFF_HZ, &["vcf_cutoff"]),
    (RESONANCE, &["vcf_resonance"]),
    (VCF_NOISE_MOD, &["vcf_noise_mod"]),
    (VCF_DECAY_S, &["vcf_decay"]),
    (VCF_EG_OCT, &["vcf_eg_amount"]),
    (VCA_DECAY_S, &["vca_decay"]),
    (VOLUME, &["volume"]),
    (TEMPO_HZ, &["tempo"]),
    (
        STEP_PITCH_ST,
        &[
            "pitch_1", "pitch_2", "pitch_3", "pitch_4", "pitch_5", "pitch_6", "pitch_7", "pitch_8",
        ],
    ),
    (
        STEP_VELOCITY,
        &[
            "velocity_1",
            "velocity_2",
            "velocity_3",
            "velocity_4",
            "velocity_5",
            "velocity_6",
            "velocity_7",
            "velocity_8",
        ],
    ),
];

/// SEQ PITCH MOD position: where the step pitch goes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PitchRoute {
    pub vco1: bool,
    pub vco2: bool,
}

/// 0 = VCO 1 & 2, 1 = off, 2 = VCO 2 only [KV].
#[inline]
pub fn pitch_route(k: f32) -> PitchRoute {
    match libm::roundf(k) as i32 {
        0 => PitchRoute {
            vco1: true,
            vco2: true,
        },
        1 => PitchRoute {
            vco1: false,
            vco2: false,
        },
        _ => PitchRoute {
            vco1: false,
            vco2: true,
        },
    }
}
