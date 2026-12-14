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
//! The effects (DK9.1–DK9.5) are schedulers: on each tick (MOSAIC, SEQ, GLIDE, STRUM,
//! BLOCKS, INTERRUPT, ARP), every frame (HAZE's cloud, TUNNEL's drone) or as delay taps
//! read straight from the history (PATTERN, WARP). HAZE and the taps feed back (REPEATS).

// Per-frame DSP indexes several parallel arrays by one counter; a loop over the index
// reads plainer than zipped iterators.
#![allow(clippy::needless_range_loop)]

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
    // Below 0: a Hann window, which sums flat at half overlap (TUNNEL's drones).
    if shape < 0.0 {
        let x = libm::sinf(PI * u);
        return x * x;
    }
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

/// What a grain's own filter does.
#[derive(Clone, Copy, Default, PartialEq)]
enum GFilter {
    #[default]
    Off,
    Low,
    Band,
}

/// One grain: passes over `seg` source frames from `start` at `speed` (or along the
/// glide), under the contour, until `cycles` passes are done or, at the end of a pass, it
/// has played `min_len` frames. Its own filter sweeps from `f0` to `f1` Hz over `dur`
/// frames; its bit crush keeps `bits` and holds each sample `hold` frames.
#[derive(Clone, Copy, Default)]
struct Grain {
    on: bool,
    start: f64,
    seg: f64,
    pos: f64,
    speed: f32,
    /// 0: `speed`; 1: the glide; -1: the glide mirrored (GLIDE D).
    glide: i8,
    cycles: u32,
    passes: u32,
    min_len: u32,
    age: u32,
    rev: bool,
    shape: f32,
    gain: [f32; 2],
    filt: GFilter,
    f0: f32,
    f1: f32,
    kq: f32,
    dur: f32,
    st: [[f32; 2]; 2],
    bits: f32,
    hold: u32,
    held: [f32; 2],
    /// Frames before it starts.
    delay: u32,
}

/// A Hann contour (see `contour`).
const HANN: f32 = -1.0;

impl Grain {
    fn new(
        start: f64,
        seg: f64,
        speed: f32,
        cycles: u32,
        shape: f32,
        gain: [f32; 2],
        rev: bool,
    ) -> Self {
        Grain {
            on: true,
            start,
            seg,
            speed,
            cycles,
            shape,
            gain,
            rev,
            hold: 1,
            dur: seg as f32 / speed.max(0.01),
            ..Default::default()
        }
    }
    fn filter(mut self, kind: GFilter, f0: f32, f1: f32, kq: f32) -> Self {
        self.filt = kind;
        self.f0 = f0;
        self.f1 = f1;
        self.kq = kq;
        self
    }
    fn crush(mut self, bits: f32, hold: u32) -> Self {
        self.bits = bits;
        self.hold = hold.max(1);
        self
    }
    /// The next frame, and on to the one after. `glide` is the speed along the glide and
    /// mirrored.
    fn next(&mut self, hist: &History, glide: [f32; 2], sr: f32) -> [f32; 2] {
        if self.delay > 0 {
            self.delay -= 1;
            return [0.0; 2];
        }
        let u = (self.pos / self.seg) as f32;
        let p = if self.rev {
            self.start + self.seg - self.pos
        } else {
            self.start + self.pos
        };
        let mut s = hist.read(p);
        if self.filt != GFilter::Off {
            let t = (self.age as f32 / self.dur).min(1.0);
            let fc = self.f0 * libm::powf(self.f1 / self.f0, t);
            // tan by its series: close below a sixth of the rate, where these filters sit.
            let x = (PI * fc / sr).min(1.0);
            let g = x * (1.0 + x * x / 3.0);
            let a1 = 1.0 / (1.0 + g * (g + self.kq));
            let (a2, a3) = (g * a1, g * g * a1);
            for (c, v) in s.iter_mut().enumerate() {
                let [ic1, ic2] = &mut self.st[c];
                let v3 = *v - *ic2;
                let v1 = a1 * *ic1 + a2 * v3;
                let v2 = *ic2 + a2 * *ic1 + a3 * v3;
                *ic1 = 2.0 * v1 - *ic1;
                *ic2 = 2.0 * v2 - *ic2;
                *v = if self.filt == GFilter::Low {
                    v2
                } else {
                    v1 * self.kq
                };
            }
        }
        if self.bits > 0.0 {
            if self.age.is_multiple_of(self.hold) {
                let q = libm::exp2f(self.bits - 1.0);
                for c in 0..2 {
                    self.held[c] = libm::roundf(s[c] * q) / q;
                }
            }
            s = self.held;
        }
        let e = contour(u, self.shape);
        let speed = match self.glide {
            0 => self.speed,
            1 => glide[0],
            _ => glide[1],
        };
        self.pos += speed as f64;
        self.age += 1;
        if self.pos >= self.seg {
            self.pos -= self.seg;
            self.passes += 1;
            if self.passes >= self.cycles || (self.min_len > 0 && self.age >= self.min_len) {
                self.on = false;
            }
        }
        [s[0] * e * self.gain[0], s[1] * e * self.gain[1]]
    }
}

/// Equal-power gains for a place `p` (-1 left to 1 right), unity in the middle, times `norm`.
fn pan(p: f32, norm: f32) -> [f32; 2] {
    let a = (p + 1.0) * PI * 0.25;
    [
        libm::cosf(a) * core::f32::consts::SQRT_2 * norm,
        libm::sinf(a) * core::f32::consts::SQRT_2 * norm,
    ]
}

/// A looper: the piece it plays and how many more passes before it takes a new one.
#[derive(Clone, Copy, Default)]
struct Looper {
    start: f64,
    left: u32,
    /// Half speed plays every other tick; this one's turn.
    turn: bool,
}

/// SEQ: an 8-step sequence over 8 pieces of the recent input, in up to 4 layers.
const SEQ_STEPS: usize = 8;
const SEQ_LAYERS: usize = 4;
const REST: u8 = u8::MAX;

/// One step of one layer.
#[derive(Clone, Copy)]
struct Cell {
    slice: u8,
    half: bool,
    cut: f32,
    band: bool,
    sweep: f32,
    bits: f32,
    hold: u32,
    pan: f32,
}

const CELL: Cell = Cell {
    slice: REST,
    half: false,
    cut: 0.0,
    band: false,
    sweep: 0.0,
    bits: 0.0,
    hold: 1,
    pan: 0.0,
};

struct Seq {
    slices: [f64; SEQ_STEPS],
    cells: [[Cell; SEQ_STEPS]; SEQ_LAYERS],
    step: usize,
    left: u32,
}

/// Onsets kept for STRUM.
const ONSETS: usize = 8;

/// TUNNEL's drone: a micro-loop of the input played as overlapping Hann grains.
#[derive(Default)]
struct Drone {
    start: f64,
    level: f32,
    /// Frames to the next grain, and to taking a new piece (after a note has sounded).
    hop: f32,
    pending: Option<u32>,
    phase: f32,
    squeeze: f32,
    len: f32,
}

