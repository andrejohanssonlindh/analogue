//! Thru (DK3.1): the desk's test pedal. Its input at LEVEL (unity by default): with the
//! footswitch either way the desk's audio passes bit for bit, which proves the pedal kit.
//! It also holds one sample slot of 10 s (at 48 kHz) that it only keeps (DK4.2), which
//! proves the sample hand-over: what the page puts in reads back bit for bit.

pub mod params;

use crate::{Engine, Pedal};
use alloc::vec;
use alloc::vec::Vec;
use kit::params::ControlInfo;

/// The sample slot's room, in frames.
pub const SAMPLE_FRAMES: usize = 480_000;

/// The pedal's effect.
pub struct Effect {
    level: f32,
    sample: [Vec<f32>; 2],
    frames: usize,
    rate: f32,
}

impl Pedal for Effect {
    const ID: &'static str = "thru";
    const PATCH: &'static [ControlInfo] = &params::PATCH_CONTROLS;
    const PATCH_VERSION: u32 = params::PATCH_VERSION;
    const SAMPLES: &'static [&'static str] = &["sample"];

    fn new(sample_rate: f32, _seed: u64) -> Option<Self> {
        if !crate::rate_ok(sample_rate) {
            return None;
        }
        Some(Effect {
            level: 1.0,
            sample: [vec![0.0; SAMPLE_FRAMES], vec![0.0; SAMPLE_FRAMES]],
            frames: 0,
            rate: 0.0,
        })
    }
    fn set(&mut self, i: usize, v: f32) {
        if params::PATCH_CONTROLS[i].id == "level" {
            self.level = v;
        }
    }
    fn sample_room(&mut self, k: usize, frames: usize) -> Option<[&mut [f32]; 2]> {
        if k != 0 || frames > SAMPLE_FRAMES {
            return None;
        }
        let [l, r] = &mut self.sample;
        Some([&mut l[..frames], &mut r[..frames]])
    }
    fn sample_loaded(&mut self, _k: usize, frames: usize, rate: f32) {
        (self.frames, self.rate) = (frames, rate);
    }
    fn sample(&self, k: usize) -> Option<([&[f32]; 2], f32)> {
        (k == 0 && self.frames > 0).then(|| {
            let n = self.frames;
            ([&self.sample[0][..n], &self.sample[1][..n]], self.rate)
        })
    }
    fn process(&mut self, inp: [&[f32]; 2], out: [&mut [f32]; 2]) {
        let g = self.level;
        for (x, o) in inp.into_iter().zip(out) {
            for (a, b) in x.iter().zip(o.iter_mut()) {
                *b = a * g;
            }
        }
    }
}

/// Thru as a kit instrument.
pub type Thru = Engine<Effect>;
