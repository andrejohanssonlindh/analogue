//! The EG and the VCA (S2.4, SPEC §1.7–1.8, D-083 rows 15–18).
//!
//! EG: RC segments. The attack runs toward 1.3 × the 7.5 V peak and is cut at the peak;
//! the decay (and release) runs toward 0, its time measured to −40 dB (row 16). Knob
//! tapers are exponential between the maker's nominal ends: attack 1.25 ms–3 s, decay
//! 1.25 ms–7 s (row 15). A (re)trigger starts the attack from the current level.
//! - SUSTAIN ON (ASR): the EG holds at the peak while the gate is high; a note that
//!   overlaps a held one does not retrigger (legato); the release takes the decay time.
//! - SUSTAIN OFF (AD): the decay starts when the attack completes or when the gate falls,
//!   whichever is first; every note retriggers.
//!
//! VCA: linear in volts, gain 1 at +7.5 V; VCA MODE ON is an internal +7.5 V; the VCA CV
//! jack adds 1/7.5 per volt; gain clamped to 0..1.1 (row 17). VOLUME has an audio taper,
//! −40 dB at 10 % of the travel and silent at 0 (row 18).

/// EG peak, volts [SM p.54].
pub const EG_PEAK_V: f32 = 7.5;
/// The attack's RC target as a multiple of the peak (row 16).
pub const ATTACK_TARGET: f32 = 1.3;
pub const ATTACK_MIN_S: f32 = 0.001_25;
pub const ATTACK_MAX_S: f32 = 3.0;
pub const DECAY_MIN_S: f32 = 0.001_25;
pub const DECAY_MAX_S: f32 = 7.0;
/// VCA gain ceiling (row 17).
pub const VCA_MAX_GAIN: f32 = 1.1;

/// Attack time for the knob (0..10), seconds.
#[inline]
pub fn attack_s(knob: f32) -> f32 {
    ATTACK_MIN_S * libm::powf(ATTACK_MAX_S / ATTACK_MIN_S, knob.clamp(0.0, 10.0) / 10.0)
}

/// Decay time for the knob (0..10), seconds to −40 dB.
#[inline]
pub fn decay_s(knob: f32) -> f32 {
    DECAY_MIN_S * libm::powf(DECAY_MAX_S / DECAY_MIN_S, knob.clamp(0.0, 10.0) / 10.0)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Stage {
    Idle,
    Attack,
    Hold,
    Decay,
}

#[derive(Clone, Copy, Debug)]
pub struct Eg {
    rate: f32,
    v: f32,
    stage: Stage,
    gate: bool,
    sustain: bool,
    /// Per-sample pole of the attack and of the decay.
    pa: f32,
    pd: f32,
}

impl Eg {
    pub fn new(rate: f32) -> Self {
        let mut e = Self {
            rate,
            v: 0.0,
            stage: Stage::Idle,
            gate: false,
            sustain: true,
            pa: 0.0,
            pd: 0.0,
        };
        e.set(0.0, 4.5, true);
        e
    }

    /// Times from the knobs (0..10) and the SUSTAIN switch.
    pub fn set(&mut self, attack_knob: f32, decay_knob: f32, sustain: bool) {
        // Attack: from 0 toward 1.3 P, reaching P after the attack time.
        let tau_a = attack_s(attack_knob) / libm::logf(ATTACK_TARGET / (ATTACK_TARGET - 1.0));
        let tau_d = decay_s(decay_knob) / libm::logf(100.0);
        self.pa = libm::expf(-1.0 / (tau_a * self.rate));
        self.pd = libm::expf(-1.0 / (tau_d * self.rate));
        if self.sustain && !sustain && self.stage == Stage::Hold {
            self.stage = Stage::Decay;
        }
        self.sustain = sustain;
    }

    /// The gate rises (a new note) or falls. `legato`: another note was still held.
    pub fn gate(&mut self, on: bool, legato: bool) {
        if on {
            let tied = self.sustain
                && legato
                && self.gate
                && matches!(self.stage, Stage::Attack | Stage::Hold);
            if !tied {
                self.stage = Stage::Attack;
            }
        } else if self.stage != Stage::Idle {
            self.stage = Stage::Decay;
        }
        self.gate = on;
    }

    /// One sample, volts 0..7.5.
    #[inline]
    pub fn step(&mut self) -> f32 {
        match self.stage {
            Stage::Idle => {}
            Stage::Attack => {
                let target = ATTACK_TARGET * EG_PEAK_V;
                self.v = target + (self.v - target) * self.pa;
                if self.v >= EG_PEAK_V {
                    self.v = EG_PEAK_V;
                    self.stage = if self.sustain && self.gate {
                        Stage::Hold
                    } else {
                        Stage::Decay
                    };
                }
            }
            Stage::Hold => {}
            Stage::Decay => {
                self.v *= self.pd;
                if self.v < 1e-6 {
                    self.v = 0.0;
                    self.stage = Stage::Idle;
                }
            }
        }
        self.v
    }

    pub fn level(&self) -> f32 {
        self.v
    }
}

/// VCA gain from the EG (or ON mode's +7.5 V) and the VCA CV jack, 0..1.1.
#[inline]
pub fn vca_gain(on_mode: bool, eg_v: f32, cv: f32) -> f32 {
    let control = if on_mode { EG_PEAK_V } else { eg_v } + cv;
    (control / EG_PEAK_V).clamp(0.0, VCA_MAX_GAIN)
}

/// VOLUME (0..10) as a gain: an audio taper, −40 dB at 10 % of the travel, 1 at full,
/// exactly 0 at 0.
#[inline]
pub fn volume_gain(knob: f32) -> f32 {
    let t = (knob / 10.0).clamp(0.0, 1.0);
    if t <= 0.0 {
        return 0.0;
    }
    // 20 log10(g) = −40 dB × (1 − t) / 0.9 above 10 %; linear to 0 below it.
    let db_at = |t: f32| -40.0 * (1.0 - t) / 0.9;
    if t >= 0.1 {
        libm::powf(10.0, db_at(t) / 20.0)
    } else {
        0.01 * t / 0.1
    }
}