/// MULTIDELAY: up to eight taps, at these many steps (A a plain linear delay).
const TAPS: usize = 8;
const PATTERNS: [[f32; TAPS]; 4] = [
    [1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0],
    [0.5, 1.5, 2.0, 3.0, 3.5, 4.5, 5.0, 6.0],
    [1.0, 1.75, 2.25, 2.5, 3.5, 4.25, 4.75, 5.0],
    [
        1.0 / 3.0,
        2.0 / 3.0,
        1.0,
        2.0,
        7.0 / 3.0,
        8.0 / 3.0,
        3.0,
        4.0,
    ],
];
/// WARP C's pitch per tap.
const WARP_RATIOS: [f32; TAPS] = [2.0, 0.5, 1.5, 2.0, 0.5, 1.5, 2.0, 0.5];
/// The pitch shifter's window, seconds.
const SHIFT_SEC: f32 = 0.043;

/// One delay tap's own state: its filters and its pitch shifter's phase.
#[derive(Clone, Copy, Default)]
struct Tap {
    lp: [f32; 2],
    st: [[f32; 2]; 2],
    ph: f32,
    xf: f32,
}

/// The phrase looper: a minute at up to 48 kHz (half a minute at 96) in two layers
/// (D-174): the first phrase as f32 (the page's sample slot "loop" reads and loads it
/// directly) and every overdub in 16-bit; undo clears the second.
const LOOP_SEC: f32 = 60.0;
const LOOP_FRAMES_MAX: usize = 60 * 48_000;
/// The overdub layer: 16-bit with 6 dB of headroom.
const LOOP_SCALE: f32 = 16384.0;
/// Frames of the overdub layer cleared per block after an undo.
const UNDO_CHUNK: usize = 16384;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Loop {
    Empty,
    Rec,
    Play,
    Dub,
    Stopped,
}

struct Looper2 {
    base: [Vec<f32>; 2],
    dub: [Vec<i16>; 2],
    cap: usize,
    state: Loop,
    len: usize,
    rec: usize,
    pos: f64,
    /// Fading out to a stop.
    stopping: bool,
    fade: f32,
    dub_on: bool,
    /// Clearing the overdubs from here (after an undo).
    zero_at: Option<usize>,
    out: [Vec<f32>; 2],
    at: Vec<u32>,
    dry: [Vec<f32>; 2],
}

