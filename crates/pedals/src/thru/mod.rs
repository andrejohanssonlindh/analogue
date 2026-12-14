//! Thru (DK3.1): the desk's test pedal. Its input at LEVEL (unity by default): with the
//! footswitch either way the desk's audio passes bit for bit, which proves the pedal kit.

pub mod params;

use crate::{Engine, Pedal};
use kit::params::ControlInfo;

/// The pedal's effect.
pub struct Effect {
    level: f32,
}

impl Pedal for Effect {
    const ID: &'static str = "thru";
    const PATCH: &'static [ControlInfo] = &params::PATCH_CONTROLS;
    const PATCH_VERSION: u32 = params::PATCH_VERSION;

    fn new(sample_rate: f32, _seed: u64) -> Option<Self> {
        if !crate::rate_ok(sample_rate) {
            return None;
        }
        Some(Effect { level: 1.0 })
    }
    fn set(&mut self, i: usize, v: f32) {
        if params::PATCH_CONTROLS[i].id == "level" {
            self.level = v;
        }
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
