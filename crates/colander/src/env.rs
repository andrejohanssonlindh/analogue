//! Envelopes and VCA (C2.6, SPEC §1, D-112 rows 15–17, D-115).
//!
//! Two attack-decay envelopes (`dsp::ad_env`), VCF EG and VCA EG, both with the attack
//! lockout and the gate hold, 0..8 V. Triggers, gates and the held state go to both.
//! The VCA is linear: gain = VCA EG + VCA input, clamped to 0..8 V for 0..1, then VOLUME.

use dsp::ad_env::{AdEnv, AdOptions};

/// The envelopes' peak, volts.
pub const EG_PEAK_V: f32 = 8.0;

/// The EG button's states (SPEC §2).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EgMode {
    Off,
    On,
    Held,
}

impl EgMode {
    /// From the control's value (0 Off, 1 On, 2 Held).
    pub fn from_value(v: f32) -> Self {
        match libm::roundf(v) as i32 {
            1 => EgMode::On,
            2 => EgMode::Held,
            _ => EgMode::Off,
        }
    }
}

#[derive(Clone, Debug)]
pub struct Envelopes {
    vcf: AdEnv,
    vca: AdEnv,
}

impl Envelopes {
    pub fn new(sample_rate: f32) -> Self {
        let opts = AdOptions {
            lockout: true,
            gate_hold: true,
        };
        let (mut vcf, mut vca) = (AdEnv::new(sample_rate), AdEnv::new(sample_rate));
        vcf.set_options(opts);
        vca.set_options(opts);
        Self { vcf, vca }
    }

    /// Attack (0 to peak) and decay (peak to 10 %) times, seconds.
    pub fn set_times(&mut self, vcf_attack: f32, vcf_decay: f32, vca_attack: f32, vca_decay: f32) {
        self.vcf.set_attack(vcf_attack);
        self.vcf.set_decay(vcf_decay);
        self.vca.set_attack(vca_attack);
        self.vca.set_decay(vca_decay);
    }

    /// A trigger to both (ignored in an attack and while held).
    pub fn trigger(&mut self) {
        self.vcf.trigger();
        self.vca.trigger();
    }

    /// The gate to both: its rising edge triggers, and it holds the peak while high.
    pub fn gate(&mut self, on: bool) {
        self.vcf.gate(on);
        self.vca.gate(on);
    }

    /// The held state: both rise to the peak and stay there until released.
    pub fn set_held(&mut self, held: bool) {
        self.vcf.set_held(held);
        self.vca.set_held(held);
    }

    /// One sample: (VCF EG, VCA EG), volts.
    #[inline]
    pub fn process(&mut self) -> (f32, f32) {
        (
            self.vcf.process() * EG_PEAK_V,
            self.vca.process() * EG_PEAK_V,
        )
    }
}

/// The VCA and VOLUME: `x` volts at the VCA EG `eg_v` plus the VCA input `input_v`,
/// then the VOLUME gain (0..1).
#[inline]
pub fn vca(x: f32, eg_v: f32, input_v: f32, volume: f32) -> f32 {
    x * ((eg_v + input_v).clamp(0.0, EG_PEAK_V) / EG_PEAK_V) * volume
}
