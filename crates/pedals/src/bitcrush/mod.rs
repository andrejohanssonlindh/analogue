//! BITCRUSH (DK3.2): fewer bits and a lower sample rate, FXboard's bitcrush node (refs/
//! fxboard engine/src/nodes/bitcrush.rs) ported. BITS rounds every sample to 2^(BITS−1)
//! steps each side of zero (fractional settings sweep smoothly). The steps are measured
//! against the input's own level (a peak follower, held steady through each block), not
//! against full scale: otherwise at low BITS anything quieter than half a step rounds to
//! zero and the sound cuts out. RATE holds each sample until the next tick of its own
//! clock, with no filtering, so high notes fold back down as aliasing.
//!
//! RAW (FXboard's RAW CRUSH, the same node there) fixes the steps to full scale: much
//! harsher on normal levels, and at low BITS quiet parts round to silence.

pub mod params;
#[cfg(test)]
mod tests;

use crate::{Engine, Pedal};
use kit::params::ControlInfo;

/// The pedal's effect.
pub struct Effect {
    sr: f32,
    bits: f32,
    rate: f32,
    mix: f32,
    acc: f32,
    hold: [f32; 2],
    /// Input level the steps are scaled to (full scale = 1 step per side at 1 bit).
    env: f32,
    /// Steps follow the input level, or are fixed to full scale (RAW).
    follow: bool,
}

/// Below this the input counts as silence (about −100 dB).
const ENV_FLOOR: f32 = 1e-5;
const RATE_MIN: f32 = 100.0;
const RATE_MAX: f32 = 48000.0;

impl Effect {
    pub fn set_bits(&mut self, v: f32) {
        self.bits = v.clamp(1.0, 16.0);
    }
    pub fn set_rate(&mut self, hz: f32) {
        self.rate = hz.clamp(RATE_MIN, RATE_MAX);
    }
    pub fn set_mix(&mut self, v: f32) {
        self.mix = v.clamp(0.0, 1.0);
    }
    pub fn set_raw(&mut self, raw: bool) {
        self.follow = !raw;
    }
}

impl Pedal for Effect {
    const ID: &'static str = "bitcrush";
    const PATCH: &'static [ControlInfo] = &params::PATCH_CONTROLS;
    const PATCH_VERSION: u32 = params::PATCH_VERSION;

    fn new(sample_rate: f32, _seed: u64) -> Option<Self> {
        if !crate::rate_ok(sample_rate) {
            return None;
        }
        Some(Effect {
            sr: sample_rate,
            bits: 8.0,
            rate: 8000.0,
            mix: 1.0,
            acc: 1.0,
            hold: [0.0; 2],
            env: 0.0,
            follow: true,
        })
    }
    fn set(&mut self, i: usize, v: f32) {
        match params::PATCH_CONTROLS[i].id {
            "bits" => self.set_bits(v),
            "rate" => self.set_rate(RATE_MIN * libm::powf(RATE_MAX / RATE_MIN, v)),
            "mix" => self.set_mix(v),
            "raw" => self.set_raw(v > 0.5),
            _ => {}
        }
    }
    fn process(&mut self, inp: [&[f32]; 2], out: [&mut [f32]; 2]) {
        let n = inp[0].len();
        // Level: this block's peak at once, falling over ~0.1 s after it (fast enough to
        // follow a decaying note down, so its tail is not cut short).
        let blk = inp[0][..n]
            .iter()
            .chain(&inp[1][..n])
            .fold(0.0f32, |m, v| m.max(v.abs()));
        self.env = blk.max(self.env * libm::expf(-(n as f32) / (0.1 * self.sr)));
        let scale = if self.follow {
            self.env.max(ENV_FLOOR)
        } else {
            1.0
        };
        let q = libm::powf(2.0, self.bits - 1.0) / scale;
        let inc = (self.rate / self.sr).min(1.0);
        let [o0, o1] = out;
        for i in 0..n {
            let dry = [inp[0][i], inp[1][i]];
            self.acc += inc;
            if self.acc >= 1.0 {
                self.acc -= 1.0;
                for ch in 0..2 {
                    self.hold[ch] = libm::roundf(dry[ch] * q) / q;
                }
            }
            let wet = self.hold;
            o0[i] = dry[0] * (1.0 - self.mix) + wet[0] * self.mix;
            o1[i] = dry[1] * (1.0 - self.mix) + wet[1] * self.mix;
        }
    }
}

/// BITCRUSH as a kit instrument.
pub type Bitcrush = Engine<Effect>;
