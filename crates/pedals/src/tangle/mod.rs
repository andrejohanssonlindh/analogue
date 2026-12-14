//! TANGLE (DK5.1): a chance-driven capture looper. It keeps listening to its input.
//! CAPTURE freezes the last few seconds into one of three slots. Each slot plays its
//! capture back through a 16-step pattern of slices (RHYTHM) or overlapping grains
//! (TEXTURE). The pattern comes from a seed plus a WEAVE amount: at 0 the slot is a plain
//! loop of the capture; as WEAVE rises, steps jump to other slices, reverse, repitch,
//! ratchet, rest and spread across the stereo field.
//!
//! FXboard's tangle node (refs/fxboard engine/src/nodes/tangle.rs) ported: its DSP and its
//! pattern generation unchanged, on libm; its transport (ticks, 24 a beat) from the desk's
//! beat position at the start of each block; its buffers allocated once, when the pedal
//! is made. What FXboard's control thread did (WEAVE's detents rolling seeds, the pattern
//! history, the selected slot's settings on the shared knobs) is TANGLE's face: the engine
//! plays each slot's own hidden seed, weave, mode and pitch. CAPTURE and CLEAR act on the
//! SLOT control (FXboard passed the slot with the action). A capture is read out through
//! the slot's sample (the face keeps it in the library, `captures` says when); a sample
//! from the library comes in through the slot's sample room, the buffer not playing.

pub mod params;
#[cfg(test)]
mod tests;

use crate::{Engine, Pedal};
use alloc::vec;
use alloc::vec::Vec;
use core::f32::consts::{FRAC_PI_4, PI, SQRT_2};
use kit::params::ControlInfo;
use kit::transport::Transport;

pub const STEPS: usize = 16;
pub const SLOTS: usize = 3;
const VOICES: usize = 32;
pub const MAX_SEC: f32 = 4.0;

// FXboard's parameter numbers (its set_param takes values in their own units). WEAVE,
// MODE, PITCH and SLOT (0, 5, 6, 11) are the face's: the engine plays the per-slot values.
pub const P_WEAVE: usize = 0;
pub const P_MIX: usize = 1;
pub const P_LENGTH: usize = 2;
pub const P_RATE: usize = 3;
pub const P_DIV: usize = 4;
pub const P_MODE: usize = 5;
pub const P_PITCH: usize = 6;
pub const P_SYNC: usize = 7;
pub const P_LEVEL0: usize = 8;
pub const P_SLOT: usize = 11;
pub const P_SLOTPARAM0: usize = 12;
/// CAPTURE grabs what already played (0) or records what comes next (1).
pub const P_WHEN: usize = 24;
/// Pass the input through at full level whatever MIX is set to.
pub const P_LISTEN: usize = 25;
/// 1 = playing, 0 = paused (loops stop, capturing still works).
pub const P_PLAY: usize = 26;

pub const SP_SEED: usize = 0;
pub const SP_WEAVE: usize = 1;
pub const SP_MODE: usize = 2;
pub const SP_PITCH: usize = 3;
pub const SP_COUNT: usize = 4;

pub const A_CAPTURE: usize = 0;
pub const A_CLEAR: usize = 1;

/// LENGTH and RATE: FXboard's log ranges.
const LENGTH_MIN: f32 = 0.25;
const LENGTH_MAX: f32 = 4.0;
const RATE_MIN: f32 = 0.25;
const RATE_MAX: f32 = 4.0;
/// The desk transport's ticks (FXboard's clock): 24 a beat.
const TICKS_PER_BEAT: f64 = 24.0;

const DIV_TICKS: [f64; 4] = [3.0, 6.0, 12.0, 24.0]; // 1/32, 1/16, 1/8, 1/4
/// Intervals for SCALE pitch mode, most "consonant" first. WEAVE widens the pick.
const SCALE: [f32; 11] = [
    0.0, 12.0, -12.0, 7.0, 5.0, -5.0, 3.0, 10.0, 19.0, -7.0, 24.0,
];

/// Capture buffer size in frames.
pub fn capacity(sr: f32) -> usize {
    (MAX_SEC * sr) as usize + 8
}

fn rem_euclid(a: f64, b: f64) -> f64 {
    let r = a % b;
    if r < 0.0 { r + b } else { r }
}

/// Small fast PRNG (SplitMix64) so patterns are reproducible from a seed.
#[derive(Clone, Copy)]
struct Rng(u64);
impl Rng {
    fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
    fn f(&mut self) -> f32 {
        (self.next_u64() >> 40) as f32 / (1u64 << 24) as f32
    }
}

