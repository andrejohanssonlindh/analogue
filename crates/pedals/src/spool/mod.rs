//! SPOOL (DK5.2): plays a sound from MIDI notes, pitched without speeding it up.
//!
//! Each note runs a playhead through the sound at SPEED (1 = real time, 0.5 = stretched to
//! twice as long, 0 = frozen, negative = backwards) and reads it with two overlapping
//! grains at the note's pitch. Pitch and time are therefore independent: a low note is not
//! slower, a high note not shorter.
//!
//! The sound is either HELD (the last LENGTH seconds grabbed by CAPTURE, or a sample loaded
//! from the library) or LIVE (whatever is coming in right now, so notes play the input as
//! a harmoniser).
//!
//! FXboard's spool node (refs/fxboard engine/src/nodes/spool.rs) ported: its DSP unchanged,
//! on libm. Its buffers are allocated once, when the pedal is made: the input ring and two
//! sound buffers, one held and one spare (FXboard passed boxed buffers between threads).
//! Notes come from the kit's note calls (the desk's MIDI routing, which has already picked
//! the item's MIDI channel: FXboard's MIDI CH, and the computer keys). A capture is read
//! out through the sample (the face keeps it in the library, `captures` says when); a
//! sample from the library comes in through the sample room, the spare buffer.

pub mod params;
#[cfg(test)]
mod tests;

use crate::{Engine, Pedal};
use alloc::vec;
use alloc::vec::Vec;
use kit::params::ControlInfo;

pub const MAX_SEC: f32 = 12.0;
const VOICES: usize = 8;
/// ROOT's first choice (C1).
const ROOT_LO: f32 = 24.0;

const GRAIN: (f32, f32) = (0.02, 0.3);
const ATTACK: (f32, f32) = (0.001, 2.0);
const RELEASE: (f32, f32) = (0.01, 5.0);
const LENGTH: (f32, f32) = (0.25, MAX_SEC);

/// Buffer size in frames.
pub fn capacity(sr: f32) -> usize {
    (MAX_SEC * sr) as usize + 8
}

#[derive(Clone, Copy, Default)]
struct Grain {
    start: f64,
    age: f64,
}

#[derive(Clone, Copy, PartialEq, Default)]
enum Stage {
    #[default]
    Off,
    Attack,
    Hold,
    Release,
}

#[derive(Clone, Copy, Default)]
struct Voice {
    stage: Stage,
    note: u8,
    vel: f32,
    env: f32,
    ratio: f64,
    /// Playhead in the held sound, in frames.
    pos: f64,
    grains: [Grain; 2],
    /// Started (for stealing the oldest).
    born: u64,
}

pub struct Effect {
    sr: f32,
    ring: [Vec<f32>; 2],
    /// Total frames ever written to the ring.
    w: u64,
    /// The held sound and the spare: `cur` is held, `len[cur]` its length (0 = none).
    bufs: [[Vec<f32>; 2]; 2],
    len: [usize; 2],
    cur: usize,
    voices: [Voice; VOICES],
    root: u8,
    live: bool,
    speed: f32,
    grain: f32,
    attack: f32,
    release: f32,
    mix: f32,
    mix_s: f32,
    length: f32,
    start: f32,
    level: f32,
    clock: u64,
    in_peak: f32,
    last_note: i32,
    captures: u32,
}

fn rem_euclid(x: f64, m: f64) -> f64 {
    let r = libm::fmod(x, m);
    if r < 0.0 { r + m } else { r }
}

#[inline]
fn hermite_wrap(buf: &[f32], len: usize, pos: f64) -> f32 {
    let p = rem_euclid(pos, len as f64);
    let i = p as usize;
    let t = (p - i as f64) as f32;
    let at = |k: usize| buf[k % len];
    let (xm1, x0, x1, x2) = (at(i + len - 1), at(i), at(i + 1), at(i + 2));
    let c1 = 0.5 * (x1 - xm1);
    let c2 = xm1 - 2.5 * x0 + 2.0 * x1 - 0.5 * x2;
    let c3 = 0.5 * (x2 - xm1) + 1.5 * (x0 - x1);
    ((c3 * t + c2) * t + c1) * t + x0
}

