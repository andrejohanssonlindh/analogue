//! REVERB (DK3.3): a feedback delay network. The input is blurred by three allpasses per
//! side, then fed into eight delay lines (30 to 75 ms at SIZE noon) that feed back into
//! each other through a Hadamard matrix. Each line loses just enough per pass that the
//! tail falls 60 dB in DECAY seconds, whatever SIZE is, and a low-pass in the loop
//! (DAMPING) makes the highs die first, as in a real room. FXboard's reverb node
//! (refs/fxboard engine/src/nodes/reverb.rs) ported; its lines are allocated once, when
//! the pedal is made. Ours (D-159): the lines read with Hermite interpolation and
//! DAMPING 0 has no loop filter, so the mid-band tail keeps to DECAY in any SIZE.

pub mod params;
#[cfg(test)]
mod tests;

use crate::{Engine, Pedal};
use alloc::vec;
use alloc::vec::Vec;
use core::f32::consts::PI;
use kit::params::ControlInfo;

const LINES: usize = 8;
/// Line lengths at SIZE noon (scale 1).
const LINE_MS: [f32; LINES] = [31.7, 37.1, 41.9, 47.3, 53.3, 59.9, 67.1, 73.7];
/// SIZE 0 and 1 scale the lines by these.
const MIN_SCALE: f32 = 0.35;
const MAX_SCALE: f32 = 2.2;
/// Input diffusion allpasses per side; different so the sides decorrelate.
const DIFF_MS: [[f32; 3]; 2] = [[4.3, 7.9, 11.3], [4.9, 8.5, 12.1]];
const DECAY_MIN: f32 = 0.2;
const DECAY_MAX: f32 = 20.0;

struct Line {
    buf: Vec<f32>,
    mask: usize,
    w: usize,
}

impl Line {
    fn new(n: usize) -> Self {
        let n = n.next_power_of_two();
        Line {
            buf: vec![0.0; n],
            mask: n - 1,
            w: 0,
        }
    }
    /// The sound `d` samples ago, between samples by 4-point Hermite interpolation (ours,
    /// D-159: FXboard's linear reads lose about 0.02 dB a pass at 1 kHz, which shortened
    /// the mid-band decay by up to 14 % in a small room).
    fn read(&self, d: f32) -> f32 {
        let p = self.w as f32 - d;
        let i = libm::floorf(p);
        let f = p - i;
        let i = i as i64;
        let m = self.mask as i64;
        let at = |k: i64| self.buf[((i + k) & m) as usize];
        let (xm1, x0, x1, x2) = (at(-1), at(0), at(1), at(2));
        let c1 = 0.5 * (x1 - xm1);
        let c2 = xm1 - 2.5 * x0 + 2.0 * x1 - 0.5 * x2;
        let c3 = 0.5 * (x2 - xm1) + 1.5 * (x0 - x1);
        ((c3 * f + c2) * f + c1) * f + x0
    }
    fn write(&mut self, x: f32) {
        self.buf[self.w] = x;
        self.w = (self.w + 1) & self.mask;
    }
}

/// Schroeder allpass of a fixed length.
struct Allpass {
    buf: Vec<f32>,
    i: usize,
}

impl Allpass {
    fn tick(&mut self, x: f32, g: f32) -> f32 {
        let d = self.buf[self.i];
        let v = x + g * d;
        self.buf[self.i] = v;
        self.i = if self.i + 1 == self.buf.len() {
            0
        } else {
            self.i + 1
        };
        d - g * v
    }
}

/// In-place 8-point Hadamard transform, scaled to keep energy.
fn hadamard(x: &mut [f32; LINES]) {
    let mut h = 1;
    while h < LINES {
        for i in (0..LINES).step_by(h * 2) {
            for j in i..i + h {
                let (a, b) = (x[j], x[j + h]);
                x[j] = a + b;
                x[j + h] = a - b;
            }
        }
        h *= 2;
    }
    let s = 1.0 / libm::sqrtf(LINES as f32);
    for v in x.iter_mut() {
        *v *= s;
    }
}

/// The pedal's effect.
pub struct Effect {
    sr: f32,
    lines: [Line; LINES],
    diff: [[Allpass; 3]; 2],
    lp: [f32; LINES],
    size: f32,
    scale_sm: f32,
    decay: f32,
    damping: f32,
    mix: f32,
}