#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub(crate) struct Step {
    /// Slice start as a fraction of the capture.
    pos: f32,
    rev: bool,
    semis: f32,
    ratchet: u8,
    gate: f32,
    gain: f32,
    pan: f32,
    /// Grain length in seconds (TEXTURE).
    grain: f32,
    /// Random spread of grain start, fraction of the capture (TEXTURE).
    spray: f32,
    /// Fade-in as a fraction of the slice (RHYTHM). 0 = a plain 2 ms edge.
    att: f32,
    /// How hard the slice decays over its length (RHYTHM): 0 flat, 1 a short pluck.
    dec: f32,
    /// Where the grain window peaks, 0..1 (TEXTURE). 0.5 = symmetric Hann.
    skew: f32,
}

/// Forward recording ("NEXT" capture) in progress.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Rec {
    Idle,
    /// FREE: samples recorded so far, and how many to take.
    Free {
        done: usize,
        target: usize,
    },
    /// CLOCK: waiting for the next step to start.
    SyncWait,
    /// CLOCK: recording since global step `start`, for `steps` steps.
    Sync {
        start: i64,
        steps: i64,
    },
}

struct Slot {
    bufs: [[Vec<f32>; 2]; 2],
    len: [usize; 2],
    cur: usize,
    seed: u32,
    weave: f32,
    mode: u8,  // 0 texture, 1 rhythm
    pitch: u8, // 0 random, 1 scale
    dirty: bool,
    steps: [Step; STEPS],
    level: f32,
    level_s: f32,
    step: usize,
    /// Free mode: samples until the next step.
    ctr: f64,
    /// Sync mode: last global step index seen, and the step that counts as 0.
    last_g: i64,
    offset: i64,
    step_len: f64,
    sub_left: u8,
    sub_ctr: f64,
    sub_len: f64,
    grain_ctr: f64,
    capture_pending: bool,
    rec: Rec,
    /// Randomness for grains, reset from the seed at the top of every cycle so a
    /// given sample + pattern always sounds the same.
    grng: Rng,
    /// Captures made into this slot (the face reads each one out into the library).
    captures: u32,
}

impl Slot {
    fn new(cap: usize, seed: u32) -> Self {
        let b = || [vec![0.0; cap], vec![0.0; cap]];
        Slot {
            bufs: [b(), b()],
            len: [0, 0],
            cur: 0,
            seed,
            weave: 0.0,
            mode: 1,
            pitch: 1,
            dirty: true,
            steps: [Step::default(); STEPS],
            level: 0.8,
            level_s: 0.8,
            step: 0,
            ctr: 0.0,
            last_g: i64::MIN,
            offset: 0,
            step_len: 1.0,
            sub_left: 0,
            sub_ctr: 0.0,
            sub_len: 0.0,
            grain_ctr: 0.0,
            capture_pending: false,
            rec: Rec::Idle,
            grng: Rng(seed as u64),
            captures: 0,
        }
    }

    fn generate(&mut self) {
        let a = self.weave.clamp(0.0, 1.0);
        let mut rng = Rng(self.seed as u64 ^ 0xA5A5_5A5A_0000_0000);
        let avail = 1 + libm::ceilf(a * (SCALE.len() - 1) as f32) as usize;
        // Envelopes come from their own stream, so adding them left every
        // saved pattern's slices, pitches and ratchets exactly as they were.
        let mut erng = Rng(self.seed as u64 ^ 0xDEC0_0A77_0000_0000);
        for i in 0..STEPS {
            // Always draw the same number of values per step, so turning WEAVE
            // with a fixed seed morphs the same pattern rather than reshuffling.
            let r: [f32; 12] = core::array::from_fn(|_| rng.f());
            let e: [f32; 5] = core::array::from_fn(|_| erng.f());
            let base = i as f32 / STEPS as f32;
            let pos = if r[0] < a {
                if r[1] < 0.5 {
                    libm::floorf(r[2] * STEPS as f32) / STEPS as f32
                } else {
                    r[2]
                }
            } else {
                base
            };
            let semis = if r[4] < a * 0.9 {
                if self.pitch == 0 {
                    (r[5] * 2.0 - 1.0) * 12.0 * a
                } else {
                    SCALE[((r[5] * avail as f32) as usize).min(avail - 1)]
                }
            } else {
                0.0
            };
            self.steps[i] = Step {
                pos,
                rev: r[3] < a * 0.4,
                semis,
                ratchet: if r[6] < a * 0.45 {
                    2 + (r[7] * 3.0) as u8
                } else {
                    1
                },
                gate: 1.0 - a * 0.75 * r[8],
                gain: if i > 0 && r[9] < a * 0.2 { 0.0 } else { 1.0 },
                pan: (r[10] * 2.0 - 1.0) * a * 0.8,
                grain: 0.18 + (0.03 + r[11] * 0.4 - 0.18) * a,
                spray: a * 0.08,
                att: if e[0] < a * 0.5 { e[1] * a * 0.5 } else { 0.0 },
                dec: if e[2] < a * 0.6 {
                    (0.25 + 0.75 * e[3]) * a
                } else {
                    0.0
                },
                skew: 0.5 + (e[4] - 0.5) * a * 0.8,
            };
        }
        self.dirty = false;
    }
}

