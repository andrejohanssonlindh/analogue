//! CHORUS (DK3.3): each side runs two short delays (12 to 21 ms) swept by one slow LFO,
//! half a cycle apart, and mixes them with the dry sound. WIDTH moves the right side's
//! LFO up to a quarter cycle away from the left's, so the sides drift apart and the image
//! widens. FXboard's chorus node (refs/fxboard engine/src/nodes/chorus.rs) ported; its
//! delay lines are allocated once, when the pedal is made.

pub mod params;
#[cfg(test)]
mod tests;

use crate::{Engine, Pedal};
use alloc::vec;
use alloc::vec::Vec;
use core::f32::consts::TAU;
use kit::params::ControlInfo;

/// Shortest delay of a voice.
const BASE_MS: f32 = 12.0;
/// How far DEPTH = 1 sweeps it.
const SWING_MS: f32 = 9.0;
const RATE_MIN: f32 = 0.05;
const RATE_MAX: f32 = 8.0;

/// The pedal's effect.
pub struct Effect {
    sr: f32,
    buf: [Vec<f32>; 2],
    mask: usize,
    w: usize,
    phase: f32,
    rate: f32,
    depth: f32,
    depth_sm: f32,
    mix: f32,
    width: f32,
}

impl Effect {
    pub fn set_rate(&mut self, hz: f32) {
        self.rate = hz.clamp(RATE_MIN, RATE_MAX);
    }
    pub fn set_depth(&mut self, v: f32) {
        self.depth = v.clamp(0.0, 1.0);
    }
    pub fn set_mix(&mut self, v: f32) {
        self.mix = v.clamp(0.0, 1.0);
    }
    pub fn set_width(&mut self, v: f32) {
        self.width = v.clamp(0.0, 1.0);
    }

    /// The sound `d` samples ago (fractional, linear in between).
    fn read(&self, ch: usize, d: f32) -> f32 {
        let p = self.w as f32 - d;
        let i = libm::floorf(p);
        let f = p - i;
        let i = i as i64;
        let b = &self.buf[ch];
        let a = b[(i & self.mask as i64) as usize];
        let c = b[((i + 1) & self.mask as i64) as usize];
        a + (c - a) * f
    }
}

impl Pedal for Effect {
    const ID: &'static str = "chorus";
    const PATCH: &'static [ControlInfo] = &params::PATCH_CONTROLS;
    const PATCH_VERSION: u32 = params::PATCH_VERSION;

    fn new(sample_rate: f32, _seed: u64) -> Option<Self> {
        if !(sample_rate.is_finite() && sample_rate >= 1000.0) {
            return None;
        }
        let n = (((BASE_MS + SWING_MS + 2.0) * 0.001 * sample_rate) as usize).next_power_of_two();
        Some(Effect {
            sr: sample_rate,
            buf: [vec![0.0; n], vec![0.0; n]],
            mask: n - 1,
            w: 0,
            phase: 0.0,
            rate: 0.6,
            depth: 0.5,
            depth_sm: 0.5,
            mix: 0.5,
            width: 0.5,
        })
    }
    fn set(&mut self, i: usize, v: f32) {
        match params::PATCH_CONTROLS[i].id {
            "rate" => self.set_rate(RATE_MIN * libm::powf(RATE_MAX / RATE_MIN, v)),
            "depth" => self.set_depth(v),
            "mix" => self.set_mix(v),
            "width" => self.set_width(v),
            _ => {}
        }
    }
    fn process(&mut self, inp: [&[f32]; 2], out: [&mut [f32]; 2]) {
        let sr = self.sr;
        let inc = self.rate / sr;
        let k = 1.0 - libm::expf(-1.0 / (0.02 * sr));
        let ms = 0.001 * sr;
        let [o0, o1] = out;
        for i in 0..inp[0].len() {
            let dry = [inp[0][i], inp[1][i]];
            self.buf[0][self.w] = dry[0];
            self.buf[1][self.w] = dry[1];
            self.depth_sm += (self.depth - self.depth_sm) * k;
            let ph = [self.phase, self.phase + self.width * 0.25];
            let mut wet = [0.0f32; 2];
            for ch in 0..2 {
                for v in 0..2 {
                    let l = 0.5 + 0.5 * libm::sinf(TAU * (ph[ch] + v as f32 * 0.5));
                    let d = (BASE_MS + SWING_MS * self.depth_sm * l) * ms;
                    wet[ch] += 0.5 * self.read(ch, d);
                }
            }
            o0[i] = dry[0] * (1.0 - self.mix) + wet[0] * self.mix;
            o1[i] = dry[1] * (1.0 - self.mix) + wet[1] * self.mix;
            self.w = (self.w + 1) & self.mask;
            self.phase += inc;
            if self.phase >= 1.0 {
                self.phase -= 1.0;
            }
        }
    }
}

/// CHORUS as a kit instrument.
pub type Chorus = Engine<Effect>;
