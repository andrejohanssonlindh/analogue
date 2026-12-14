//! CRUMB (DK9): a granular looper after the user's own pedal (its owner's manual, source
//! GL in spec/pedals/sources.md). The manual says what each part does in a line; every
//! algorithm here is ours (D-173).
//!
//! The input runs into a stereo history (16 s). The effect's loopers take short pieces of
//! it and play them as grains: a piece of `seg` source frames read at a speed (½ to 4,
//! backwards with FWD/REV) under a contour (SHAPE). A clock at the tempo (the desk's with
//! SYNC, else TAP or TIME in TEMPO mode) ticks once per subdivision (TIME), and each tick
//! the effect decides what plays. HOLD stops the history at the last bar, so the loopers
//! keep taking pieces of it. After the effect: pitch modulation (MOD DEPTH, MOD RATE), the
//! reverb (SPACE, four modes, the REVERB pedal's network), a resonant low-pass at the end
//! (FILTER, RESONANCE), the effect volume, then MIX with the input.
//!
//! DK9.1 has MOSAIC; the other effects play MOSAIC until their tasks (DK9.2–DK9.5).

pub mod params;
#[cfg(test)]
mod tests;

use crate::{Engine, Pedal};
use alloc::vec;
use alloc::vec::Vec;
use core::f32::consts::PI;
use kit::instrument_wasm::MAX_FRAMES;
use kit::params::ControlInfo;
use kit::transport::Transport;

/// History length, seconds (rounded up to a power of two of frames).
const HIST_SEC: f32 = 16.0;
/// The most loopers an effect runs (ACTIVITY all the way up).
pub const LOOPERS: usize = 8;
/// Grain voices.
const GRAINS: usize = 40;
/// A loop piece is 20 ms to 4 s of source.
const SEG_MIN_SEC: f32 = 0.02;
const SEG_MAX_SEC: f32 = 4.0;
/// HOLD keeps the last bar, 0.5 to 4 s.
const HOLD_MIN_SEC: f32 = 0.5;
const HOLD_MAX_SEC: f32 = 4.0;
/// TIME in SUBDIV: the loop step in beats.
const SUBDIV_BEATS: [f64; 6] = [4.0, 2.0, 1.0, 0.5, 0.25, 0.125];
/// TIME in TEMPO mode: 40 to 240 BPM.
const TEMPO_MIN: f32 = 40.0;
const TEMPO_SPAN: f32 = 200.0;
/// The low-pass: 30 Hz to 18 kHz, out of the way over the knob's last 3 %.
const FC_MIN: f32 = 30.0;
const FC_MAX: f32 = 18000.0;
const FILTER_OPEN: f32 = 0.97;
/// Pitch modulation: up to 4 ms of swing at 0.05 to 8 Hz.
const MOD_MS: f32 = 4.0;
const MOD_RATE_MIN: f32 = 0.05;
const MOD_RATE_MAX: f32 = 8.0;
/// The reverb modes (size, decay s, damping): bright room, dark medium, large hall, ambient.
const REVERBS: [(f32, f32, f32); 4] = [
    (0.25, 0.7, 0.1),
    (0.5, 2.0, 0.75),
    (0.9, 4.5, 0.35),
    (1.0, 12.0, 0.5),
];

/// The effects, in the selector's order (controls.json `effect`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Fx {
    Mosaic,
    Seq,
    Glide,
    Haze,
    Tunnel,
    Strum,
    Blocks,
    Interrupt,
    Arp,
    Pattern,
    Warp,
}

const FXS: [Fx; 11] = [
    Fx::Mosaic,
    Fx::Seq,
    Fx::Glide,
    Fx::Haze,
    Fx::Tunnel,
    Fx::Strum,
    Fx::Blocks,
    Fx::Interrupt,
    Fx::Arp,
    Fx::Pattern,
    Fx::Warp,
];

/// MOSAIC's speeds per variation, given to the loopers in turn: A an octave up over the
/// input, B an octave down, C all an octave up, D from an octave down to two up.
const MOSAIC_SPEEDS: [&[f32]; 4] = [&[1.0, 2.0], &[1.0, 0.5], &[2.0], &[1.0, 0.5, 2.0, 4.0]];

#[derive(Clone, Copy)]
struct Rng(u64);
impl Rng {
    fn new(seed: u64) -> Self {
        Rng(seed ^ 0x9E37_79B9_7F4A_7C15)
    }
    /// 0..1 (splitmix64).
    #[allow(dead_code)]
    fn f(&mut self) -> f32 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^= z >> 31;
        (z >> 40) as f32 / (1u64 << 24) as f32
    }
}