#[derive(Clone, Copy, Default)]
struct Voice {
    active: bool,
    slot: u8,
    buf: u8,
    pos: f64,
    rate: f64,
    age: u32,
    dur: u32,
    att: u32,
    rel: u32,
    hann: bool,
    /// The next slice is expected to carry on from where this one ends, so it
    /// has no release; `trigger_slice` extends it instead of starting a new voice.
    cont: bool,
    /// A `cont` voice that wasn't extended is fading out over `rel` samples.
    tail: bool,
    gl: f32,
    gr: f32,
    /// Decay: `dgain` is multiplied by `dmul` every sample (1.0 = no decay).
    dgain: f32,
    dmul: f32,
    /// Grain window peak position (see `Step::skew`).
    skew: f32,
}

/// The pedal's effect.
pub struct Effect {
    sr: f32,
    ring: [Vec<f32>; 2],
    ring_w: usize,
    slots: [Slot; SLOTS],
    voices: [Voice; VOICES],
    mix: f32,
    mix_s: f32,
    length: f32,
    rate: f32,
    div: usize,
    sync: bool,
    forward: bool,
    listen: bool,
    listen_s: f32,
    playing: bool,
    in_peak: f32,
    voice_count: usize,
    /// The slot CAPTURE and CLEAR act on (the SLOT control).
    selected: usize,
    bpm: f32,
    tick0: f64,
    ticks_per_frame: f64,
}

impl Effect {
    fn capture(&mut self, s: usize, len: usize) {
        let cap = self.ring[0].len();
        let len = len.clamp(64, cap - 8);
        let slot = &mut self.slots[s];
        let dst = 1 - slot.cur;
        let start = (self.ring_w + cap - len) % cap;
        for ch in 0..2 {
            let first = (cap - start).min(len);
            slot.bufs[dst][ch][..first].copy_from_slice(&self.ring[ch][start..start + first]);
            if first < len {
                slot.bufs[dst][ch][first..len].copy_from_slice(&self.ring[ch][..len - first]);
            }
        }
        slot.len[dst] = len;
        slot.cur = dst;
        // FXboard sent a copy out to be saved; here the face reads the slot's sample.
        slot.captures = slot.captures.wrapping_add(1);
    }

    /// A sample was written into slot `s`'s spare buffer: play it from the top.
    fn load(&mut self, s: usize, n: usize) {
        let slot = &mut self.slots[s];
        let dst = 1 - slot.cur;
        if n < 64 || n > slot.bufs[dst][0].len() {
            return;
        }
        slot.len[dst] = n;
        slot.cur = dst;
        slot.rec = Rec::Idle;
        slot.capture_pending = false;
        slot.step = STEPS - 1;
        slot.ctr = 1.0; // first step fires on the next sample, then exactly every step
    }

    /// End a FREE forward recording: the last `n` samples are exactly what was
    /// played since CAPTURE was pressed. Start looping it from step 0.
    fn finish_free_rec(&mut self, s: usize, n: usize) {
        self.slots[s].rec = Rec::Idle;
        if n < 64 {
            return;
        }
        self.capture(s, n);
        let slot = &mut self.slots[s];
        slot.step = STEPS - 1;
        slot.ctr = 1.0; // first step fires on the next sample, then exactly every step
    }

    fn spawn(&mut self, v: Voice) {
        // Free voice, else steal the one closest to finishing.
        let idx = self
            .voices
            .iter()
            .position(|x| !x.active)
            .unwrap_or_else(|| {
                let mut best = 0;
                let mut left = u32::MAX;
                for (i, x) in self.voices.iter().enumerate() {
                    let l = x.dur.saturating_sub(x.age);
                    if l < left {
                        left = l;
                        best = i;
                    }
                }
                best
            });
        self.voices[idx] = v;
    }

