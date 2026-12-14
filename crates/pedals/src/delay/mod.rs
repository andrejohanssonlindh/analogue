//! DELAY (DK3.4): a stereo echo. TIME sets it in seconds; with SYNC on it follows DIV at
//! the desk transport's tempo instead. Turning TIME (or a tempo change) glides the read
//! point, so the repeats bend in pitch like tape. TONE is a low-pass in the feedback
//! loop, so each repeat is darker than the last. PING-PONG sends the input into the left
//! side only and crosses the loop, so repeats bounce left, right, left. FXboard's delay
//! node (refs/fxboard engine/src/nodes/delay.rs) ported; its 4 s lines are allocated once,
//! when the pedal is made, and its tempo comes from the desk transport each block.

pub mod params;
#[cfg(test)]
mod tests;

use crate::{Engine, Pedal};
use alloc::vec;
use alloc::vec::Vec;
use core::f32::consts::PI;
use kit::params::ControlInfo;
use kit::transport::Transport;

/// Divisions in beats: 1/16, 1/8T, 1/16., 1/8, 1/4T, 1/8., 1/4, 1/4., 1/2.
pub const DIVS: [f32; 9] = [0.25, 1.0 / 3.0, 0.375, 0.5, 2.0 / 3.0, 0.75, 1.0, 1.5, 2.0];
/// Longest delay the buffer holds.
const MAX_SEC: f32 = 4.0;
const TIME_MIN: f32 = 0.01;
const TIME_MAX: f32 = 2.0;

fn soft(x: f32) -> f32 {
    let a = x.abs();
    if a < 0.8 {
        x
    } else {
        x.signum() * (0.8 + 0.2 * libm::tanhf((a - 0.8) / 0.2))
    }
}

/// The pedal's effect.
pub struct Effect {
    sr: f32,
    buf: [Vec<f32>; 2],
    mask: usize,
    w: usize,
    time: f32,
    div: usize,
    sync: bool,
    feedback: f32,
    mix: f32,
    tone: f32,
    pingpong: bool,
    /// The desk transport's tempo (120 until it says otherwise).
    bpm: f32,
    d_sm: f32,
    lp: [f32; 2],
    hp: [f32; 2],
}

impl Effect {
    pub fn set_time(&mut self, s: f32) {
        self.time = s.clamp(TIME_MIN, TIME_MAX);
    }
    pub fn set_div(&mut self, k: usize) {
        self.div = k.min(DIVS.len() - 1);
    }
    pub fn set_sync(&mut self, on: bool) {
        self.sync = on;
    }
    pub fn set_feedback(&mut self, v: f32) {
        self.feedback = v.clamp(0.0, 1.0);
    }
    pub fn set_mix(&mut self, v: f32) {
        self.mix = v.clamp(0.0, 1.0);
    }
    pub fn set_tone(&mut self, v: f32) {
        self.tone = v.clamp(0.0, 1.0);
    }
    pub fn set_pingpong(&mut self, on: bool) {
        self.pingpong = on;
    }

    /// The delay time it is heading for, in seconds.
    pub fn delay_secs(&self) -> f32 {
        let s = if self.sync {
            DIVS[self.div] * 60.0 / self.bpm.max(20.0)
        } else {
            self.time
        };
        s.clamp(0.005, MAX_SEC - 0.01)
    }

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
    const ID: &'static str = "delay";
    const PATCH: &'static [ControlInfo] = &params::PATCH_CONTROLS;
    const PATCH_VERSION: u32 = params::PATCH_VERSION;

    fn new(sample_rate: f32, _seed: u64) -> Option<Self> {
        if !(sample_rate.is_finite() && (1000.0..=384_000.0).contains(&sample_rate)) {
            return None;
        }
        let n = ((MAX_SEC * sample_rate) as usize + 8).next_power_of_two();
        Some(Effect {
            sr: sample_rate,
            buf: [vec![0.0; n], vec![0.0; n]],
            mask: n - 1,
            w: 0,
            time: 0.375,
            div: 5,
            sync: true,
            feedback: 0.4,
            mix: 0.35,
            tone: 0.7,
            pingpong: false,
            bpm: 120.0,
            d_sm: -1.0,
            lp: [0.0; 2],
            hp: [0.0; 2],
        })
    }
    fn set(&mut self, i: usize, v: f32) {
        match params::PATCH_CONTROLS[i].id {
            "time" => self.set_time(TIME_MIN * libm::powf(TIME_MAX / TIME_MIN, v)),
            "div" => self.set_div(libm::roundf(v.max(0.0)) as usize),
            "sync" => self.set_sync(v > 0.5),
            "feedback" => self.set_feedback(v),
            "mix" => self.set_mix(v),
            "tone" => self.set_tone(v),
            "mode" => self.set_pingpong(v > 0.5),
            _ => {}
        }
    }
    fn transport(&mut self, t: &Transport) {
        // FXboard: a board without a tempo counts as 120 BPM.
        self.bpm = if t.bpm > 1.0 { t.bpm } else { 120.0 };
    }
    fn process(&mut self, inp: [&[f32]; 2], out: [&mut [f32]; 2]) {
        let sr = self.sr;
        let target = self.delay_secs() * sr;
        if self.d_sm < 0.0 {
            self.d_sm = target;
        }
        let kd = 1.0 - libm::expf(-1.0 / (0.08 * sr));
        let fc = 800.0 * libm::powf(25.0, self.tone);
        let a_lp = 1.0 - libm::expf(-2.0 * PI * (fc / sr).min(0.45));
        let a_hp = 1.0 - libm::expf(-2.0 * PI * 40.0 / sr);
        let mix_a = self.mix * PI * 0.5;
        let (dry_g, wet_g) = (libm::cosf(mix_a), libm::sinf(mix_a));
        let fbk = self.feedback;
        let [o0, o1] = out;
        for i in 0..inp[0].len() {
            let dry = [inp[0][i], inp[1][i]];
            self.d_sm += (target - self.d_sm) * kd;
            let wet = [self.read(0, self.d_sm), self.read(1, self.d_sm)];
            // Loop: low-pass (TONE), take out DC/rumble, soft-limit.
            let mut lo = [0.0f32; 2];
            for ch in 0..2 {
                self.lp[ch] += (wet[ch] - self.lp[ch]) * a_lp;
                self.hp[ch] += (self.lp[ch] - self.hp[ch]) * a_hp;
                if self.hp[ch].abs() < 1e-20 {
                    self.hp[ch] = 0.0;
                }
                lo[ch] = self.lp[ch] - self.hp[ch];
            }
            let (wl, wr) = if self.pingpong {
                (
                    soft(0.5 * (dry[0] + dry[1]) + lo[1] * fbk),
                    soft(lo[0] * fbk),
                )
            } else {
                (soft(dry[0] + lo[0] * fbk), soft(dry[1] + lo[1] * fbk))
            };
            self.buf[0][self.w] = wl;
            self.buf[1][self.w] = wr;
            self.w = (self.w + 1) & self.mask;
            o0[i] = dry[0] * dry_g + wet[0] * wet_g;
            o1[i] = dry[1] * dry_g + wet[1] * wet_g;
        }
    }
}

/// DELAY as a kit instrument.
pub type Delay = Engine<Effect>;
