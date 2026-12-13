//! The patch bay's jacks, in spec/skillet/controls.json `jacks` order
//! (tests/controls_map.rs checks the order), and the levels they share (SPEC §3).

pub const IN_EXT_AUDIO: usize = 0;
pub const IN_MIX_CV: usize = 1;
pub const IN_VCA_CV: usize = 2;
pub const IN_VCF_CUTOFF: usize = 3;
pub const IN_VCF_RES: usize = 4;
pub const IN_VCO_1V_OCT: usize = 5;
pub const IN_VCO_LIN_FM: usize = 6;
pub const IN_VCO_MOD: usize = 7;
pub const IN_LFO_RATE: usize = 8;
pub const IN_MIX_1: usize = 9;
pub const IN_MIX_2: usize = 10;
pub const IN_VC_MIX_CTRL: usize = 11;
pub const IN_MULT: usize = 12;
pub const IN_GATE: usize = 13;
pub const IN_TEMPO: usize = 14;
pub const IN_RUN_STOP: usize = 15;
pub const IN_RESET: usize = 16;
pub const IN_HOLD: usize = 17;
pub const INPUTS: usize = 18;

pub const OUT_VCA: usize = 0;
pub const OUT_NOISE: usize = 1;
pub const OUT_VCF: usize = 2;
pub const OUT_VCO_SAW: usize = 3;
pub const OUT_VCO_PULSE: usize = 4;
pub const OUT_LFO_TRI: usize = 5;
pub const OUT_LFO_SQ: usize = 6;
pub const OUT_VC_MIX: usize = 7;
pub const OUT_MULT_1: usize = 8;
pub const OUT_MULT_2: usize = 9;
pub const OUT_ASSIGN: usize = 10;
pub const OUT_EG: usize = 11;
pub const OUT_KB: usize = 12;
pub const OUT_GATE: usize = 13;
pub const OUTPUTS: usize = 14;

pub const INPUT_IDS: [&str; INPUTS] = [
    "in_ext_audio",
    "in_mix_cv",
    "in_vca_cv",
    "in_vcf_cutoff",
    "in_vcf_res",
    "in_vco_1v_oct",
    "in_vco_lin_fm",
    "in_vco_mod",
    "in_lfo_rate",
    "in_mix_1",
    "in_mix_2",
    "in_vc_mix_ctrl",
    "in_mult",
    "in_gate",
    "in_tempo",
    "in_run_stop",
    "in_reset",
    "in_hold",
];
pub const OUTPUT_IDS: [&str; OUTPUTS] = [
    "out_vca",
    "out_noise",
    "out_vcf",
    "out_vco_saw",
    "out_vco_pulse",
    "out_lfo_tri",
    "out_lfo_sq",
    "out_vc_mix",
    "out_mult_1",
    "out_mult_2",
    "out_assign",
    "out_eg",
    "out_kb",
    "out_gate",
];

/// GATE in: rising 2.5 V, falling 1.5 V (D-084 row 22).
pub const GATE_HIGH_V: f32 = 2.5;
pub const GATE_LOW_V: f32 = 1.5;
/// GATE out, volts [SM p.54].
pub const GATE_OUT_V: f32 = 5.0;
/// TEMPO, RUN/STOP, RESET and HOLD: high from about +3.2 V [SM p.57] (row 23); low
/// below 2.2 V (hysteresis, D-095).
pub const LOGIC_HIGH_V: f32 = 3.2;
pub const LOGIC_LOW_V: f32 = 2.2;
/// A TEMPO edge counts only when it rises faster than 1 V/ms [SM p.56].
pub const TEMPO_EDGE_V_PER_MS: f32 = 1.0;
/// The TEMPO jack's range: ±5 V, or 0..+5 V with the setup option [SM p.56].
pub fn tempo_frac(v: f32, unipolar: bool) -> f32 {
    if unipolar { v / 5.0 } else { (v + 5.0) / 10.0 }
}

/// A logic input (TEMPO in its clock modes, RUN/STOP, RESET, HOLD).
pub fn logic() -> Gate {
    Gate::new(LOGIC_HIGH_V, LOGIC_LOW_V)
}
/// RESONANCE jack: travel per volt (row 11).
pub const RES_TRAVEL_PER_V: f32 = 0.1;

pub type Gate = kit::gate::Gate;

/// A gate input at Skillet's thresholds.
pub const fn gate() -> Gate {
    Gate::new(GATE_HIGH_V, GATE_LOW_V)
}
