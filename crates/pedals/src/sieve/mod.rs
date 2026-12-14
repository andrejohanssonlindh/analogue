//! SIEVE (DK3.2): a resonant state-variable filter (topology-preserving transform, after
//! Andrew Simper / Cytomic), FXboard's filter node (refs/fxboard engine/src/nodes/
//! filter.rs) ported: the same damping law, cutoff smoothing, drive and modes. CUTOFF's
//! knob is log from 20 Hz to 20 kHz (FXboard's "log" curve). Ours: a CUTOFF set before
//! the first block applies at once, so a pedal loaded with its values does not sweep.

pub mod params;
#[cfg(test)]
mod tests;

use crate::{Engine, Pedal};
use kit::params::ControlInfo;

#[derive(Default, Clone, Copy)]
struct Svf {
    ic1: f32,
    ic2: f32,
}

/// The pedal's effect.
pub struct Effect {
    sr: f32,
    cutoff: f32,
    cutoff_smooth: f32,
    reso: f32,
    mode: usize,
    drive: f32,
    mix: f32,
    st: [Svf; 2],
    /// No audio yet: a new CUTOFF applies at once (a pedal loaded with its values starts
    /// there, DK3.2); after that it is smoothed, as FXboard's.
    fresh: bool,
}

const CUTOFF_MIN: f32 = 20.0;
const CUTOFF_MAX: f32 = 20000.0;

impl Effect {
    pub fn set_cutoff(&mut self, hz: f32) {
        self.cutoff = hz.clamp(CUTOFF_MIN, CUTOFF_MAX);
        if self.fresh {
            self.cutoff_smooth = self.cutoff;
        }
    }
    pub fn set_reso(&mut self, v: f32) {
        self.reso = v.clamp(0.0, 1.0);
    }
    pub fn set_drive(&mut self, v: f32) {
        self.drive = v.clamp(0.0, 1.0);
    }
    pub fn set_mix(&mut self, v: f32) {
        self.mix = v.clamp(0.0, 1.0);
    }
}

impl Pedal for Effect {
    const ID: &'static str = "sieve";
    const PATCH: &'static [ControlInfo] = &params::PATCH_CONTROLS;
    const PATCH_VERSION: u32 = params::PATCH_VERSION;

    fn new(sample_rate: f32, _seed: u64) -> Option<Self> {
        if !crate::rate_ok(sample_rate) {
            return None;
        }
        Some(Effect {
            sr: sample_rate,
            cutoff: 1200.0,
            cutoff_smooth: 1200.0,
            reso: 0.3,
            mode: 0,
            drive: 0.0,
            mix: 1.0,
            st: [Svf::default(); 2],
            fresh: true,
        })
    }
    fn set(&mut self, i: usize, v: f32) {
        match params::PATCH_CONTROLS[i].id {
            "cutoff" => self.set_cutoff(CUTOFF_MIN * libm::powf(CUTOFF_MAX / CUTOFF_MIN, v)),
            "reso" => self.set_reso(v),
            "drive" => self.set_drive(v),
            "mix" => self.set_mix(v),
            "mode" => self.mode = libm::roundf(v.clamp(0.0, 2.0)) as usize,
            _ => {}
        }
    }
    fn process(&mut self, inp: [&[f32]; 2], out: [&mut [f32]; 2]) {
        self.fresh = false;
        let sr = self.sr;
        let k = 2.0 - 1.95 * self.reso; // damping: 2 = none, ~0.05 = near self-oscillation
        let smooth = 1.0 - libm::expf(-1.0 / (0.01 * sr));
        let drive = 1.0 + self.drive * 8.0;
        let drive_norm = 1.0 / libm::sqrtf(drive);
        let [o0, o1] = out;
        let mut fc = self.cutoff_smooth;
        for i in 0..inp[0].len() {
            fc += (self.cutoff - fc) * smooth;
            let g = libm::tanf(core::f32::consts::PI * (fc / sr).min(0.49));
            let a1 = 1.0 / (1.0 + g * (g + k));
            let a2 = g * a1;
            let a3 = g * a2;
            for (ch, o) in [(0usize, &mut *o0), (1usize, &mut *o1)] {
                let dry = inp[ch][i];
                let x = if self.drive > 0.0 {
                    libm::tanhf(dry * drive) * drive_norm
                } else {
                    dry
                };
                let s = &mut self.st[ch];
                let v3 = x - s.ic2;
                let v1 = a1 * s.ic1 + a2 * v3;
                let v2 = s.ic2 + a2 * s.ic1 + a3 * v3;
                s.ic1 = 2.0 * v1 - s.ic1;
                s.ic2 = 2.0 * v2 - s.ic2;
                let y = match self.mode {
                    0 => v2,              // low-pass
                    1 => v1 * k,          // band-pass (normalised)
                    _ => x - k * v1 - v2, // high-pass
                };
                o[i] = dry + (y - dry) * self.mix;
            }
        }
        self.cutoff_smooth = fc;
    }
}

/// SIEVE as a kit instrument.
pub type Sieve = Engine<Effect>;