/// The stereo history: `w` frames written in all; HOLD stops the writing and folds every
/// read into the held last bar.
struct History {
    buf: [Vec<f32>; 2],
    mask: usize,
    w: u64,
    /// Held: the last `hold` frames before `w` loop.
    hold: Option<f64>,
}

impl History {
    fn new(frames: usize) -> Self {
        let n = frames.next_power_of_two();
        History {
            buf: [vec![0.0; n], vec![0.0; n]],
            mask: n - 1,
            w: 0,
            hold: None,
        }
    }
    fn cap(&self) -> f64 {
        (self.mask + 1) as f64
    }
    fn write(&mut self, x: [f32; 2]) {
        if self.hold.is_none() {
            let i = (self.w as usize) & self.mask;
            self.buf[0][i] = x[0];
            self.buf[1][i] = x[1];
            self.w += 1;
        }
    }
    fn at(&self, c: usize, i: i64) -> f32 {
        let i = match self.hold {
            Some(len) => {
                let base = self.w as i64 - len as i64;
                base + (i - base).rem_euclid(len as i64)
            }
            None => i,
        };
        self.buf[c][(i & self.mask as i64) as usize]
    }
    /// Both sides at absolute frame `p`, between frames by 4-point Hermite interpolation.
    fn read(&self, p: f64) -> [f32; 2] {
        let i = libm::floor(p);
        let f = (p - i) as f32;
        let i = i as i64;
        let mut out = [0.0; 2];
        for (c, o) in out.iter_mut().enumerate() {
            let (xm1, x0, x1, x2) = (
                self.at(c, i - 1),
                self.at(c, i),
                self.at(c, i + 1),
                self.at(c, i + 2),
            );
            let c1 = 0.5 * (x1 - xm1);
            let c2 = xm1 - 2.5 * x0 + 2.0 * x1 - 0.5 * x2;
            let c3 = 0.5 * (x2 - xm1) + 1.5 * (x0 - x1);
            *o = ((c3 * f + c2) * f + c1) * f + x0;
        }
        out
    }
}

/// The contour of a grain at `u` (0..1 through it), from SHAPE: 0 a sharp attack falling
/// away, 0.5 a flat loop with soft edges, 1 a slow swell cut off at the end.
fn contour(u: f32, shape: f32) -> f32 {
    let (a, r, p) = if shape <= 0.5 {
        let s = shape / 0.5;
        (0.01 + 0.09 * s, 0.95 - 0.85 * s, 1.0 + 2.0 * (1.0 - s))
    } else {
        let s = (shape - 0.5) / 0.5;
        (0.1 + 0.85 * s, 0.1 - 0.05 * s, 1.0)
    };
    if u < a {
        let x = libm::sinf(0.5 * PI * u / a);
        x * x
    } else if u > 1.0 - r {
        let x = libm::cosf(0.5 * PI * (u - (1.0 - r)) / r);
        libm::powf(x * x, p)
    } else {
        1.0
    }
}

/// One grain: `cycles` passes over `seg` source frames from `start`, each pass `len`
/// output frames long (seg / speed), under the contour.
#[derive(Clone, Copy, Default)]
struct Grain {
    on: bool,
    start: f64,
    seg: f64,
    len: f64,
    cycles: u32,
    age: u32,
    rev: bool,
    shape: f32,
    gain: [f32; 2],
}

/// A looper: the piece it plays and how many more passes before it takes a new one.
#[derive(Clone, Copy, Default)]
struct Looper {
    start: f64,
    left: u32,
    /// Half speed plays every other tick; this one's turn.
    turn: bool,
}

/// Onsets: a fast envelope jumping well over a slow one, at most one per 50 ms.
#[derive(Default)]
struct Onsets {
    fast: f32,
    slow: f32,
    quiet: u32,
    /// Re-armed once the fast envelope has fallen back near the slow one.
    spent: bool,
    count: u32,
}

/// A TPT state-variable low-pass.
#[derive(Default)]
struct Svf {
    ic1: [f32; 2],
    ic2: [f32; 2],
}