/// GLIDE: its loopers, and the octaves each variation glides between (A ½–1, B 2–½,
/// C 1–2, D ½–2 both ways at once).
const GLIDE_LOOPERS: usize = 4;
const GLIDE_RANGE: [(f32, f32); 4] = [(-1.0, 0.0), (-1.0, 1.0), (0.0, 1.0), (-1.0, 1.0)];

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
    /// The effects' chance (seeded: renders reproduce).
    rng: Rng,
    hist: History,
    grains: [Grain; GRAINS],
    loopers: [Looper; LOOPERS],
    seq: Seq,
    drone: Drone,
    started: u64,
    /// HAZE: grains due (fractional), and the last wet frame fed back.
    cloud: f32,
    last_wet: [f32; 2],
    onset_at: [f64; ONSETS],
    onset_n: usize,
    strum_left: u32,
    /// BLOCKS: ticks left after the input falls quiet.
    blocks_left: u32,
    /// INTERRUPT: how far the live input is ducked (target, smoothed).
    duck: f32,
    duck_sm: f32,
    /// ARP: its step, and per step a speed, a filter and a crush.
    arp_i: usize,
    arp_left: u32,
    arp_speed: [f32; ONSETS],
    arp_cut: [f32; ONSETS],
    arp_bits: [f32; ONSETS],
    tap_st: [Tap; TAPS],
    tap_d: [f64; TAPS],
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
    // The phrase looper's controls and itself.
    looper_on: bool,
    loop_speed: f32,
    loop_reverse: bool,
    loop_pre: bool,
    loop_quantize: bool,
    loop_only: bool,
    loop_burst: bool,
    loop_order: bool,
    loop_shape: usize,
    loop_level: f32,
    fade_time: f32,
    lp: Looper2,
    fresh: bool,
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
        self.seq.left = 0;
        self.seq.step = 0;
        self.drone.pending = Some(0);
        self.drone.level = 0.0;
    }
    /// Grains started so far.
    pub fn grains_started(&self) -> u64 {
        self.started
    }
    /// TUNNEL's loop length now, frames.
    pub fn drone_len(&self) -> f32 {
        self.drone.len
    }
    /// Grains sounding now.
    pub fn grains_playing(&self) -> usize {
        self.grains.iter().filter(|g| g.on).count()
    }
    /// GLIDE's octave now, from the beat: ACTIVITY its period (32 beats to half a beat),
    /// SHAPE its form (0 jumps, 0.5 glides up and down, 1 glides up and jumps back).
    fn glide_octave(&self) -> [f32; 2] {
        let (lo, hi) = GLIDE_RANGE[self.variation];
        let period = libm::exp2(5.0 - 6.0 * self.activity as f64);
        let ph = self.beat / period;
        let ph = (ph - libm::floor(ph)) as f32;
        let tri = 1.0 - (2.0 * ph - 1.0).abs();
        let square = if tri > 0.5 { 1.0 } else { 0.0 };
        let v = if self.shape <= 0.5 {
            square + (tri - square) * self.shape / 0.5
        } else {
            tri + (ph - tri) * (self.shape - 0.5) / 0.5
        };
        let o = lo + (hi - lo) * v;
        [o, lo + hi - o]
    }
    /// GLIDE's two speeds now: along the glide and mirrored.
    pub fn glide_speeds(&self) -> (f32, f32) {
        let [a, b] = self.glide_octave();
        (libm::exp2f(a), libm::exp2f(b))
    }
    /// Looper `k` keeps its piece, or takes a new one (all its passes played, or the
    /// history about to overwrite it); returns the piece's start.
    fn take(&mut self, k: usize, seg: f64, passes: u32) -> f64 {
        let w = self.hist.w as f64;
        let cap = self.hist.cap();
        let held = self.hist.hold.is_some();
        let l = &mut self.loopers[k];
        if l.left == 0 || w - l.start + seg * (l.left as f64 + 2.0) > cap {
            // Loopers playing the same speed take pieces from different moments.
            let back = seg * 0.5 * ((k as f64 * 0.618_034) % 1.0);
            l.start = w - seg - back - 4.0;
            // A piece from before the history began is played once, then taken again.
            l.left = if l.start < 0.0 && !held { 1 } else { passes };
            l.turn = k.is_multiple_of(2);
        }
        l.start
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
        self.started += 1;
    }

    /// One tick of the clock: the effect decides what plays.
    fn tick(&mut self, seg: f64) {
        match self.fx {
            Fx::Seq => self.tick_seq(seg),
            Fx::Glide => self.tick_glide(seg),
            Fx::Strum => self.tick_strum(seg),
            Fx::Blocks => self.tick_blocks(seg),
            Fx::Interrupt => self.tick_interrupt(seg),
            Fx::Arp => self.tick_arp(seg),
            Fx::Mosaic => self.tick_mosaic(seg),
            Fx::Haze | Fx::Tunnel | Fx::Pattern | Fx::Warp => {}
        }
    }

    /// MOSAIC: ACTIVITY loopers, each at one of the variation's speeds, repeating their
    /// piece REPEATS passes.
    fn tick_mosaic(&mut self, seg: f64) {
        let n = self.loopers_playing();
        let passes = self.passes();
        let norm = 1.0 / libm::sqrtf(n as f32);
        let speeds = MOSAIC_SPEEDS[self.variation];
        for k in 0..n {
            let speed = speeds[k % speeds.len()];
            let start = self.take(k, seg, passes);
            let l = &mut self.loopers[k];
            let cycles = if speed >= 1.0 {
                speed as u32
            } else {
                l.turn = !l.turn;
                if !l.turn {
                    continue;
                }
                1
            };
            l.left -= 1;
            // Spread across the stereo field: the first in the middle, the others out.
            let p = if k == 0 {
                0.0
            } else {
                let s = if k % 2 == 1 { -1.0 } else { 1.0 };
                s * (0.3 + 0.7 * k as f32 / LOOPERS as f32)
            };
            let g = Grain::new(
                start,
                seg,
                speed,
                cycles,
                self.shape,
                pan(p, norm),
                self.reverse,
            );
            self.spawn(g);
        }
    }

    /// GLIDE: four loopers whose speed follows the glide (D: half of them mirrored); each
    /// grain loops its piece for at least a tick.
    fn tick_glide(&mut self, seg: f64) {
        let passes = self.passes();
        let norm = 1.0 / libm::sqrtf(2.0 * GLIDE_LOOPERS as f32);
        for k in 0..GLIDE_LOOPERS {
            let start = self.take(k, seg, passes);
            self.loopers[k].left -= 1;
            let p = [0.0, -0.6, 0.6, -0.3][k];
            let mut g = Grain::new(start, seg, 1.0, u32::MAX, 0.5, pan(p, norm), self.reverse);
            g.glide = if self.variation == 3 && k % 2 == 1 {
                -1
            } else {
                1
            };
            g.min_len = seg as u32;
            self.spawn(g);
        }
    }

    /// A new SEQ sequence over the last pieces of the input, for this variation.
    fn new_sequence(&mut self, seg: f64) {
        let w = self.hist.w as f64;
        for j in 0..SEQ_STEPS {
            self.seq.slices[j] = w - (j as f64 + 3.0) * seg - 4.0;
        }
        self.seq.left = if self.seq.slices[SEQ_STEPS - 1] < 0.0 && self.hist.hold.is_none() {
            1
        } else {
            self.passes()
        };
        let (v, act) = (self.variation, self.activity);
        let r = &mut self.rng;
        for l in 0..SEQ_LAYERS {
            for step in 0..SEQ_STEPS {
                let mut c = CELL;
                c.slice = (r.f() * SEQ_STEPS as f32) as u8 % SEQ_STEPS as u8;
                c.pan = (r.f() - 0.5) * 1.2;
                match v {
                    // A: random rhythms; ACTIVITY varies a low- or band-pass per step.
                    0 => {
                        if r.f() < 0.2 {
                            c.slice = REST;
                        }
                        if act > 0.02 {
                            c.cut = 9000.0 * libm::exp2f(-5.5 * act * r.f());
                            c.band = r.f() < 0.5 * act;
                        }
                    }
                    // B: steps bounce to half speed with ACTIVITY.
                    1 => {
                        if r.f() < 0.2 {
                            c.slice = REST;
                        }
                        c.half = r.f() < 0.8 * act;
                    }
                    // C: every step, a low-pass sweeping between 200 Hz and 8 kHz.
                    2 => {
                        c.cut = 200.0 * libm::powf(40.0, r.f());
                        c.sweep = 200.0 * libm::powf(40.0, r.f());
                    }
                    // D: one layer at a time strikes, crushed.
                    _ => {
                        c.bits = 4.0 + 6.0 * r.f();
                        c.hold = 1 + (r.f() * 3.0) as u32;
                    }
                }
                self.seq.cells[l][step] = c;
            }
            // A and B rest at least once a sequence.
            if v < 2 && self.seq.cells[l].iter().all(|c| c.slice != REST) {
                self.seq.cells[l][(r.f() * SEQ_STEPS as f32) as usize % SEQ_STEPS].slice = REST;
            }
        }
        if v == 3 {
            for step in 0..SEQ_STEPS {
                let hit = if r.f() < 0.85 {
                    (r.f() * SEQ_LAYERS as f32) as usize % SEQ_LAYERS
                } else {
                    SEQ_LAYERS
                };
                for l in 0..SEQ_LAYERS {
                    if l != hit {
                        self.seq.cells[l][step].slice = REST;
                    }
                }
            }
        }
    }

    /// SEQ: one step of the sequence; REPEATS is how many times it plays before new pieces.
    fn tick_seq(&mut self, seg: f64) {
        let w = self.hist.w as f64;
        if self.seq.step == 0 {
            let oldest = self.seq.slices[SEQ_STEPS - 1];
            if self.seq.left == 0 || w - oldest + 12.0 * seg > self.hist.cap() {
                self.new_sequence(seg);
            }
            self.seq.left -= 1;
        }
        let step = self.seq.step;
        self.seq.step = (step + 1) % SEQ_STEPS;
        let (v, act, rev, shape) = (self.variation, self.activity, self.reverse, self.shape);
        let layers = if v < 2 {
            1
        } else {
            1 + libm::roundf(act * (SEQ_LAYERS - 1) as f32) as usize
        };
        let extra = act >= 0.98 && (v == 1 || v == 3);
        let norm = 1.0 / libm::sqrtf((layers + extra as usize) as f32);
        for l in 0..layers {
            let c = self.seq.cells[l][step];
            if c.slice == REST || (v == 2 && !(step + l).is_multiple_of(2)) {
                continue;
            }
            let start = self.seq.slices[c.slice as usize];
            let gain = pan(c.pan, norm);
            let g = match v {
                0 => {
                    let g = Grain::new(start, seg, 1.0, 1, shape, gain, rev);
                    if c.cut > 0.0 {
                        let kind = if c.band { GFilter::Band } else { GFilter::Low };
                        g.filter(kind, c.cut, c.cut, 1.0)
                    } else {
                        g
                    }
                }
                1 if c.half => Grain::new(start, 0.5 * seg, 0.5, 1, shape, gain, rev),
                1 => Grain::new(start, seg, 1.0, 1, shape, gain, rev),
                2 => Grain::new(start, 3.0 * seg, 1.0, 1, shape, gain, rev).filter(
                    GFilter::Low,
                    c.cut,
                    c.sweep,
                    1.0,
                ),
                _ => Grain::new(start, 0.5 * seg, 1.0, 1, shape, gain, rev).crush(c.bits, c.hold),
            };
            self.spawn(g);
        }
        // B at full ACTIVITY: a soft pad under the sequence, eight steps long.
        if extra && v == 1 && step == 0 {
            let g = Grain::new(
                w - 4.0 * seg - 4.0,
                4.0 * seg,
                0.5,
                1,
                0.5,
                pan(0.0, 0.7 * norm),
                rev,
            )
            .filter(GFilter::Low, 1500.0, 1500.0, 1.4);
            self.spawn(g);
        }
        // D at full ACTIVITY: a crushed sub-octave every other step.
        if extra && v == 3 && step.is_multiple_of(2) {
            let c = self.seq.cells[0][step];
            let k = if c.slice == REST {
                step
            } else {
                c.slice as usize
            };
            let g = Grain::new(self.seq.slices[k], seg, 0.5, 1, shape, pan(0.0, norm), rev)
                .crush(5.0, 3)
                .filter(GFilter::Low, 2000.0, 2000.0, 1.4);
            self.spawn(g);
        }
    }

    /// A note began: STRUM keeps where (5 ms before the detector saw it), and plays on
    /// for REPEATS ticks; TUNNEL takes it as its drone once it has sounded and squeezes
    /// the loop (D).
    fn onset(&mut self) {
        let at = self.hist.w as f64 - 0.005 * self.sr as f64;
        self.onset_at[self.onset_n % ONSETS] = at;
        self.onset_n += 1;
        self.strum_left = self.passes();
        self.arp_left = self.passes();
        // (Only for ARP, so other effects' patterns keep their own draws.)
        for j in 0..ONSETS * (self.fx == Fx::Arp) as usize {
            let r = &mut self.rng;
            self.arp_speed[j] = [1.0, 0.5, 2.0, 1.5][(r.f() * 4.0) as usize % 4];
            self.arp_cut[j] = 300.0 * libm::powf(10.0, r.f());
            self.arp_bits[j] = 3.0 + 5.0 * r.f();
        }
        self.drone.pending = Some((0.06 * self.sr) as u32);
        self.drone.squeeze = 1.0;
    }

    /// What runs every frame: HAZE's cloud and TUNNEL's drone.
    fn frame(&mut self, seg: f64) {
        match self.fx {
            Fx::Haze => self.frame_haze(),
            Fx::Tunnel => self.frame_tunnel(seg),
            _ => {}
        }
    }

    /// HAZE: grains at a rate (ACTIVITY: 3 to 60 a second, and how far back they reach
    /// and how wide they spread).
    fn frame_haze(&mut self) {
        let (v, act, sr) = (self.variation, self.activity, self.sr);
        let density = 3.0 * libm::powf(20.0, act) * if v == 1 { 1.5 } else { 1.0 };
        self.cloud += density / sr;
        while self.cloud >= 1.0 {
            self.cloud -= 1.0;
            let r = &mut self.rng;
            let len_s = match v {
                0 => 0.08,
                1 => 0.02 + 0.18 * r.f(),
                _ => 0.1,
            };
            let speed = match v {
                2 if r.f() < 0.5 => 2.0,
                3 if r.f() < 0.5 => 0.5,
                _ => 1.0,
            };
            let back = (0.03 + 1.2 * act * r.f()) * sr;
            let rev = self.reverse ^ (v == 1 && r.f() < 0.3);
            let p = (r.f() - 0.5) * 2.0 * act;
            let len = len_s * sr;
            let seg = (len * speed) as f64;
            let overlap = (density * len_s).max(1.0);
            let start = self.hist.w as f64 - back as f64 - seg - 4.0;
            self.spawn(Grain::new(
                start,
                seg,
                speed,
                1,
                HANN,
                pan(p, 1.0 / libm::sqrtf(overlap)),
                rev,
            ));
        }
    }

    /// TUNNEL: a micro-loop (an eighth of the step, 15 to 250 ms) of the last note, played
    /// on as a drone that fades over REPEATS (0.3 to 19 s). ACTIVITY is each variation's
    /// depth: A the loop breathing over a bar, B a sub-octave whose low-pass sweeps, C
    /// narrow band-passes, D the loop squeezed by each onset.
    fn frame_tunnel(&mut self, seg: f64) {
        let sr = self.sr;
        let (v, act) = (self.variation, self.activity);
        let base = (seg as f32 / 8.0).clamp(0.015 * sr, 0.25 * sr);
        let bar = 4.0 * 60.0 / self.bpm();
        self.drone.phase = (self.drone.phase + 1.0 / (bar * sr)) % 1.0;
        let wave = libm::sinf(2.0 * PI * self.drone.phase);
        self.drone.squeeze *= libm::expf(-1.0 / (0.4 * sr));
        self.drone.len = match v {
            0 => base * libm::exp2f(0.8 * act * wave),
            3 => base * (1.0 - 0.7 * act * self.drone.squeeze),
            _ => base,
        };
        let tc = 0.3 * libm::exp2f(6.0 * self.repeats);
        self.drone.level *= libm::expf(-1.0 / (tc * sr));
        if let Some(n) = self.drone.pending {
            if n == 0 {
                self.drone.pending = None;
                self.drone.start = self.hist.w as f64 - 0.25 * sr as f64 - 4.0;
                self.drone.level = 1.0;
            } else {
                self.drone.pending = Some(n - 1);
            }
        }
        self.drone.hop -= 1.0;
        if self.drone.hop > 0.0 || self.drone.level < 1e-6 {
            return;
        }
        let speed = if v == 1 { 0.5 } else { 1.0 };
        let len = self.drone.len;
        self.drone.hop += 0.5 * len / speed;
        // The piece's last stretch (the note as it sounds, not its attack).
        let end = self.drone.start + 0.25 * sr as f64;
        for (k, p) in [(0, -0.5f32), (1, 0.5)] {
            let seg = len as f64 * if k == 0 { 1.0 } else { 1.013 };
            let mut g = Grain::new(
                end - seg,
                seg,
                speed,
                1,
                HANN,
                pan(p, self.drone.level),
                self.reverse,
            );
            g = match v {
                1 => {
                    let fc = 300.0 * libm::exp2f(5.0 * act * (0.5 + 0.5 * wave));
                    g.filter(GFilter::Low, fc, fc, 1.2)
                }
                2 => {
                    let fc = 200.0 * libm::powf(15.0, self.rng.f());
                    g.filter(GFilter::Band, fc, fc, 1.0 - 0.9 * act)
                }
                _ => g,
            };
            self.spawn(g);
        }
    }

    /// STRUM: each tick, while REPEATS lasts after an onset, the recent notes again: A the
    /// last one, ACTIVITY times a tick; B many slightly detuned copies of it; C a chain of
    /// the last notes; D that chain with every other note at double speed.
    fn tick_strum(&mut self, seg: f64) {
        if self.onset_n == 0 || self.strum_left == 0 {
            return;
        }
        self.strum_left -= 1;
        let (v, act, sr) = (self.variation, self.activity, self.sr);
        let note = seg.min(0.25 * sr as f64);
        let last = |e: &Self, j: usize| e.onset_at[(e.onset_n - 1 - j) % ONSETS];
        let (count, chain) = match v {
            0 => (1 + libm::roundf(act * 3.0) as usize, false),
            1 => (2 + libm::roundf(act * 6.0) as usize, false),
            _ => (
                (2 + libm::roundf(act * 5.0) as usize).min(self.onset_n.min(ONSETS)),
                true,
            ),
        };
        let norm = 1.0 / libm::sqrtf(count as f32);
        for j in 0..count {
            let r = &mut self.rng;
            let (start, delay, speed, gain, p) = match (v, chain) {
                (0, _) => (last(self, 0), j as f64 * seg / count as f64, 1.0, 1.0, 0.0),
                (_, false) => {
                    let d = r.f() as f64 * 0.03 * sr as f64;
                    let speed = 1.0 + 0.008 * (r.f() - 0.5);
                    let p = r.f() - 0.5;
                    (last(self, 0), d, speed, 1.0, p)
                }
                _ => {
                    let speed = if v == 3 && j % 2 == 1 { 2.0 } else { 1.0 };
                    let p = if j % 2 == 1 { -0.5 } else { 0.5 };
                    let g = libm::powf(0.85, j as f32);
                    (last(self, j), j as f64 * seg / count as f64, speed, g, p)
                }
            };
            let seg = note * speed as f64;
            let mut g = Grain::new(
                start,
                seg,
                speed,
                1,
                self.shape,
                pan(p, gain * norm),
                self.reverse,
            );
            g.delay = delay as u32;
            self.spawn(g);
        }
    }

    /// A recent piece: the last step's (`back` 0) or one up to 8 steps back.
    fn piece(&self, seg: f64, back: usize) -> f64 {
        self.hist.w as f64 - (back as f64 + 1.0) * seg - 4.0
    }

    /// BLOCKS: while the input sounds (and REPEATS steps after), each step plays a recent
    /// step: the last one, or with ACTIVITY's chance one further back, and A bursts of
    /// recent notes, B other speeds, C overlapping filtered fades, D speeds and crushing.
    fn tick_blocks(&mut self, seg: f64) {
        if self.blocks_left == 0 {
            return;
        }
        self.blocks_left -= 1;
        let (v, act, rev, shape) = (self.variation, self.activity, self.reverse, self.shape);
        let r = &mut self.rng;
        let back = if r.f() < act {
            (r.f() * 8.0) as usize
        } else {
            0
        };
        let shifted = r.f() < act;
        let speed = if (v == 1 || v == 3) && shifted {
            [0.5, 2.0, 1.5][(r.f() * 3.0) as usize % 3]
        } else {
            1.0
        };
        let crush = v == 3 && r.f() < act;
        let (bits, hold) = (4.0 + 5.0 * r.f(), 1 + (r.f() * 3.0) as u32);
        let cut = 400.0 * libm::powf(10.0, r.f());
        let burst = v == 0 && r.f() < 0.5 * act;
        let p = (r.f() - 0.5) * act;
        let start = self.piece(seg, back);
        let mut g = if v == 2 {
            Grain::new(start - seg, 2.0 * seg, 1.0, 1, 0.1, pan(p, 0.8), rev).filter(
                GFilter::Low,
                cut,
                cut,
                1.2,
            )
        } else {
            let mut g = Grain::new(start, seg, speed, u32::MAX, shape, pan(p, 1.0), rev);
            g.min_len = seg as u32;
            g
        };
        if crush {
            g = g.crush(bits, hold);
        }
        self.spawn(g);
        if burst && self.onset_n > 0 {
            let n = 2 + (self.rng.f() * 3.0) as usize;
            let note = (seg / n as f64).min(0.2 * self.sr as f64);
            for j in 0..n.min(self.onset_n) {
                let at = self.onset_at[(self.onset_n - 1 - j) % ONSETS];
                let mut g = Grain::new(at, note, 1.0, 1, 0.2, pan(0.0, 0.7), rev);
                g.delay = (j as f64 * seg / n as f64) as u32;
                self.spawn(g);
            }
        }
    }

    /// INTERRUPT: each step, with REPEATS' chance, a glitch takes the live input's place
    /// for the step (the input runs through the effect path otherwise, so at MIX 100 % it
    /// is truly cut): A stuttered pieces, B pitch-shifted, C swept and echoed, D crushed,
    /// reversed and shifted. ACTIVITY widens each.
    fn tick_interrupt(&mut self, seg: f64) {
        let (v, act, rev) = (self.variation, self.activity, self.reverse);
        let chance = 0.08 + 0.85 * self.repeats;
        let r = &mut self.rng;
        if r.f() >= chance {
            self.duck = 0.0;
            return;
        }
        self.duck = 1.0;
        let back = (r.f() * (1.0 + 7.0 * act)) as usize;
        let (a, b, c) = (r.f(), r.f(), r.f());
        let start = self.piece(seg, back);
        let g = match v {
            0 => {
                let n = [1u32, 2, 4, 8][((a * (1.0 + 3.0 * act)) as usize).min(3)];
                Grain::new(start, seg / n as f64, 1.0, n, 0.5, pan(0.0, 1.0), rev)
            }
            1 | 3 => {
                let speed = [0.5, 2.0, 1.5, 0.75][(a * 4.0) as usize % 4];
                let mut g = Grain::new(
                    start,
                    seg,
                    speed,
                    u32::MAX,
                    0.5,
                    pan(0.0, 1.0),
                    rev ^ (v == 3 && b < 0.5),
                );
                g.min_len = seg as u32;
                if v == 3 {
                    g = g.crush(3.0 + 6.0 * (1.0 - act) * c, 1 + (c * 4.0) as u32);
                }
                g
            }
            _ => {
                let (f0, f1) = if b < 0.5 {
                    (300.0, 6000.0)
                } else {
                    (6000.0, 300.0)
                };
                let g = Grain::new(start, seg, 1.0, 1, 0.5, pan(-0.3, 1.0), rev).filter(
                    GFilter::Low,
                    f0,
                    f1,
                    1.0,
                );
                let mut echo = g;
                echo.gain = pan(0.3, 0.5);
                echo.delay = (seg * 0.5) as u32;
                self.spawn(echo);
                g
            }
        };
        self.spawn(g);
    }

    /// ARP: the last notes in turn, a step each, ACTIVITY's 2 to 8 of them; REPEATS is how
    /// many times round after the last note. B gives each step a speed, C a filter, D a
    /// crush.
    fn tick_arp(&mut self, seg: f64) {
        if self.onset_n == 0 || self.arp_left == 0 {
            return;
        }
        let steps = 2 + libm::roundf(self.activity * 6.0) as usize;
        let avail = steps.min(self.onset_n).min(ONSETS);
        let j = self.arp_i % avail;
        self.arp_i += 1;
        if j == avail - 1 {
            self.arp_left -= 1;
        }
        let at = self.onset_at[(self.onset_n - avail + j) % ONSETS];
        let note = seg.min(0.25 * self.sr as f64);
        let v = self.variation;
        let speed = if v == 1 { self.arp_speed[j] } else { 1.0 };
        let p = if j % 2 == 1 { -0.3 } else { 0.3 };
        let mut g = Grain::new(
            at,
            note * speed as f64,
            speed,
            1,
            self.shape,
            pan(p, 1.0),
            self.reverse,
        );
        if v == 2 {
            let kind = if j.is_multiple_of(2) {
                GFilter::Low
            } else {
                GFilter::Band
            };
            g = g.filter(kind, self.arp_cut[j], self.arp_cut[j], 0.7);
        }
        if v == 3 {
            g = g.crush(self.arp_bits[j], 1 + j as u32 % 3);
        }
        self.spawn(g);
    }

    /// MULTIDELAY's taps on one frame: ACTIVITY's 1 to 8 of the variation's pattern
    /// (PATTERN), or of the plain one each changed (WARP: A a low-pass opening with the
    /// input's level, B a resonant band-pass, C a pitch shift, D a fade to double speed).
    fn frame_taps(&mut self, step: f64) -> [f32; 2] {
        let sr = self.sr;
        let n = 1 + (self.activity * 7.99) as usize;
        let (warp, v) = (self.fx == Fx::Warp, self.variation);
        let pattern = if warp { &PATTERNS[0] } else { &PATTERNS[v] };
        let now = self.hist.w as f64 - 1.0;
        let max_d = self.hist.cap() - 0.5 * sr as f64;
        let kd = 1.0 / (0.05 * sr as f64);
        let win = SHIFT_SEC * sr;
        let level = (4.0 * self.onsets.slow).min(1.0);
        let mut out = [0.0f32; 2];
        for k in 0..n {
            let target = (pattern[k] as f64 * step).min(max_d);
            if self.tap_d[k] < 0.0 {
                self.tap_d[k] = target;
            }
            self.tap_d[k] += (target - self.tap_d[k]) * kd;
            let d = self.tap_d[k];
            let gain = libm::powf(0.8, k as f32);
            let g = pan(if k % 2 == 0 { 0.4 } else { -0.4 }, gain);
            let t = &mut self.tap_st[k];
            let mut x = if warp && (v == 2 || v == 3) {
                let ratio = if v == 2 { WARP_RATIOS[k] } else { 2.0 };
                let ph = t.ph + (1.0 - ratio) / win;
                t.ph = ph - libm::floorf(ph);
                let mut y = [0.0f32; 2];
                for h in 0..2 {
                    let ph = (t.ph + 0.5 * h as f32) % 1.0;
                    let e = libm::sinf(PI * ph);
                    let s = self.hist.read(now - d - (win * ph) as f64);
                    y[0] += s[0] * e * e;
                    y[1] += s[1] * e * e;
                }
                if v == 3 {
                    t.xf += (0.3 + 0.1 * k as f32) / sr;
                    let m = 0.5 + 0.5 * libm::sinf(2.0 * PI * t.xf);
                    let plain = self.hist.read(now - d);
                    [
                        plain[0] + (y[0] - plain[0]) * m,
                        plain[1] + (y[1] - plain[1]) * m,
                    ]
                } else {
                    y
                }
            } else {
                self.hist.read(now - d)
            };
            if warp && v == 0 {
                let fc = 300.0 * libm::exp2f(5.5 * level);
                let a = 1.0 - libm::expf(-2.0 * PI * (fc / sr).min(0.45));
                for (lp, xc) in t.lp.iter_mut().zip(x.iter_mut()) {
                    *lp += (*xc - *lp) * a;
                    *xc = *lp;
                }
            }
            if warp && v == 1 {
                let fc = 300.0 * libm::exp2f(0.6 * k as f32);
                let xx = PI * fc / sr;
                let gg = xx * (1.0 + xx * xx / 3.0);
                let kq = 0.3;
                let a1 = 1.0 / (1.0 + gg * (gg + kq));
                let (a2, a3) = (gg * a1, gg * gg * a1);
                for c in 0..2 {
                    let [ic1, ic2] = &mut t.st[c];
                    let v3 = x[c] - *ic2;
                    let v1 = a1 * *ic1 + a2 * v3;
                    let v2 = *ic2 + a2 * *ic1 + a3 * v3;
                    *ic1 = 2.0 * v1 - *ic1;
                    *ic2 = 2.0 * v2 - *ic2;
                    x[c] = v1 * kq * 3.0;
                }
            }
            out[0] += x[0] * g[0];
            out[1] += x[1] * g[1];
        }
        out
    }

    /// The taps' gains added up (feedback is scaled by it, so the loop stays under 1).
    fn taps_gain(&self) -> f32 {
        let n = 1 + (self.activity * 7.99) as usize;
        (0..n).map(|k| libm::powf(0.8, k as f32)).sum()
    }

    /// The left footswitch with the looper on.
    fn loop_rec(&mut self) {
        let lp = &mut self.lp;
        match lp.state {
            Loop::Empty => self.loop_start(),
            Loop::Rec if !self.loop_burst => self.loop_close(),
            Loop::Rec => {}
            _ if self.loop_burst => self.loop_start(),
            Loop::Play => {
                self.loop_finish_undo();
                self.lp.state = Loop::Dub;
            }
            Loop::Dub => self.lp.state = Loop::Play,
            Loop::Stopped => {
                lp.state = Loop::Play;
                lp.pos = if self.loop_reverse {
                    lp.len as f64 - 1.0
                } else {
                    0.0
                };
                lp.stopping = false;
                lp.fade = if self.loop_shape == 2 || self.fade_time <= 0.0 {
                    1.0
                } else {
                    0.0
                };
            }
        }
    }
    /// A new phrase: recording from the start (with QUANTIZE, the effect's beat with it).
    fn loop_start(&mut self) {
        let lp = &mut self.lp;
        lp.state = Loop::Rec;
        lp.rec = 0;
        lp.len = 0;
        lp.stopping = false;
        lp.zero_at = None;
        lp.dub_on = true;
        if self.loop_quantize {
            self.beat = 0.0;
        }
    }
    /// The phrase closes (QUANTIZE: rounded to the nearest beat) and plays, or overdubs.
    fn loop_close(&mut self) {
        let bf = 60.0 / self.bpm() * self.sr;
        let lp = &mut self.lp;
        let mut len = lp.rec.max(1);
        if self.loop_quantize {
            let beats = libm::roundf(len as f32 / bf).max(1.0);
            len = ((beats * bf) as usize).min(lp.cap);
            for i in lp.rec..len {
                for c in 0..2 {
                    lp.base[c][i] = 0.0;
                    lp.dub[c][i] = 0;
                }
            }
            self.beat = 0.0;
        }
        lp.len = len;
        lp.pos = if self.loop_reverse {
            len as f64 - 1.0
        } else {
            0.0
        };
        lp.state = if self.loop_order && !self.loop_burst {
            Loop::Dub
        } else {
            Loop::Play
        };
        lp.stopping = false;
        lp.fade = if self.loop_shape == 2 || self.fade_time <= 0.0 {
            1.0
        } else {
            0.0
        };
    }
    fn loop_stop(&mut self) {
        match self.lp.state {
            Loop::Rec => {
                self.loop_close();
                self.lp.state = Loop::Stopped;
            }
            Loop::Play | Loop::Dub => {
                self.lp.state = Loop::Play;
                if self.loop_shape == 1 || self.fade_time <= 0.0 {
                    self.lp.state = Loop::Stopped;
                } else {
                    self.lp.stopping = true;
                }
            }
            _ => {}
        }
    }
    /// The overdubs mixed down into the phrase (before it is saved, GL p.18).
    fn loop_flatten(&mut self) {
        if !matches!(self.lp.state, Loop::Play | Loop::Dub | Loop::Stopped) {
            return;
        }
        let lp = &mut self.lp;
        if lp.dub_on && lp.zero_at.is_none() {
            for c in 0..2 {
                for (b, d) in lp.base[c][..lp.len].iter_mut().zip(&lp.dub[c][..lp.len]) {
                    *b += *d as f32 / LOOP_SCALE;
                }
            }
        }
        lp.dub_on = false;
        lp.zero_at = Some(0);
    }

    /// An overdub starting while an undo is still clearing: clear the rest now.
    fn loop_finish_undo(&mut self) {
        if let Some(from) = self.lp.zero_at.take() {
            let len = self.lp.len;
            let from = from.min(len);
            for c in 0..2 {
                self.lp.dub[c][from..len].fill(0);
            }
            self.lp.dub_on = true;
        }
    }

    /// The looper's playback for a block (and where each frame overdubs).
    fn loop_play(&mut self, n: usize) {
        let sr = self.sr;
        let oct = if self.tempo_mode {
            self.loop_speed
        } else {
            libm::roundf(self.loop_speed)
        };
        let speed = libm::exp2(oct as f64);
        let dir = if self.loop_reverse { -1.0 } else { 1.0 };
        let level = self.loop_level * 1.25;
        let fade_s = 8.0 * self.fade_time * self.fade_time;
        let step = if fade_s > 0.0 {
            1.0 / (fade_s * sr)
        } else {
            1.0
        };
        let lp = &mut self.lp;
        // An undo clears the overdubs a slice a block.
        if let Some(from) = lp.zero_at {
            let from = from.min(lp.len);
            let to = (from + UNDO_CHUNK).min(lp.len);
            for c in 0..2 {
                lp.dub[c][from..to].fill(0);
            }
            if to >= lp.len {
                lp.zero_at = None;
                lp.dub_on = true;
            } else {
                lp.zero_at = Some(to);
            }
        }
        for i in 0..n {
            let playing = matches!(lp.state, Loop::Play | Loop::Dub) && lp.len > 0;
            if !playing {
                lp.out[0][i] = 0.0;
                lp.out[1][i] = 0.0;
                lp.at[i] = lp.rec as u32;
                continue;
            }
            let len = lp.len;
            let j = libm::floor(lp.pos);
            let f = (lp.pos - j) as f32;
            let j = (j as usize).min(len - 1);
            let k = if j + 1 >= len { 0 } else { j + 1 };
            let target = if lp.stopping { 0.0 } else { 1.0 };
            if lp.fade < target {
                lp.fade = (lp.fade + step).min(1.0);
            } else if lp.fade > target {
                lp.fade = (lp.fade - step).max(0.0);
            }
            let g = level * lp.fade;
            for c in 0..2 {
                let at = |q: usize| {
                    lp.base[c][q]
                        + if lp.dub_on {
                            lp.dub[c][q] as f32 / LOOP_SCALE
                        } else {
                            0.0
                        }
                };
                lp.out[c][i] = (at(j) + (at(k) - at(j)) * f) * g;
            }
            lp.at[i] = (libm::round(lp.pos) as usize % len) as u32;
            lp.pos += dir * speed;
            if lp.pos >= len as f64 {
                lp.pos -= len as f64;
            } else if lp.pos < 0.0 {
                lp.pos += len as f64;
            }
            if lp.stopping && lp.fade <= 0.0 {
                lp.state = Loop::Stopped;
                lp.stopping = false;
            }
        }
    }

    /// The looper takes frame `i` of the block: a new phrase's frame, or an overdub.
    fn loop_take(&mut self, i: usize, x: [f32; 2]) {
        let lp = &mut self.lp;
        let q = |v: f32| libm::roundf((v * LOOP_SCALE).clamp(-32767.0, 32767.0)) as i16;
        match lp.state {
            Loop::Rec => {
                for c in 0..2 {
                    lp.base[c][lp.rec] = x[c];
                    lp.dub[c][lp.rec] = 0;
                }
                lp.rec += 1;
                if lp.rec >= lp.cap {
                    self.loop_close();
                }
            }
            Loop::Dub if !lp.stopping => {
                let p = lp.at[i] as usize;
                if p < lp.len {
                    for c in 0..2 {
                        let v = lp.dub[c][p] as f32 / LOOP_SCALE + x[c];
                        lp.dub[c][p] = q(v);
                    }
                }
            }
            _ => {}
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
    const ACTIONS: &'static [&'static str] =
        &["tap", "rec", "rec_up", "stop", "undo", "erase", "flatten"];
    const SAMPLES: &'static [&'static str] = &["loop"];
    const INDICATORS: &'static [&'static str] = &[
        "bpm",
        "beat",
        "holding",
        "onsets",
        "loop_state",
        "loop_secs",
        "loop_pos",
    ];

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
            seq: Seq {
                slices: [0.0; SEQ_STEPS],
                cells: [[CELL; SEQ_STEPS]; SEQ_LAYERS],
                step: 0,
                left: 0,
            },
            drone: Drone::default(),
            started: 0,
            cloud: 0.0,
            last_wet: [0.0; 2],
            onset_at: [0.0; ONSETS],
            onset_n: 0,
            strum_left: 0,
            blocks_left: 0,
            duck: 0.0,
            duck_sm: 0.0,
            arp_i: 0,
            arp_left: 0,
            arp_speed: [1.0; ONSETS],
            arp_cut: [0.0; ONSETS],
            arp_bits: [0.0; ONSETS],
            tap_st: [Tap::default(); TAPS],
            tap_d: [-1.0; TAPS],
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
            looper_on: false,
            loop_speed: 0.0,
            loop_reverse: false,
            loop_pre: false,
            loop_quantize: false,
            loop_only: false,
            loop_burst: false,
            loop_order: false,
            loop_shape: 0,
            loop_level: 0.8,
            fade_time: 0.2,
            lp: {
                let cap = ((LOOP_SEC * sample_rate) as usize).min(LOOP_FRAMES_MAX);
                Looper2 {
                    base: [vec![0.0; cap], vec![0.0; cap]],
                    dub: [vec![0; cap], vec![0; cap]],
                    cap,
                    state: Loop::Empty,
                    len: 0,
                    rec: 0,
                    pos: 0.0,
                    stopping: false,
                    fade: 0.0,
                    dub_on: true,
                    zero_at: None,
                    out: [vec![0.0; MAX_FRAMES], vec![0.0; MAX_FRAMES]],
                    at: vec![0; MAX_FRAMES],
                    dry: [vec![0.0; MAX_FRAMES], vec![0.0; MAX_FRAMES]],
                }
            },
            fresh: true,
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
            "looper" => self.looper_on = on,
            "loop_speed" => self.loop_speed = v,
            "loop_reverse" => self.loop_reverse = on,
            "loop_pre" => self.loop_pre = on,
            "loop_quantize" => self.loop_quantize = on,
            "loop_only" => self.loop_only = on,
            "loop_burst" => self.loop_burst = on,
            "loop_order" => self.loop_order = on,
            "loop_shape" => self.loop_shape = (libm::roundf(v) as usize).min(2),
            "loop_level" => self.loop_level = v,
            "fade_time" => self.fade_time = v,
            _ => {}
        }
    }

    fn action(&mut self, k: usize) {
        match k {
            0 => self.tap(),
            1 => self.loop_rec(),
            2 => {
                if self.loop_burst && self.lp.state == Loop::Rec {
                    self.loop_close();
                }
            }
            3 => self.loop_stop(),
            4 => {
                // Undo: back to the first phrase; the overdubs are cleared over a few blocks.
                if matches!(self.lp.state, Loop::Play | Loop::Dub | Loop::Stopped) {
                    if self.lp.state == Loop::Dub {
                        self.lp.state = Loop::Play;
                    }
                    self.lp.dub_on = false;
                    self.lp.zero_at = Some(0);
                }
            }
            6 => self.loop_flatten(),
            5 => {
                // Erased: nothing left to clear either (DK9.10a), the next phrase starts
                // with an empty overdub layer.
                self.lp.state = Loop::Empty;
                self.lp.len = 0;
                self.lp.rec = 0;
                self.lp.stopping = false;
                self.lp.zero_at = None;
                self.lp.dub_on = true;
            }
            _ => {}
        }
    }

    fn transport(&mut self, t: &Transport) {
        self.desk_bpm = if t.bpm > 1.0 { t.bpm } else { 120.0 };
        self.desk_beat = t.running.then_some(t.beat);
    }

    fn sample_room(&mut self, k: usize, frames: usize) -> Option<[&mut [f32]; 2]> {
        // The page writes a saved loop over the phrase (between blocks): the looper stops
        // using it until it is loaded.
        if k != 0 || frames == 0 || frames > self.lp.cap {
            return None;
        }
        self.lp.state = Loop::Empty;
        self.lp.len = 0;
        self.lp.zero_at = None;
        let [l, r] = &mut self.lp.base;
        Some([&mut l[..frames], &mut r[..frames]])
    }

    fn sample_loaded(&mut self, k: usize, frames: usize, _rate: f32) {
        // The face hands it over at the engine's rate; it plays from the start, without
        // the overdubs (cleared a slice a block).
        if k != 0 || frames == 0 || frames > self.lp.cap {
            return;
        }
        let lp = &mut self.lp;
        lp.len = frames;
        lp.rec = 0;
        lp.pos = if self.loop_reverse {
            frames as f64 - 1.0
        } else {
            0.0
        };
        lp.state = Loop::Play;
        lp.stopping = false;
        lp.fade = if self.loop_shape == 2 || self.fade_time <= 0.0 {
            1.0
        } else {
            0.0
        };
        lp.dub_on = false;
        lp.zero_at = Some(0);
    }

    fn sample(&self, k: usize) -> Option<([&[f32]; 2], f32)> {
        let lp = &self.lp;
        (k == 0 && lp.len > 0 && lp.state != Loop::Rec)
            .then(|| ([&lp.base[0][..lp.len], &lp.base[1][..lp.len]], self.sr))
    }

    fn indicator(&self, k: usize) -> f32 {
        match k {
            0 => self.bpm(),
            1 => (self.beat - 4.0 * libm::floor(self.beat / 4.0)) as f32,
            2 => self.hist.hold.is_some() as u8 as f32,
            3 => self.onsets.count as f32,
            4 => match self.lp.state {
                Loop::Empty => 0.0,
                Loop::Rec => 1.0,
                Loop::Play => 2.0,
                Loop::Dub => 3.0,
                Loop::Stopped => 4.0,
            },
            5 => {
                (if self.lp.state == Loop::Rec {
                    self.lp.rec
                } else {
                    self.lp.len
                }) as f32
                    / self.sr
            }
            6 => (self.lp.pos / self.lp.len.max(1) as f64) as f32,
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
        let step_frames = step * 60.0 / bpm as f64 * sr as f64;
        let k_duck = 1.0 - libm::expf(-1.0 / (0.003 * sr));
        let seg = (step * 60.0 / bpm as f64 * sr as f64)
            .clamp((SEG_MIN_SEC * sr) as f64, (SEG_MAX_SEC * sr) as f64);
        // HOLD: the history stops at the last bar (what has been written of it). The
        // looper clears it and keeps it out of use.
        match (self.hold && !self.looper_on, self.hist.hold.is_some()) {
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
        // The looper: before the effect (PRE-FX), instead of it (LOOPER ONLY), or after.
        let on = self.looper_on;
        let pre = on && self.loop_pre && !self.loop_only;
        let only = on && self.loop_only;
        if on {
            self.loop_play(n);
        }
        for i in 0..n {
            for c in 0..2 {
                self.lp.dry[c][i] = inp[c][i] + if pre { self.lp.out[c][i] } else { 0.0 };
            }
        }
        for i in 0..n {
            let x = [self.lp.dry[0][i], self.lp.dry[1][i]];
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
                self.onset();
            }
            // BLOCKS plays while the input sounds, and REPEATS steps after.
            if self.onsets.slow > 0.003 {
                self.blocks_left = self.passes() + 1;
            }
            // HAZE feeds its wash back in, MULTIDELAY its taps (REPEATS), kept within bounds.
            let fb = match self.fx {
                Fx::Haze => 0.9 * self.repeats,
                Fx::Pattern | Fx::Warp => 0.85 * self.repeats / self.taps_gain(),
                _ => 0.0,
            };
            let x = if fb > 0.0 {
                [
                    x[0] + (fb * self.last_wet[0]).clamp(-1.0, 1.0),
                    x[1] + (fb * self.last_wet[1]).clamp(-1.0, 1.0),
                ]
            } else {
                x
            };
            self.hist.write(x);
            let b = self.beat + beats_per_frame;
            let ticked = libm::floor(b / step) != libm::floor(self.beat / step) || self.frames == 0;
            self.beat = b;
            self.frames += 1;
            if only {
                // The effects rest; the loop is the wet path.
                self.wet[0][i] = self.lp.out[0][i];
                self.wet[1][i] = self.lp.out[1][i];
                self.last_wet = [0.0; 2];
                continue;
            }
            if ticked {
                self.tick(seg);
            }
            self.frame(seg);
            let mut acc = [0.0f32; 2];
            let glide = if self.fx == Fx::Glide {
                let [a, b] = self.glide_octave();
                [libm::exp2f(a), libm::exp2f(b)]
            } else {
                [1.0; 2]
            };
            for g in self.grains.iter_mut().filter(|g| g.on) {
                let y = g.next(&self.hist, glide, sr);
                acc[0] += y[0];
                acc[1] += y[1];
            }
            match self.fx {
                Fx::Pattern | Fx::Warp => {
                    let y = self.frame_taps(step_frames);
                    acc[0] += y[0];
                    acc[1] += y[1];
                }
                Fx::Interrupt => {
                    self.duck_sm += (self.duck - self.duck_sm) * k_duck;
                    let live = 1.0 - self.duck_sm;
                    acc[0] += x[0] * live;
                    acc[1] += x[1] * live;
                }
                _ => {}
            }
            self.last_wet = acc;
            self.wet[0][i] = acc[0];
            self.wet[1][i] = acc[1];
        }
        // Pitch modulation: two short delays swung a quarter-cycle apart.
        let k10 = 1.0 - libm::expf(-1.0 / (0.01 * sr));
        let rate = MOD_RATE_MIN * libm::powf(MOD_RATE_MAX / MOD_RATE_MIN, self.mod_rate);
        let dphi = 2.0 * PI * rate / sr;
        let swing = MOD_MS * 1e-3 * sr;
        if self.fresh {
            self.depth_sm = self.mod_depth;
        }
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
        if self.fresh {
            self.fresh = false;
            self.mix_sm = self.mix;
            self.gain_sm = gain;
        }
        let post = on && !pre && !only;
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
            // The input passes untouched; all CRUMB adds (the wet path, a pre-FX loop in
            // the dry path, a post-FX loop) is soft-limited at 2.0 (DK9.12).
            let x = [inp[0][i], inp[1][i]];
            let add = [
                (self.lp.dry[0][i] - x[0]) * dg + y[0] * wg,
                (self.lp.dry[1][i] - x[1]) * dg + y[1] * wg,
            ];
            let m = [x[0] * dg + soft(add[0]), x[1] * dg + soft(add[1])];
            if on {
                // Post-FX it records CRUMB's output; otherwise the input.
                let src = if post { m } else { x };
                self.loop_take(i, src);
            }
            if post {
                o0[i] = x[0] * dg + soft(add[0] + self.lp.out[0][i]);
                o1[i] = x[1] * dg + soft(add[1] + self.lp.out[1][i]);
            } else {
                o0[i] = m[0];
                o1[i] = m[1];
            }
        }
    }
}

/// The level limit on what CRUMB adds: unity up to 1.0, then bending smoothly (the slope
/// is 1 at 1.0) towards 2.0, which it never passes (DK9.12).
fn soft(x: f32) -> f32 {
    let a = x.abs();
    if a <= 1.0 {
        x
    } else {
        (2.0 - 1.0 / a).copysign(x)
    }
}

/// CRUMB as a kit instrument.
pub type Crumb = Engine<Effect>;
