//! The patch bay's jacks, in spec/whisk/controls.json `jacks` order (tests/controls_map.rs
//! checks the order). W2.6: cables are stored and saved with a patch. W3.5: the clock and
//! trigger inputs, the sequencer and clock outputs. W4.1: the voice's inputs and outputs
//! with every normal of SPEC §3 (tests/jacks.rs). The audio and CV jacks are read and
//! written at the voice's oversampled rate; the clock and trigger inputs once per output
//! frame.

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

pub const IN_VCO_1VOCT: usize = 0;
pub const IN_MVCO_SYNC: usize = 1;
pub const IN_MVCO_1VOCT: usize = 2;
pub const IN_BLEND: usize = 3;
pub const IN_VCW: usize = 4;
pub const IN_FOLD: usize = 5;
pub const IN_VCW_VCA: usize = 6;
pub const IN_VCF: usize = 7;
pub const IN_CUTOFF: usize = 8;
pub const IN_VCF_VCA: usize = 9;
/// U MIX 1 (RING), U MIX 2.
pub const IN_UMIX: [usize; 2] = [10, 11];
pub const IN_EG2_TRIG: usize = 12;
/// CLOCK 1, CLOCK 2.
pub const IN_CLOCK: [usize; 2] = [13, 15];
/// BIT FLIP 1, BIT FLIP 2.
pub const IN_BIT_FLIP: [usize; 2] = [14, 16];
pub const IN_TRIGGER: usize = 18;
pub const IN_RESET: usize = 19;

pub const OUT_VCA: usize = 0;
pub const OUT_MVCO: usize = 1;
pub const OUT_NOISE: usize = 2;
pub const OUT_MIXER: usize = 3;
pub const OUT_EG1: usize = 4;
pub const OUT_EG2: usize = 5;
pub const OUT_UMIX: usize = 6;
/// SEQ1 CV, SEQ2 CV.
pub const OUT_SEQ_CV: [usize; 2] = [7, 9];
/// SEQ1 TRIG, SEQ2 TRIG.
pub const OUT_SEQ_TRIG: [usize; 2] = [8, 10];
pub const OUT_CLOCK: usize = 11;

/// The bay: cables and values driven from outside.
pub type Bay = kit::patchbay::PatchBay<INPUTS, OUTPUTS>;