/// The pedal's effect.
pub struct Effect {
    sr: f32,
    /// The effects of DK9.2–DK9.5 draw from it (seeded: renders reproduce).
    #[allow(dead_code)]
    rng: Rng,
    hist: History,
    grains: [Grain; GRAINS],
    loopers: [Looper; LOOPERS],
    onsets: Onsets,
    // Controls (panel units).
    fx: Fx,
    variation: usize,
    activity: f32,
    repeats: f32,
    shape: f32,
    filter: f32,
    mix: f32,
    time: f32,
    space: f32,
    mod_depth: f32,
    mod_rate: f32,
    resonance: f32,
    fx_volume: f32,
    reverb_mode: usize,
    tempo_mode: bool,
    sync: bool,
    reverse: bool,
    hold: bool,
    // Tempo.
    own_bpm: f32,
    desk_bpm: f32,
    desk_beat: Option<f64>,
    beat: f64,
    frames: u64,
    last_tap: Option<u64>,
    taps: [f32; 3],
    ntaps: usize,
    // After the effect.
    mod_line: [Vec<f32>; 2],
    mod_mask: usize,
    mod_w: usize,
    mod_phase: f32,
    reverb: crate::reverb::Effect,
    svf: Svf,
    mix_sm: f32,
    gain_sm: f32,
    depth_sm: f32,
    cut_sm: f32,
    wet: [Vec<f32>; 2],
    rev: [Vec<f32>; 2],
}

impl Effect {
    fn bpm(&self) -> f32 {
        if self.sync {
            self.desk_bpm
        } else {
            self.own_bpm
        }
    }
    fn step_beats(&self) -> f64 {
        if self.tempo_mode {
            1.0
        } else {
            SUBDIV_BEATS[libm::roundf(self.time * 5.0) as usize]
        }
    }
    /// The loop step (one tick) in frames at the tempo now.
    pub fn step_frames(&self) -> f32 {
        (self.step_beats() * 60.0 / self.bpm() as f64 * self.sr as f64) as f32
    }
    /// Loopers the effect runs (ACTIVITY).
    pub fn loopers_playing(&self) -> usize {
        1 + libm::roundf(self.activity * (LOOPERS - 1) as f32) as usize
    }
    /// Passes a piece plays before a looper takes a new one (REPEATS): 1 to 32.
    fn passes(&self) -> u32 {
        1 + libm::roundf(self.repeats * self.repeats * 31.0) as u32
    }
    /// Every looper takes a new piece at its next tick.
    fn renew(&mut self) {
        for l in self.loopers.iter_mut() {
            l.left = 0;
        }
    }
    fn tap(&mut self) {
        let now = self.frames;
        if let Some(t) = self.last_tap {
            let gap = (now - t) as f32 / self.sr;
            if (0.1..=3.0).contains(&gap) {
                self.taps.rotate_right(1);
                self.taps[0] = gap;
                self.ntaps = (self.ntaps + 1).min(3);
                let mean = self.taps[..self.ntaps].iter().sum::<f32>() / self.ntaps as f32;
                self.own_bpm = (60.0 / mean).clamp(20.0, 300.0);
            } else {
                self.ntaps = 0;
            }
        }
        self.last_tap = Some(now);
    }

    fn spawn(&mut self, g: Grain) {
        // A free voice, else the oldest.
        let k = self
            .grains
            .iter()
            .position(|v| !v.on)
            .unwrap_or_else(|| (0..GRAINS).max_by_key(|&i| self.grains[i].age).unwrap_or(0));
        self.grains[k] = Grain { on: true, ..g };
    }

    /// One tick of the clock: the effect decides what plays.
    fn tick(&mut self, seg: f64) {
        let n = self.loopers_playing();
        let passes = self.passes();
        let w = self.hist.w as f64;
        let cap = self.hist.cap();
        let norm = 1.0 / libm::sqrtf(n as f32);
        // DK9.2–DK9.5 bring the other effects; until then they play MOSAIC.
        let speeds = MOSAIC_SPEEDS[self.variation];
        for k in 0..n {
            let speed = speeds[k % speeds.len()];
            let l = &mut self.loopers[k];
            // A piece the history is about to overwrite is given up.
            if l.left == 0 || w - l.start + seg * (l.left as f64 + 2.0) > cap {
                // Loopers playing the same speed take pieces from different moments.
                let back = seg * 0.5 * ((k as f64 * 0.618_034) % 1.0);
                l.start = w - seg - back - 4.0;
                // A piece from before the history began is played once, then taken again.
                l.left = if l.start < 0.0 && self.hist.hold.is_none() {
                    1
                } else {
                    passes
                };
                l.turn = k % 2 == 0;
            }
            let (cycles, len) = if speed >= 1.0 {
                (speed as u32, seg / speed as f64)
            } else {
                l.turn = !l.turn;
                if !l.turn {
                    continue;
                }
                (1, seg / speed as f64)
            };
            l.left -= 1;
            let start = l.start;
            // Spread across the stereo field: the first in the middle, the others out.
            let p = if k == 0 {
                0.0
            } else {
                let s = if k % 2 == 1 { -1.0 } else { 1.0 };
                s * (0.3 + 0.7 * k as f32 / LOOPERS as f32)
            };
            let a = (p + 1.0) * PI * 0.25;
            let gain = [
                libm::cosf(a) * core::f32::consts::SQRT_2 * norm,
                libm::sinf(a) * core::f32::consts::SQRT_2 * norm,
            ];
            self.spawn(Grain {
                on: true,
                start,
                seg,
                len,
                cycles,
                age: 0,
                rev: self.reverse,
                shape: self.shape,
                gain,
            });
        }
    }

