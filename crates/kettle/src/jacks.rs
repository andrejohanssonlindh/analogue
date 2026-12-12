//! The patch bay's jacks, in spec/kettle/controls.json `jacks` order (tests/controls_map.rs
//! checks the order), and how each input acts (D-065).

/// Inputs.
pub const IN_TRIGGER: usize = 0;
pub const IN_VCA_CV: usize = 1;
pub const IN_VELOCITY: usize = 2;
pub const IN_VCA_DECAY: usize = 3;
pub const IN_EXT_AUDIO: usize = 4;
pub const IN_VCF_DECAY: usize = 5;
pub const IN_NOISE_LEVEL: usize = 6;
pub const IN_VCO_DECAY: usize = 7;
pub const IN_VCF_MOD: usize = 8;
pub const IN_VCO1_CV: usize = 9;
pub const IN_FM_AMOUNT: usize = 10;
pub const IN_VCO2_CV: usize = 11;
pub const IN_TEMPO: usize = 12;
pub const IN_RUN_STOP: usize = 13;
pub const IN_ADV_CLOCK: usize = 14;
pub const INPUTS: usize = 15;

/// Outputs.
pub const OUT_VCA: usize = 0;
pub const OUT_VCA_EG: usize = 1;
pub const OUT_VCF_EG: usize = 2;
pub const OUT_VCO_EG: usize = 3;
pub const OUT_VCO1: usize = 4;
pub const OUT_VCO2: usize = 5;
pub const OUT_TRIGGER: usize = 6;
pub const OUT_VELOCITY: usize = 7;
pub const OUT_PITCH: usize = 8;
pub const OUTPUTS: usize = 9;

/// Ids in index order.
pub const INPUT_IDS: [&str; INPUTS] = [
    "in_trigger",
    "in_vca_cv",
    "in_velocity",
    "in_vca_decay",
    "in_ext_audio",
    "in_vcf_decay",
    "in_noise_level",
    "in_vco_decay",
    "in_vcf_mod",
    "in_vco1_cv",
    "in_fm_amount",
    "in_vco2_cv",
    "in_tempo",
    "in_run_stop",
    "in_adv_clock",
];
pub const OUTPUT_IDS: [&str; OUTPUTS] = [
    "out_vca",
    "out_vca_eg",
    "out_vcf_eg",
    "out_vco_eg",
    "out_vco1",
    "out_vco2",
    "out_trigger",
    "out_velocity",
    "out_pitch",
];

/// Gate and trigger inputs: rising above `GATE_HIGH_V` is an edge; falling below
/// `GATE_LOW_V` re-arms it (D-065).
pub const GATE_HIGH_V: f32 = 2.5;
pub const GATE_LOW_V: f32 = 1.0;
/// Envelope outputs at full level, volts (0..8 V [KV]).
pub const EG_OUT_V: f32 = 8.0;
/// Trigger output: height [KV] and length (about 1 ms [KV]).
pub const TRIGGER_OUT_V: f32 = 5.0;
pub const TRIGGER_OUT_S: f32 = 0.001;
/// Velocity: 5 V = full [KV].
pub const VELOCITY_FULL_V: f32 = 5.0;
/// Unipolar CV inputs (VCA CV, NOISE LEVEL, 1→2 FM AMT, 0..8 V [KV]): 8 V adds the whole
/// knob travel (D-065).
pub const UNIPOLAR_FULL_V: f32 = 8.0;
/// Decay inputs (±5 V [KV]): dial units per volt (D-065).
pub const DECAY_DIAL_PER_V: f32 = 1.0;
/// VCF MOD input: octaves per volt at NOISE / VCF MOD 10 (D-065).
pub const VCF_MOD_OCT_PER_V: f32 = 1.0;

/// Edge detector with hysteresis for a gate input.
#[derive(Clone, Copy, Debug, Default)]
pub struct Gate {
    high: bool,
}

impl Gate {
    /// Feeds one sample; returns `Some(true)` on a rising edge, `Some(false)` on a fall.
    #[inline]
    pub fn edge(&mut self, v: f32) -> Option<bool> {
        if !self.high && v >= GATE_HIGH_V {
            self.high = true;
            Some(true)
        } else if self.high && v <= GATE_LOW_V {
            self.high = false;
            Some(false)
        } else {
            None
        }
    }
}