    /// Start one rhythm slice for slot `s`, or extend the voice that already
    /// plays exactly up to this point (keeps WEAVE=0 a seamless loop).
    /// `next` is the slice due when this one ends, and the time until it.
    fn trigger_slice(&mut self, s: usize, st: Step, dur: f64, next: (Step, f64)) {
        let slot = &self.slots[s];
        let cur = slot.cur;
        let len = slot.len[cur];
        if len == 0 || st.gain == 0.0 {
            return;
        }
        let lenf = len as f64;
        let rate = slice_rate(&st);
        let dur_s = dur.max(16.0) as u32;
        let start = slice_start(&st, lenf, dur_s, rate);
        let (gl, gr) = pan_gains(st.pan);

        // Will the next slice pick up exactly where this one stops?
        let (nst, until) = next;
        let ndur = (until * nst.gate as f64 / nst.ratchet.max(1) as f64).max(16.0) as u32;
        let nrate = slice_rate(&nst);
        // A slice with its own envelope never runs on into the next one.
        let cont = st.dec == 0.0
            && nst.att == 0.0
            && nst.dec == 0.0
            && nst.gain > 0.0
            && libm::fabs(until - dur_s as f64) < 2.0
            && libm::fabs(nrate - rate) < 1e-6
            && nst.pan == st.pan
            && wrap_dist(
                start + dur_s as f64 * rate,
                slice_start(&nst, lenf, ndur, nrate),
                lenf,
            ) < 2.0;
        let att = ((0.002 * self.sr).max(st.att * dur_s as f32) as u32).min(dur_s / 2);
        let dmul = if st.dec > 0.0 {
            libm::expf(-st.dec * 5.0 / dur_s as f32)
        } else {
            1.0
        };
        let rel = if cont {
            0
        } else {
            ((0.006 * self.sr) as u32).min(dur_s / 3)
        };

        for v in self.voices.iter_mut() {
            let at_end = if v.tail {
                v.age < v.dur - v.rel + 3
            } else {
                v.age + 2 >= v.dur
            };
            if v.active
                && v.cont
                && at_end
                && v.slot as usize == s
                && v.buf as usize == cur
                && libm::fabs(v.rate - rate) < 1e-6
                && libm::fabsf(v.gl - gl) < 1e-4
                && wrap_dist(v.pos, start, lenf) < 2.0
            {
                v.dur = v.age + dur_s;
                v.rel = rel;
                v.cont = cont;
                v.tail = false;
                return;
            }
        }
        self.spawn(Voice {
            active: true,
            slot: s as u8,
            buf: cur as u8,
            pos: start,
            rate,
            age: 0,
            dur: dur_s,
            att,
            rel,
            hann: false,
            cont,
            tail: false,
            gl,
            gr,
            dgain: 1.0,
            dmul,
            skew: 0.5,
        });
    }

    fn spawn_grain(&mut self, s: usize) {
        let slot = &self.slots[s];
        let len = slot.len[slot.cur];
        if len == 0 {
            return;
        }
        let st = slot.steps[slot.step];
        if st.gain == 0.0 {
            return;
        }
        let mut rng = slot.grng;
        let jitter = (rng.f() * 2.0 - 1.0) * st.spray;
        let rev = st.rev && rng.f() < 0.6;
        let rate = libm::pow(2.0, st.semis as f64 / 12.0) * if rev { -1.0 } else { 1.0 };
        let dur = (st.grain * self.sr).max(64.0) as u32;
        let pos = rem_euclid((st.pos + jitter) as f64 * len as f64, len as f64);
        let pan = (st.pan + (rng.f() * 2.0 - 1.0) * 0.3 * slot.weave).clamp(-1.0, 1.0);
        let (gl, gr) = pan_gains(pan);
        let cur = slot.cur as u8;
        self.slots[s].grng = rng;
        self.spawn(Voice {
            active: true,
            slot: s as u8,
            buf: cur,
            pos,
            rate,
            age: 0,
            dur,
            att: 0,
            rel: 0,
            hann: true,
            cont: false,
            tail: false,
            gl: gl * 0.7,
            gr: gr * 0.7,
            dgain: 1.0,
            dmul: 1.0,
            skew: st.skew,
        });
    }

    fn on_step(&mut self, s: usize, step: usize, step_len: f64) {
        let slot = &mut self.slots[s];
        slot.step = step;
        slot.step_len = step_len;
        if step == 0 {
            // Same start state every cycle: repeatable grains.
            slot.grng = Rng(slot.seed as u64 ^ 0x5EED_0000_0000);
            slot.grain_ctr = 0.0;
        }
        let st = slot.steps[step];
        if slot.mode == 1 {
            let n = st.ratchet.max(1);
            let sub = step_len / n as f64;
            slot.sub_left = n - 1;
            slot.sub_len = sub;
            slot.sub_ctr = sub;
            let next = if n > 1 {
                (st, sub)
            } else {
                (slot.steps[(step + 1) % STEPS], step_len)
            };
            self.trigger_slice(s, st, sub * st.gate as f64, next);
        }
    }