    fn set_reverb(&mut self) {
        let (size, decay, damping) = REVERBS[self.reverb_mode];
        self.reverb.set_size(size);
        self.reverb.set_decay(decay);
        self.reverb.set_damping(damping);
    }
}

impl Pedal for Effect {
    const ID: &'static str = "crumb";
    const PATCH: &'static [ControlInfo] = &params::PATCH_CONTROLS;
    const PATCH_VERSION: u32 = params::PATCH_VERSION;
    const ACTIONS: &'static [&'static str] = &["tap"];
    const INDICATORS: &'static [&'static str] = &["bpm", "beat", "holding", "onsets"];

    fn new(sample_rate: f32, seed: u64) -> Option<Self> {
        if !crate::rate_ok(sample_rate) {
            return None;
        }
        let mod_n = ((MOD_MS * 2.5e-3 * sample_rate) as usize + 8).next_power_of_two();
        let mut e = Effect {
            sr: sample_rate,
            rng: Rng::new(seed),
            hist: History::new((HIST_SEC * sample_rate) as usize),
            grains: [Grain::default(); GRAINS],
            loopers: [Looper::default(); LOOPERS],
            onsets: Onsets::default(),
            fx: Fx::Mosaic,
            variation: 0,
            activity: 0.5,
            repeats: 0.5,
            shape: 0.5,
            filter: 1.0,
            mix: 0.5,
            time: 0.4,
            space: 0.25,
            mod_depth: 0.0,
            mod_rate: 0.3,
            resonance: 0.2,
            fx_volume: 0.5,
            reverb_mode: 0,
            tempo_mode: false,
            sync: true,
            reverse: false,
            hold: false,
            own_bpm: 120.0,
            desk_bpm: 120.0,
            desk_beat: None,
            beat: 0.0,
            frames: 0,
            last_tap: None,
            taps: [0.0; 3],
            ntaps: 0,
            mod_line: [vec![0.0; mod_n], vec![0.0; mod_n]],
            mod_mask: mod_n - 1,
            mod_w: 0,
            mod_phase: 0.0,
            reverb: crate::reverb::Effect::new(sample_rate, seed)?,
            svf: Svf::default(),
            mix_sm: 0.5,
            gain_sm: 1.0,
            depth_sm: 0.0,
            cut_sm: 1.0,
            wet: [vec![0.0; MAX_FRAMES], vec![0.0; MAX_FRAMES]],
            rev: [vec![0.0; MAX_FRAMES], vec![0.0; MAX_FRAMES]],
        };
        e.reverb.set_mix(0.0);
        e.set_reverb();
        Some(e)
    }

    fn set(&mut self, i: usize, v: f32) {
        let on = v >= 0.5;
        match params::PATCH_CONTROLS[i].id {
            "effect" => {
                let fx = FXS[(libm::roundf(v) as usize).min(FXS.len() - 1)];
                if fx != self.fx {
                    self.fx = fx;
                    self.renew();
                }
            }
            "variation" => {
                let k = (libm::roundf(v) as usize).min(3);
                if k != self.variation {
                    self.variation = k;
                    self.renew();
                }
            }
            "activity" => self.activity = v,
            "repeats" => self.repeats = v,
            "shape" => self.shape = v,
            "filter" => self.filter = v,
            "mix" => self.mix = v,
            "time" => {
                self.time = v;
                if self.tempo_mode {
                    self.own_bpm = TEMPO_MIN + TEMPO_SPAN * v;
                }
            }
            "space" => self.space = v,
            "mod_depth" => self.mod_depth = v,
            "mod_rate" => self.mod_rate = v,
            "resonance" => self.resonance = v,
            "fx_volume" => self.fx_volume = v,
            "reverb_mode" => {
                self.reverb_mode = (libm::roundf(v) as usize).min(3);
                self.set_reverb();
            }
            "time_mode" => {
                if on && !self.tempo_mode {
                    self.own_bpm = TEMPO_MIN + TEMPO_SPAN * self.time;
                }
                self.tempo_mode = on;
            }
            "sync" => self.sync = on,
            "reverse" => self.reverse = on,
            "hold" => self.hold = on,
            _ => {}
        }
    }

    fn action(&mut self, k: usize) {
        if k == 0 {
            self.tap();
        }
    }

    fn transport(&mut self, t: &Transport) {
        self.desk_bpm = if t.bpm > 1.0 { t.bpm } else { 120.0 };
        self.desk_beat = t.running.then_some(t.beat);
    }

    fn indicator(&self, k: usize) -> f32 {
        match k {
            0 => self.bpm(),
            1 => (self.beat - 4.0 * libm::floor(self.beat / 4.0)) as f32,
            2 => self.hist.hold.is_some() as u8 as f32,
            3 => self.onsets.count as f32,
            _ => f32::NAN,
        }
    }

    fn process(&mut self, inp: [&[f32]; 2], out: [&mut [f32]; 2]) {
        let n = inp[0].len().min(MAX_FRAMES);
        let sr = self.sr;
        let bpm = self.bpm();
        if self.sync
            && let Some(b) = self.desk_beat.take()
        {
            self.beat = b;
        }
        let step = self.step_beats();
        let beats_per_frame = bpm as f64 / 60.0 / sr as f64;
        let seg = (step * 60.0 / bpm as f64 * sr as f64)
            .clamp((SEG_MIN_SEC * sr) as f64, (SEG_MAX_SEC * sr) as f64);
        // HOLD: the history stops at the last bar (what has been written of it).
        match (self.hold, self.hist.hold.is_some()) {
            (true, false) => {
                let bar = (4.0 * 60.0 / bpm * sr).clamp(HOLD_MIN_SEC * sr, HOLD_MAX_SEC * sr);
                let len = (bar as f64).min(self.hist.w as f64);
                if len >= 1.0 {
                    self.hist.hold = Some(libm::floor(len));
                    self.renew();
                }
            }
            (false, true) => {
                self.hist.hold = None;
                self.renew();
            }
            _ => {}
        }
        // Onsets: fast 0.5 ms up, 20 ms down; slow 100 ms; at most one per 50 ms.
        let k_up = 1.0 - libm::expf(-1.0 / (0.0005 * sr));
        let k_down = 1.0 - libm::expf(-1.0 / (0.02 * sr));
        let k_slow = 1.0 - libm::expf(-1.0 / (0.1 * sr));
        let quiet = (0.05 * sr) as u32;
        for i in 0..n {
            let x = [inp[0][i], inp[1][i]];
            let m = 0.5 * (x[0].abs() + x[1].abs());
            let o = &mut self.onsets;
            o.fast += (m - o.fast) * if m > o.fast { k_up } else { k_down };
            o.slow += (m - o.slow) * k_slow;
            o.quiet = o.quiet.saturating_sub(1);
            if o.spent {
                o.spent = o.fast > 1.25 * o.slow + 0.002;
            } else if o.quiet == 0 && o.fast > 2.5 * o.slow + 0.005 {
                o.count += 1;
                o.quiet = quiet;
                o.spent = true;
            }
            self.hist.write(x);
            let b = self.beat + beats_per_frame;
            if libm::floor(b / step) != libm::floor(self.beat / step) || self.frames == 0 {
                self.tick(seg);
            }
            self.beat = b;
            self.frames += 1;
            let mut acc = [0.0f32; 2];
            for g in self.grains.iter_mut().filter(|g| g.on) {
                let t = g.age as f64;
                let c = libm::floor(t / g.len);
                if c >= g.cycles as f64 {
                    g.on = false;
                    continue;
                }
                let u = ((t - c * g.len) / g.len) as f32;
                let pos = if g.rev {
                    g.start + g.seg * (1.0 - u as f64)
                } else {
                    g.start + g.seg * u as f64
                };
                let s = self.hist.read(pos);
                let e = contour(u, g.shape);
                acc[0] += s[0] * e * g.gain[0];
                acc[1] += s[1] * e * g.gain[1];
                g.age += 1;
            }
            self.wet[0][i] = acc[0];
            self.wet[1][i] = acc[1];
        }
        // Pitch modulation: two short delays swung a quarter-cycle apart.
        let k10 = 1.0 - libm::expf(-1.0 / (0.01 * sr));
        let rate = MOD_RATE_MIN * libm::powf(MOD_RATE_MAX / MOD_RATE_MIN, self.mod_rate);
        let dphi = 2.0 * PI * rate / sr;
        let swing = MOD_MS * 1e-3 * sr;
        for i in 0..n {
            self.depth_sm += (self.mod_depth - self.depth_sm) * k10;
            for c in 0..2 {
                self.mod_line[c][self.mod_w] = self.wet[c][i];
            }
            if self.depth_sm > 1e-6 {
                for c in 0..2 {
                    let ph = self.mod_phase + c as f32 * 0.5 * PI;
                    let d = self.depth_sm * swing * 0.5 * (1.0 + libm::sinf(ph));
                    let p = self.mod_w as f32 - d;
                    let j = libm::floorf(p);
                    let f = p - j;
                    let j = j as i64;
                    let m = self.mod_mask as i64;
                    let a = self.mod_line[c][(j & m) as usize];
                    let b = self.mod_line[c][((j + 1) & m) as usize];
                    self.wet[c][i] = a + (b - a) * f;
                }
            }
            self.mod_w = (self.mod_w + 1) & self.mod_mask;
            self.mod_phase += dphi;
            if self.mod_phase > 2.0 * PI {
                self.mod_phase -= 2.0 * PI;
            }
        }
        // The reverb (SPACE: its dry/wet, fully clockwise all reverb).
        if self.space > 1e-4 {
            self.reverb.set_mix(self.space);
            let [r0, r1] = &mut self.rev;
            self.reverb.process(
                [&self.wet[0][..n], &self.wet[1][..n]],
                [&mut r0[..n], &mut r1[..n]],
            );
        } else {
            for c in 0..2 {
                self.rev[c][..n].copy_from_slice(&self.wet[c][..n]);
            }
        }
        // The low-pass at the end: fully anticlockwise nothing of the effect is left.
        let f = self.filter.min(FILTER_OPEN);
        let cut = FC_MIN * libm::powf(FC_MAX / FC_MIN, f / FILTER_OPEN);
        let kb = 1.0 - libm::expf(-(n as f32) / (0.02 * sr));
        self.cut_sm += (cut - self.cut_sm) * kb;
        if !self.cut_sm.is_finite() || self.cut_sm < FC_MIN {
            self.cut_sm = cut;
        }
        let g = libm::tanf(PI * (self.cut_sm / sr).min(0.45));
        let kq = 2.0 * (1.0 - 0.97 * self.resonance);
        let a1 = 1.0 / (1.0 + g * (g + kq));
        let (a2, a3) = (g * a1, g * g * a1);
        let open = ((self.filter - FILTER_OPEN) / (1.0 - FILTER_OPEN)).clamp(0.0, 1.0);
        let open = open * open * (3.0 - 2.0 * open);
        let kill = (self.filter / 0.03).min(1.0);
        // Effect volume: silent to unity at noon, +6 dB fully clockwise.
        let v = self.fx_volume;
        let gain = kill
            * if v <= 0.5 {
                (2.0 * v) * (2.0 * v)
            } else {
                1.0 + 2.0 * (v - 0.5)
            };
        let [o0, o1] = out;
        for i in 0..n {
            self.mix_sm += (self.mix - self.mix_sm) * k10;
            self.gain_sm += (gain - self.gain_sm) * k10;
            let mut y = [0.0f32; 2];
            for (c, yc) in y.iter_mut().enumerate() {
                let x = self.rev[c][i];
                let v3 = x - self.svf.ic2[c];
                let v1 = a1 * self.svf.ic1[c] + a2 * v3;
                let v2 = self.svf.ic2[c] + a2 * self.svf.ic1[c] + a3 * v3;
                self.svf.ic1[c] = 2.0 * v1 - self.svf.ic1[c];
                self.svf.ic2[c] = 2.0 * v2 - self.svf.ic2[c];
                *yc = (v2 + (x - v2) * open) * self.gain_sm;
            }
            let a = self.mix_sm * 0.5 * PI;
            let (dg, wg) = (libm::cosf(a), libm::sinf(a));
            o0[i] = inp[0][i] * dg + y[0] * wg;
            o1[i] = inp[1][i] * dg + y[1] * wg;
        }
    }
}

/// CRUMB as a kit instrument.
pub type Crumb = Engine<Effect>;
