//! The patch bay's jacks, in spec/whisk/controls.json `jacks` order (tests/controls_map.rs
//! checks the order). W2.6: cables are stored and saved with a patch; the jacks take
//! effect with W4.1 (until then every input reads its normal).

pub const INPUTS: usize = 20;
pub const OUTPUTS: usize = 12;

pub const INPUT_IDS: [&str; INPUTS] = [
    "in_vco_1voct",
    "in_mvco_sync",
    "in_mvco_1voct",
    "in_blend",
    "in_vcw",
    "in_fold",
    "in_vcw_vca",
    "in_vcf",
    "in_cutoff",
    "in_vcf_vca",
    "in_umix1",
    "in_umix2",
    "in_eg2_trig",
    "in_clock1",
    "in_bit_flip1",
    "in_clock2",
    "in_bit_flip2",
    "in_midi",
    "in_trigger",
    "in_reset",
];

pub const OUTPUT_IDS: [&str; OUTPUTS] = [
    "out_vca",
    "out_mvco",
    "out_noise",
    "out_mixer",
    "out_eg1",
    "out_eg2",
    "out_umix",
    "out_seq1_cv",
    "out_seq1_trig",
    "out_seq2_cv",
    "out_seq2_trig",
    "out_clock",
];

/// The bay: cables and values driven from outside.
pub type Bay = kit::patchbay::PatchBay<INPUTS, OUTPUTS>;