impl Effect {
    fn held_len(&self) -> usize {
        self.len[self.cur]
    }

    fn start_note(&mut self, note: u8, vel: u8) {
        if !self.live && self.held_len() == 0 {
            return;
        }
        self.clock += 1;
        // Same note again: restart it. Else a free voice, else the oldest.
        let i = self
            .voices
            .iter()
            .position(|v| v.stage != Stage::Off && v.note == note)
            .or_else(|| self.voices.iter().position(|v| v.stage == Stage::Off))
            .unwrap_or_else(|| {
                (0..VOICES)
                    .min_by_key(|&i| self.voices[i].born)
                    .unwrap_or(0)
            });
        let ratio = libm::pow(2.0, (note as f64 - self.root as f64) / 12.0);
        let g = (self.grain * self.sr) as f64;
        let pos = self.start as f64 * self.held_len() as f64;
        let mut grains = [
            Grain {
                start: pos,
                age: 0.0,
            },
            Grain {
                start: pos,
                age: g * 0.5,
            },
        ];
        if self.live {
            let s = self.live_start(ratio, g);
            grains = [
                Grain { start: s, age: 0.0 },
                Grain {
                    start: s - g * 0.5 * (ratio - 1.0).max(0.0),
                    age: g * 0.5,
                },
            ];
        }
        let old = self.voices[i];
        self.voices[i] = Voice {
            stage: Stage::Attack,
            note,
            vel: vel as f32 / 127.0,
            // A restarted voice rises from where it was, so no click.
            env: if old.stage != Stage::Off {
                old.env
            } else {
                0.0
            },
            ratio,
            pos,
            grains,
            born: self.clock,
        };
        self.last_note = note as i32;
    }

    fn stop_note(&mut self, note: u8) {
        for v in self.voices.iter_mut() {
            if v.note == note && matches!(v.stage, Stage::Attack | Stage::Hold) {
                v.stage = Stage::Release;
            }
        }
    }

    /// Where a LIVE grain starts: as close behind the input as it can read without
    /// overtaking it during the grain.
    fn live_start(&self, ratio: f64, g: f64) -> f64 {
        self.w as f64 - g * (ratio - 1.0).max(0.0) - 4.0
    }

    fn capture(&mut self) {
        let cap = self.ring[0].len();
        let len = ((self.length * self.sr) as usize)
            .clamp(64, cap - 8)
            .min(self.w as usize);
        if len < 64 {
            return;
        }
        let dst = 1 - self.cur;
        let start = (self.w as usize + cap - len) % cap;
        for ch in 0..2 {
            let first = (cap - start).min(len);
            let (ring, buf) = (&self.ring[ch], &mut self.bufs[dst][ch]);
            buf[..first].copy_from_slice(&ring[start..start + first]);
            if first < len {
                buf[first..len].copy_from_slice(&ring[..len - first]);
            }
        }
        self.install(dst, len);
        self.captures = self.captures.wrapping_add(1);
    }

    /// Make buffer `k` (`frames` long) the held sound; the other becomes the spare.
    fn install(&mut self, k: usize, frames: usize) {
        self.len[k] = frames;
        self.cur = k;
        self.len[1 - k] = 0;
    }

    fn clear(&mut self) {
        self.len[self.cur] = 0;
        self.voices.iter_mut().for_each(|v| v.stage = Stage::Off);
    }

    /// Tests: the held sound's length in frames.
    #[cfg(test)]
    fn held(&self) -> usize {
        self.held_len()
    }
}

