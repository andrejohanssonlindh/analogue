//! The patch bay's jacks, in spec/colander/controls.json `jacks` order
//! (tests/controls_map.rs checks the order). C2.7: cables are stored and saved with a
//! patch; the jacks take effect with C4.1 (until then every input reads its normal).

pub const INPUTS: usize = 17;
pub const OUTPUTS: usize = 15;

pub const INPUT_IDS: [&str; INPUTS] = [
    "in_vco1",
    "in_vco1_sub",
    "in_vco1_pwm",
    "in_vca",
    "in_vco2",
    "in_vco2_sub",
    "in_vco2_pwm",
    "in_cutoff",
    "in_play",
    "in_reset",
    "in_trigger",
    "in_rhythm1",
    "in_rhythm2",
    "in_rhythm3",
    "in_rhythm4",
    "in_midi",
    "in_clock",
];

pub const OUTPUT_IDS: [&str; OUTPUTS] = [
    "out_vca",
    "out_vco1",
    "out_vco1_sub1",
    "out_vco1_sub2",
    "out_vca_eg",
    "out_vco2",
    "out_vco2_sub1",
    "out_vco2_sub2",
    "out_vcf_eg",
    "out_seq1",
    "out_seq1_clk",
    "out_seq2",
    "out_seq2_clk",
    "out_clock",
    "out_trigger",
];

/// The bay: cables and values driven from outside.
pub type Bay = kit::patchbay::PatchBay<INPUTS, OUTPUTS>;