    /// FXboard's parameters, in their own units.
    pub(crate) fn set_param(&mut self, id: usize, v: f32) {
        match id {
            P_MIX => self.mix = v.clamp(0.0, 1.0),
            P_LENGTH => self.length = v.clamp(0.05, MAX_SEC),
            P_RATE => self.rate = v.clamp(0.125, 8.0),
            P_DIV => self.div = (libm::roundf(v.max(0.0)) as usize).min(3),
            P_WHEN => self.forward = v >= 0.5,
            P_LISTEN => self.listen = v >= 0.5,
            P_SLOT => self.selected = (libm::roundf(v.max(0.0)) as usize).min(SLOTS - 1),
            P_PLAY => {
                let on = v >= 0.5;
                if on && !self.playing {
                    // Resume from the top of the pattern.
                    for s in self.slots.iter_mut() {
                        s.step = STEPS - 1;
                        s.ctr = 1.0; // first step fires on the next sample, then exactly every step
                        s.sub_left = 0;
                    }
                }
                if !on {
                    for s in self.slots.iter_mut() {
                        s.sub_left = 0;
                    }
                }
                self.playing = on;
            }
            P_SYNC => {
                let on = v >= 0.5;
                if on != self.sync {
                    self.sync = on;
                    for s in self.slots.iter_mut() {
                        s.last_g = i64::MIN;
                        s.ctr = 0.0;
                    }
                }
            }
            x if (P_LEVEL0..P_LEVEL0 + SLOTS).contains(&x) => {
                self.slots[x - P_LEVEL0].level = v.clamp(0.0, 1.0)
            }
            x if (P_SLOTPARAM0..P_SLOTPARAM0 + SLOTS * SP_COUNT).contains(&x) => {
                let s = (x - P_SLOTPARAM0) / SP_COUNT;
                let slot = &mut self.slots[s];
                match (x - P_SLOTPARAM0) % SP_COUNT {
                    SP_SEED => slot.seed = v.max(0.0) as u32,
                    SP_WEAVE => slot.weave = v.clamp(0.0, 1.0),
                    SP_MODE => slot.mode = (v >= 0.5) as u8,
                    SP_PITCH => slot.pitch = (v >= 0.5) as u8,
                    _ => {}
                }
                slot.dirty = true;
            }
            _ => {}
        }
    }

    /// FXboard's actions, on slot `s`.
    pub(crate) fn trigger(&mut self, id: usize, s: usize) {
        let s = s.min(SLOTS - 1);
        match id {
            A_CAPTURE => {
                let rec = self.slots[s].rec;
                if rec != Rec::Idle {
                    // Pressed again while recording forward: stop now (FREE),
                    // or cancel the wait/recording (CLOCK, which always takes one bar).
                    match rec {
                        Rec::Free { done, .. } => self.finish_free_rec(s, done),
                        _ => self.slots[s].rec = Rec::Idle,
                    }
                } else if self.forward {
                    self.slots[s].capture_pending = false;
                    self.slots[s].rec = if self.sync {
                        Rec::SyncWait
                    } else {
                        let cap = self.ring[0].len() - 8;
                        Rec::Free {
                            done: 0,
                            target: ((self.length * self.sr) as usize).min(cap),
                        }
                    };
                } else if self.sync {
                    self.slots[s].capture_pending = true;
                } else {
                    let len = (self.length * self.sr) as usize;
                    self.capture(s, len);
                    let slot = &mut self.slots[s];
                    slot.step = STEPS - 1;
                    slot.ctr = 1.0; // first step fires on the next sample, then exactly every step
                }
            }
            A_CLEAR => {
                let slot = &mut self.slots[s];
                slot.len[slot.cur] = 0;
                slot.capture_pending = false;
                slot.rec = Rec::Idle;
                for v in self.voices.iter_mut() {
                    if v.active && v.slot as usize == s {
                        v.active = false;
                    }
                }
            }
            _ => {}
        }
    }

    #[cfg(test)]
    pub(crate) fn steps(&mut self, s: usize) -> [Step; STEPS] {
        if self.slots[s].dirty {
            self.slots[s].generate();
        }
        self.slots[s].steps
    }

    #[cfg(test)]
    fn slot_len(&self, s: usize) -> usize {
        self.slots[s].len[self.slots[s].cur]
    }
}

fn slice_rate(st: &Step) -> f64 {
    libm::pow(2.0, st.semis as f64 / 12.0) * if st.rev { -1.0 } else { 1.0 }
}

/// Where a slice starts reading: reversed slices start at their far end.
fn slice_start(st: &Step, len: f64, dur_s: u32, rate: f64) -> f64 {
    let mut start = st.pos as f64 * len;
    if st.rev {
        start += dur_s as f64 * libm::fabs(rate);
    }
    rem_euclid(start, len)
}

/// Hann window whose peak sits at `p` (0..1) instead of the middle.
/// At p = 0.5 it is exactly the plain Hann window.
fn skewed_hann(x: f32, p: f32) -> f32 {
    let p = p.clamp(0.05, 0.95);
    if x < p {
        0.5 - 0.5 * libm::cosf(PI * x / p)
    } else {
        0.5 + 0.5 * libm::cosf(PI * (x - p) / (1.0 - p))
    }
}