impl Effect {
    pub fn set_size(&mut self, v: f32) {
        self.size = v.clamp(0.0, 1.0);
    }
    pub fn set_decay(&mut self, s: f32) {
        self.decay = s.clamp(DECAY_MIN, DECAY_MAX);
    }
    pub fn set_damping(&mut self, v: f32) {
        self.damping = v.clamp(0.0, 1.0);
    }
    pub fn set_mix(&mut self, v: f32) {
        self.mix = v.clamp(0.0, 1.0);
    }
    fn scale(&self) -> f32 {
        MIN_SCALE * libm::powf(MAX_SCALE / MIN_SCALE, self.size)
    }
}

impl Pedal for Effect {
    const ID: &'static str = "reverb";
    const PATCH: &'static [ControlInfo] = &params::PATCH_CONTROLS;
    const PATCH_VERSION: u32 = params::PATCH_VERSION;

    fn new(sample_rate: f32, _seed: u64) -> Option<Self> {
        if !(sample_rate.is_finite() && sample_rate >= 1000.0) {
            return None;
        }
        let ms = 0.001 * sample_rate;
        let lines = core::array::from_fn(|j| Line::new((LINE_MS[j] * MAX_SCALE * ms) as usize + 4));
        let ap = |side: usize| {
            core::array::from_fn(|k| Allpass {
                buf: vec![0.0; ((DIFF_MS[side][k] * ms) as usize).max(1)],
                i: 0,
            })
        };
        let mut r = Effect {
            sr: sample_rate,
            lines,
            diff: [ap(0), ap(1)],
            lp: [0.0; LINES],
            size: 0.5,
            scale_sm: 0.0,
            decay: 2.5,
            damping: 0.4,
            mix: 0.35,
        };
        r.scale_sm = r.scale();
        Some(r)
    }
    fn set(&mut self, i: usize, v: f32) {
        match params::PATCH_CONTROLS[i].id {
            "size" => self.set_size(v),
            "decay" => self.set_decay(DECAY_MIN * libm::powf(DECAY_MAX / DECAY_MIN, v)),
            "damping" => self.set_damping(v),
            "mix" => self.set_mix(v),
            _ => {}
        }
    }
    fn process(&mut self, inp: [&[f32]; 2], out: [&mut [f32]; 2]) {
        let sr = self.sr;
        let ms = 0.001 * sr;
        // SIZE glides (a quick change would sound like a pitch bend).
        let target = self.scale();
        let ks = 1.0 - libm::expf(-1.0 / (0.15 * sr));
        // Loss per pass, for the lengths at the start of this block.
        let mut g = [0.0f32; LINES];
        for j in 0..LINES {
            let len = LINE_MS[j] * self.scale_sm * ms;
            g[j] = libm::powf(10.0, -3.0 * len / (self.decay * sr));
        }
        // DAMPING's loop low-pass: FXboard's law (18 kHz down to 540 Hz), its coefficient
        // scaled so DAMPING 0 is no filter at all (ours, D-159: else it alone shortens the
        // mid-band decay of a small room by about 0.5 dB a second).
        let coef = |fc: f32| 1.0 - libm::expf(-2.0 * PI * (fc / sr).min(0.45));
        let a_lp = (coef(18000.0 * libm::powf(0.03, self.damping)) / coef(18000.0)).min(1.0);
        let mix_a = self.mix * PI * 0.5;
        let (dry_g, wet_g) = (libm::cosf(mix_a), libm::sinf(mix_a));
        let [o0, o1] = out;
        for i in 0..inp[0].len() {
            let dry = [inp[0][i], inp[1][i]];
            self.scale_sm += (target - self.scale_sm) * ks;
            let mut x = dry;
            for side in 0..2 {
                for ap in self.diff[side].iter_mut() {
                    x[side] = ap.tick(x[side], 0.6);
                }
            }
            let mut y = [0.0f32; LINES];
            for j in 0..LINES {
                let d = self.lines[j].read(LINE_MS[j] * self.scale_sm * ms);
                self.lp[j] += (d - self.lp[j]) * a_lp;
                if self.lp[j].abs() < 1e-20 {
                    self.lp[j] = 0.0;
                }
                y[j] = d;
            }
            let wl = 0.6 * (y[0] - y[2] + y[4] - y[6]);
            let wr = 0.6 * (y[1] - y[3] + y[5] - y[7]);
            let mut fb = [0.0f32; LINES];
            for j in 0..LINES {
                fb[j] = self.lp[j] * g[j];
            }
            hadamard(&mut fb);
            for j in 0..LINES {
                let inj = if j % 2 == 0 { x[0] } else { x[1] };
                self.lines[j].write(fb[j] + 0.35 * inj);
            }
            o0[i] = dry[0] * dry_g + wl * wet_g;
            o1[i] = dry[1] * dry_g + wr * wet_g;
        }
    }
}

/// REVERB as a kit instrument.
pub type Reverb = Engine<Effect>;