impl Pedal for Effect {
    const ID: &'static str = "spool";
    const PATCH: &'static [ControlInfo] = &params::PATCH_CONTROLS;
    const PATCH_VERSION: u32 = params::PATCH_VERSION;
    const ACTIONS: &'static [&'static str] = &["capture", "clear"];
    /// FXboard's status: the voices sounding, the input's peak, the held sound's length
    /// (s), the last note (-1 none) and the newest voice's playhead as a fraction of the
    /// sound (-1 none); then the captures so far and the held length in frames (exact).
    const INDICATORS: &'static [&'static str] = &[
        "voices",
        "peak",
        "seconds",
        "last_note",
        "playhead",
        "captures",
        "frames",
    ];
    const SAMPLES: &'static [&'static str] = &["sound"];

    fn new(sample_rate: f32, _seed: u64) -> Option<Self> {
        if !crate::rate_ok(sample_rate) {
            return None;
        }
        let cap = capacity(sample_rate);
        let buf = || [vec![0.0; cap], vec![0.0; cap]];
        Some(Effect {
            sr: sample_rate,
            ring: buf(),
            w: 0,
            bufs: [buf(), buf()],
            len: [0; 2],
            cur: 0,
            voices: [Voice::default(); VOICES],
            root: 60,
            live: false,
            speed: 1.0,
            grain: 0.08,
            attack: 0.005,
            release: 0.4,
            mix: 1.0,
            mix_s: 1.0,
            length: 2.0,
            start: 0.0,
            level: 0.8,
            clock: 0,
            in_peak: 0.0,
            last_note: -1,
            captures: 0,
        })
    }

    fn set(&mut self, i: usize, v: f32) {
        let exp = |(lo, hi): (f32, f32)| lo * libm::powf(hi / lo, v);
        match params::PATCH_CONTROLS[i].id {
            "speed" => self.speed = v.clamp(-4.0, 4.0),
            "source" => self.live = v >= 0.5,
            "root" => self.root = (ROOT_LO + libm::roundf(v)).clamp(0.0, 127.0) as u8,
            "grain" => self.grain = exp(GRAIN).clamp(0.01, 0.5),
            "attack" => self.attack = exp(ATTACK).clamp(0.0005, 10.0),
            "release" => self.release = exp(RELEASE).clamp(0.005, 20.0),
            "length" => self.length = exp(LENGTH).clamp(0.05, MAX_SEC),
            "start" => self.start = v.clamp(0.0, 1.0),
            "mix" => self.mix = v.clamp(0.0, 1.0),
            "level" => self.level = v.clamp(0.0, 2.0),
            _ => {}
        }
    }

    fn action(&mut self, k: usize) {
        match k {
            0 => self.capture(),
            1 => self.clear(),
            _ => {}
        }
    }

    fn note_on(&mut self, note: u8, velocity: u8) {
        self.start_note(note.min(127), velocity.clamp(1, 127));
    }

    fn note_off(&mut self, note: u8) {
        self.stop_note(note);
    }

    fn indicator(&self, k: usize) -> f32 {
        let len = self.held_len();
        match k {
            0 => self.voices.iter().filter(|v| v.stage != Stage::Off).count() as f32,
            1 => self.in_peak,
            2 => len as f32 / self.sr,
            3 => self.last_note as f32,
            4 => self
                .voices
                .iter()
                .filter(|v| v.stage != Stage::Off)
                .max_by_key(|v| v.born)
                .map(|v| {
                    if len > 0 {
                        (v.pos / len as f64) as f32
                    } else {
                        -1.0
                    }
                })
                .unwrap_or(-1.0),
            5 => self.captures as f32,
            6 => len as f32,
            _ => 0.0,
        }
    }

    fn sample_room(&mut self, k: usize, frames: usize) -> Option<[&mut [f32]; 2]> {
        if k != 0 {
            return None;
        }
        let [l, r] = &mut self.bufs[1 - self.cur];
        (frames <= l.len()).then(|| [&mut l[..frames], &mut r[..frames]])
    }

    fn sample_loaded(&mut self, k: usize, frames: usize, _rate: f32) {
        // The face hands over samples at the engine's rate; FXboard ignored shorter ones.
        if k == 0 && frames >= 64 && frames <= self.bufs[0][0].len() {
            self.install(1 - self.cur, frames);
        }
    }

    fn sample(&self, k: usize) -> Option<([&[f32]; 2], f32)> {
        let len = self.held_len();
        (k == 0 && len > 0).then(|| {
            (
                [
                    &self.bufs[self.cur][0][..len],
                    &self.bufs[self.cur][1][..len],
                ],
                self.sr,
            )
        })
    }

    fn process(&mut self, input: [&[f32]; 2], out: [&mut [f32]; 2]) {
        let frames = input[0].len();
        let sr = self.sr;
        let cap = self.ring[0].len();
        let g = (self.grain * sr).max(64.0) as f64;
        let att_step = 1.0 / (self.attack * sr).max(1.0);
        // Release falls 60 dB over the RELEASE time.
        let rel_mul = libm::expf(-6.9 / (self.release * sr).max(1.0));
        let smooth = 1.0 - libm::expf(-1.0 / (0.02 * sr));
        let speed = self.speed as f64;
        let live = self.live;
        let [o0, o1] = out;
        let mut peak = self.in_peak * libm::expf(-(frames as f32) / (0.3 * sr));
        let len = self.held_len();
        let cur = self.cur;

        for i in 0..frames {
            let (dl, dr) = (input[0][i], input[1][i]);
            peak = peak.max(dl.abs()).max(dr.abs());
            let wi = (self.w % cap as u64) as usize;
            self.ring[0][wi] = dl;
            self.ring[1][wi] = dr;
            self.w += 1;

            let mut wl = 0.0f32;
            let mut wr = 0.0f32;
            let filled = (self.w as usize).min(cap);
            let held = &self.bufs[cur];
            for v in self.voices.iter_mut() {
                if v.stage == Stage::Off {
                    continue;
                }
                match v.stage {
                    Stage::Attack => {
                        v.env += att_step;
                        if v.env >= 1.0 {
                            v.env = 1.0;
                            v.stage = Stage::Hold;
                        }
                    }
                    Stage::Release => {
                        v.env *= rel_mul;
                        if v.env < 1e-4 {
                            v.stage = Stage::Off;
                            continue;
                        }
                    }
                    _ => {}
                }
                let mut sl = 0.0;
                let mut sr_ = 0.0;
                for gr in v.grains.iter_mut() {
                    if gr.age >= g {
                        gr.age -= g;
                        gr.start = if live {
                            self.w as f64 - g * (v.ratio - 1.0).max(0.0) - 4.0
                        } else {
                            v.pos
                        };
                    }
                    let x = gr.age / g;
                    let win = libm::sin(core::f64::consts::PI * x);
                    let win = (win * win) as f32;
                    let p = gr.start + gr.age * v.ratio;
                    if live {
                        // Never read what hasn't been written, or what was overwritten.
                        if p < self.w as f64 && p > self.w as f64 - filled as f64 + 4.0 {
                            sl += hermite_wrap(&self.ring[0], cap, p) * win;
                            sr_ += hermite_wrap(&self.ring[1], cap, p) * win;
                        }
                    } else if len > 4 {
                        sl += hermite_wrap(&held[0], len, p) * win;
                        sr_ += hermite_wrap(&held[1], len, p) * win;
                    }
                    gr.age += 1.0;
                }
                if !live && len > 0 {
                    v.pos = rem_euclid(v.pos + speed, len as f64);
                }
                let a = v.env * v.vel;
                wl += sl * a;
                wr += sr_ * a;
            }
            self.mix_s += (self.mix - self.mix_s) * smooth;
            o0[i] = dl * (1.0 - self.mix_s) + wl * self.level * self.mix_s;
            o1[i] = dr * (1.0 - self.mix_s) + wr * self.level * self.mix_s;
        }
        self.in_peak = peak;
    }
}

/// SPOOL with its bypass, as a kit instrument.
pub type Spool = Engine<Effect>;