fn wrap_dist(a: f64, b: f64, len: f64) -> f64 {
    let d = libm::fabs(rem_euclid(a, len) - rem_euclid(b, len));
    d.min(len - d)
}

fn pan_gains(p: f32) -> (f32, f32) {
    let a = (p.clamp(-1.0, 1.0) + 1.0) * FRAC_PI_4;
    (libm::cosf(a) * SQRT_2, libm::sinf(a) * SQRT_2)
}

#[inline]
fn hermite(buf: &[f32], len: usize, pos: f64) -> f32 {
    let p = rem_euclid(pos, len as f64);
    let i = p as usize;
    let t = (p - i as f64) as f32;
    let xm1 = buf[(i + len - 1) % len];
    let x0 = buf[i % len];
    let x1 = buf[(i + 1) % len];
    let x2 = buf[(i + 2) % len];
    let c1 = 0.5 * (x1 - xm1);
    let c2 = xm1 - 2.5 * x0 + 2.0 * x1 - 0.5 * x2;
    let c3 = 0.5 * (x2 - xm1) + 1.5 * (x0 - x1);
    ((c3 * t + c2) * t + c1) * t + x0
}

impl Pedal for Effect {
    const ID: &'static str = "tangle";
    const PATCH: &'static [ControlInfo] = &params::PATCH_CONTROLS;
    const PATCH_VERSION: u32 = params::PATCH_VERSION;
    const ACTIONS: &'static [&'static str] = &["capture", "clear"];
    /// FXboard's status: each slot's step and state (0 empty, 1 playing, 2 waiting for a
    /// step, 3 recording forward); the input's peak and the voices sounding; then each
    /// slot's captures so far and its length in frames (exact).
    const INDICATORS: &'static [&'static str] = &[
        "step1",
        "step2",
        "step3",
        "state1",
        "state2",
        "state3",
        "peak",
        "voices",
        "captures1",
        "captures2",
        "captures3",
        "frames1",
        "frames2",
        "frames3",
    ];
    const SAMPLES: &'static [&'static str] = &["slot1", "slot2", "slot3"];

    fn new(sample_rate: f32, _seed: u64) -> Option<Self> {
        if !crate::rate_ok(sample_rate) {
            return None;
        }
        let cap = capacity(sample_rate);
        Some(Effect {
            sr: sample_rate,
            ring: [vec![0.0; cap], vec![0.0; cap]],
            ring_w: 0,
            slots: core::array::from_fn(|i| Slot::new(cap, 1 + i as u32)),
            voices: [Voice::default(); VOICES],
            mix: 0.5,
            mix_s: 0.5,
            length: 2.0,
            rate: 1.0,
            div: 1,
            sync: false,
            forward: false,
            listen: false,
            listen_s: 0.0,
            playing: true,
            in_peak: 0.0,
            voice_count: 0,
            selected: 0,
            bpm: 120.0,
            tick0: 0.0,
            ticks_per_frame: 0.0,
        })
    }

    fn set(&mut self, i: usize, v: f32) {
        let exp = |lo: f32, hi: f32| lo * libm::powf(hi / lo, v);
        let id = params::PATCH_CONTROLS[i].id;
        match id {
            "mix" => self.set_param(P_MIX, v),
            "length" => self.set_param(P_LENGTH, exp(LENGTH_MIN, LENGTH_MAX)),
            "rate" => self.set_param(P_RATE, exp(RATE_MIN, RATE_MAX)),
            "div" => self.set_param(P_DIV, v),
            "sync" => self.set_param(P_SYNC, v),
            "when" => self.set_param(P_WHEN, v),
            "listen" => self.set_param(P_LISTEN, v),
            "play" => self.set_param(P_PLAY, v),
            "slot" => self.set_param(P_SLOT, v),
            "level1" => self.set_param(P_LEVEL0, v),
            "level2" => self.set_param(P_LEVEL0 + 1, v),
            "level3" => self.set_param(P_LEVEL0 + 2, v),
            // "weave", "mode" and "pitch" are the face's: it writes them into the slot.
            _ => {
                let b = id.as_bytes();
                if b.len() > 3 && b[0] == b's' && b[2] == b'_' {
                    let s = (b[1] - b'1') as usize;
                    let k = match &id[3..] {
                        "seed" => SP_SEED,
                        "weave" => SP_WEAVE,
                        "mode" => SP_MODE,
                        "pitch" => SP_PITCH,
                        _ => return,
                    };
                    if s < SLOTS {
                        self.set_param(P_SLOTPARAM0 + s * SP_COUNT + k, v);
                    }
                }
            }
        }
    }

    fn action(&mut self, k: usize) {
        self.trigger(k, self.selected);
    }

    fn transport(&mut self, t: &Transport) {
        // FXboard: a board without a tempo counts as 120 BPM; its ticks run while the
        // transport runs (a stopped transport holds CLOCK's steps).
        self.bpm = if t.bpm > 1.0 { t.bpm } else { 120.0 };
        self.tick0 = t.beat * TICKS_PER_BEAT;
        self.ticks_per_frame = if t.running {
            self.bpm as f64 / 60.0 * TICKS_PER_BEAT / self.sr as f64
        } else {
            0.0
        };
    }

    fn indicator(&self, k: usize) -> f32 {
        let slot = |i: usize| &self.slots[i];
        match k {
            0..=2 => slot(k).step as f32,
            3..=5 => {
                let s = slot(k - 3);
                let has = s.len[s.cur] > 0;
                match s.rec {
                    Rec::Free { .. } | Rec::Sync { .. } => 3.0,
                    Rec::SyncWait => 2.0,
                    Rec::Idle if s.capture_pending => 2.0,
                    Rec::Idle if has => 1.0,
                    Rec::Idle => 0.0,
                }
            }
            6 => self.in_peak,
            7 => self.voice_count as f32,
            8..=10 => (slot(k - 8).captures & 0xFF_FFFF) as f32,
            11..=13 => {
                let s = slot(k - 11);
                s.len[s.cur] as f32
            }
            _ => 0.0,
        }
    }

    fn sample_room(&mut self, k: usize, frames: usize) -> Option<[&mut [f32]; 2]> {
        let slot = self.slots.get_mut(k)?;
        let dst = 1 - slot.cur;
        let [l, r] = &mut slot.bufs[dst];
        (frames <= l.len()).then(|| [&mut l[..frames], &mut r[..frames]])
    }

    fn sample_loaded(&mut self, k: usize, frames: usize, _rate: f32) {
        // The face hands over samples at the engine's rate.
        if k < SLOTS {
            self.load(k, frames);
        }
    }

    fn sample(&self, k: usize) -> Option<([&[f32]; 2], f32)> {
        let slot = self.slots.get(k)?;
        let len = slot.len[slot.cur];
        (len > 0).then(|| {
            (
                [
                    &slot.bufs[slot.cur][0][..len],
                    &slot.bufs[slot.cur][1][..len],
                ],
                self.sr,
            )
        })
    }

    fn process(&mut self, input: [&[f32]; 2], out: [&mut [f32]; 2]) {
        let frames = input[0].len();
        let sr = self.sr as f64;
        let (tick0, tpf) = (self.tick0, self.ticks_per_frame);
        let tps = DIV_TICKS[self.div.min(3)];
        let sync_step_len = if tpf > 0.0 {
            tps / tpf
        } else {
            tps * 60.0 * sr / (self.bpm.max(20.0) as f64 * 24.0)
        };
        let cap = self.ring[0].len();
        let smooth = 1.0 - libm::expf(-1.0 / (0.02 * self.sr));

        for slot in self.slots.iter_mut() {
            if slot.dirty {
                slot.generate();
            }
        }

        let [o0, o1] = out;
        let mut peak = self.in_peak * libm::expf(-(frames as f32) / (0.3 * self.sr));
        for i in 0..frames {
            let (dl, dr) = (input[0][i], input[1][i]);
            peak = peak.max(libm::fabsf(dl)).max(libm::fabsf(dr));
            self.ring[0][self.ring_w] = dl;
            self.ring[1][self.ring_w] = dr;
            self.ring_w = (self.ring_w + 1) % cap;

            // --- step clocks ---
            for s in 0..SLOTS {
                if let Rec::Free { done, target } = &mut self.slots[s].rec {
                    *done += 1;
                    if *done >= *target {
                        let n = *done;
                        self.finish_free_rec(s, n);
                    }
                }
                if !self.playing {
                    // Paused: keep the grid position (CLOCK) but trigger nothing.
                    if self.sync {
                        let tick = tick0 + i as f64 * tpf;
                        self.slots[s].last_g = libm::floor(tick / tps) as i64;
                    }
                    continue;
                }
                if self.sync {
                    let tick = tick0 + i as f64 * tpf;
                    let g = libm::floor(tick / tps) as i64;
                    if g != self.slots[s].last_g {
                        self.slots[s].last_g = g;
                        // Forward capture: start on this step, stop after one cycle.
                        match self.slots[s].rec {
                            Rec::SyncWait => {
                                let mut steps = STEPS as f64;
                                while steps * sync_step_len > (MAX_SEC as f64 * sr) - 16.0
                                    && steps > 1.0
                                {
                                    steps /= 2.0;
                                }
                                self.slots[s].rec = Rec::Sync {
                                    start: g,
                                    steps: steps as i64,
                                };
                            }
                            Rec::Sync { start, steps } if g - start >= steps => {
                                self.capture(s, (steps as f64 * sync_step_len) as usize);
                                self.slots[s].offset = g;
                                self.slots[s].rec = Rec::Idle;
                            }
                            _ => {}
                        }
                        if self.slots[s].capture_pending {
                            // Capture exactly one pattern cycle ending on this step
                            // boundary, and make this step the new step 0.
                            let mut steps = STEPS as f64;
                            while steps * sync_step_len > (MAX_SEC as f64 * sr) - 16.0
                                && steps > 1.0
                            {
                                steps /= 2.0;
                            }
                            self.capture(s, (steps * sync_step_len) as usize);
                            self.slots[s].offset = g;
                            self.slots[s].capture_pending = false;
                        }
                        let step = (g - self.slots[s].offset).rem_euclid(STEPS as i64) as usize;
                        self.on_step(s, step, sync_step_len);
                    }
                } else {
                    let slot = &mut self.slots[s];
                    let len = slot.len[slot.cur];
                    if len > 0 {
                        slot.ctr -= 1.0;
                        if slot.ctr <= 0.0 {
                            let step_len = (len as f64 / STEPS as f64 / self.rate as f64).max(32.0);
                            slot.ctr += step_len;
                            let next = (slot.step + 1) % STEPS;
                            self.on_step(s, next, step_len);
                        }
                    }
                }
                // Ratchet repeats inside the step.
                let slot = &mut self.slots[s];
                if slot.sub_left > 0 {
                    slot.sub_ctr -= 1.0;
                    if slot.sub_ctr <= 0.0 {
                        slot.sub_left -= 1;
                        slot.sub_ctr += slot.sub_len;
                        let st = slot.steps[slot.step];
                        let d = slot.sub_len * st.gate as f64;
                        let next = if slot.sub_left > 0 {
                            (st, slot.sub_len)
                        } else {
                            (slot.steps[(slot.step + 1) % STEPS], slot.step_len)
                        };
                        self.trigger_slice(s, st, d, next);
                    }
                }
                // Grain spawning in TEXTURE mode.
                let slot = &mut self.slots[s];
                if slot.mode == 0 && slot.len[slot.cur] > 0 {
                    slot.grain_ctr -= 1.0;
                    if slot.grain_ctr <= 0.0 {
                        let st = slot.steps[slot.step];
                        let overlap = 2.0 + slot.weave as f64 * 2.0;
                        slot.grain_ctr += (st.grain as f64 * sr / overlap).max(32.0);
                        self.spawn_grain(s);
                    }
                }
            }

            // --- voices ---
            let mut wl = 0.0f32;
            let mut wr = 0.0f32;
            for v in self.voices.iter_mut() {
                if !v.active {
                    continue;
                }
                if v.age >= v.dur {
                    if v.cont && !v.tail {
                        // Expected continuation didn't come: fade out instead of cutting.
                        v.tail = true;
                        v.rel = (0.006 * self.sr) as u32;
                        v.dur += v.rel;
                    } else {
                        v.active = false;
                        continue;
                    }
                }
                let slot = &self.slots[v.slot as usize];
                let b = v.buf as usize;
                let len = slot.len[b];
                if len == 0 {
                    v.active = false;
                    continue;
                }
                let env = if v.hann {
                    skewed_hann(v.age as f32 / v.dur as f32, v.skew)
                } else {
                    let a = if v.att > 0 && v.age < v.att {
                        v.age as f32 / v.att as f32
                    } else {
                        1.0
                    };
                    let left = v.dur - v.age;
                    let r = if v.rel > 0 && left < v.rel {
                        left as f32 / v.rel as f32
                    } else {
                        1.0
                    };
                    let d = v.dgain;
                    v.dgain *= v.dmul;
                    a * r * d
                };
                let g = env * slot.level_s;
                wl += hermite(&slot.bufs[b][0], len, v.pos) * g * v.gl;
                wr += hermite(&slot.bufs[b][1], len, v.pos) * g * v.gr;
                v.pos += v.rate;
                v.age += 1;
            }
            for s in self.slots.iter_mut() {
                s.level_s += (s.level - s.level_s) * smooth;
            }
            self.mix_s += (self.mix - self.mix_s) * smooth;
            self.listen_s += (if self.listen { 1.0 } else { 0.0 } - self.listen_s) * smooth;
            // LISTEN lifts the dry signal to full level on top of the loops.
            let dry = (1.0 - self.mix_s) + self.mix_s * self.listen_s;
            o0[i] = dl * dry + wl * self.mix_s;
            o1[i] = dr * dry + wr * self.mix_s;
        }
        self.in_peak = peak;
        self.voice_count = self.voices.iter().filter(|v| v.active).count();
        // The ticks of the next block, should the transport not say.
        self.tick0 += frames as f64 * tpf;
    }
}

/// TANGLE as a kit instrument.
pub type Tangle = Engine<Effect>;
