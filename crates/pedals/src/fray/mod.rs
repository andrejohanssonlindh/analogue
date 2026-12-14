//! FRAY (DK4.1): a chance-gated glitch delay. The delay is normally shut. At the top of
//! every LFO cycle a roll of the dice decides whether a burst of new sound (the input) or
//! old sound (the delay's own output) gets in. From there:
//!
//!   delay (clocked like a bucket brigade, so GLITCH's half/double clock gives octave
//!   jumps) -> SMEAR (diffusion in the loop, so repeats blur into reverb) -> DISSOLVE
//!   (lower sample rate, or a reverse that gets longer and rougher) -> tremolo / vibrato
//!   -> filter -> mix.
//!
//! Chance is driven by SEED. With REPEAT on, the dice start again from it every 1/2/4 bars
//! of the desk transport, so the same moments come back in the same places. SEED is a
//! patch value (hidden on the face): DICE and UNDO on the face set it (D-163).
//!
//! FXboard's fray node (refs/fxboard engine/src/nodes/fray.rs) ported: its DSP unchanged,
//! on libm; its transport (ticks, 24 a beat) from the desk's beat position at the start of
//! each block; its lines allocated once, when the pedal is made.

pub mod params;
#[cfg(test)]
mod tests;

use crate::{Engine, Pedal};
use alloc::vec;
use alloc::vec::Vec;
use core::f32::consts::PI;
use kit::params::ControlInfo;
use kit::transport::Transport;

// FXboard's parameter numbers (its set_param takes values in their own units).
pub const P_CHANCE: usize = 0;
pub const P_TIME: usize = 1;
pub const P_DIV: usize = 2;
pub const P_SYNC: usize = 3;
pub const P_RATE: usize = 4;
pub const P_RDIV: usize = 5;
pub const P_DEPTH: usize = 6;
pub const P_WIDTH: usize = 7;
pub const P_SHAPE: usize = 8;
pub const P_MOD: usize = 9;
pub const P_SMEAR: usize = 10;
pub const P_GLITCH: usize = 11;
pub const P_DISSOLVE: usize = 12;
pub const P_FILTER: usize = 13;
pub const P_FTYPE: usize = 14;
pub const P_MIX: usize = 15;
pub const P_MIXMODE: usize = 16;
pub const P_REPEAT: usize = 17;
pub const P_SEED: usize = 18;

/// Delay divisions in beats: 1/16, 1/16., 1/8, 1/4T, 1/8., 1/4.
pub const DIVS: [f32; 6] = [0.25, 0.375, 0.5, 2.0 / 3.0, 0.75, 1.0];
/// LFO rate multipliers: /4 /3 /2 x1 x2 x3 x4.
pub const RDIVS: [f32; 7] = [0.25, 1.0 / 3.0, 0.5, 1.0, 2.0, 3.0, 4.0];
/// REPEAT: OFF, every 1, 2 or 4 bars.
pub const REPEATS: [i64; 4] = [0, 1, 2, 4];
pub const SHAPE_ENV: usize = 6;
/// TIME and RATE: FXboard's log ranges.
const TIME_MIN: f32 = 0.05;
const TIME_MAX: f32 = 2.0;
const RATE_MIN: f32 = 0.05;
const RATE_MAX: f32 = 12.0;

/// The desk transport's ticks (FXboard's clock): 24 a beat, 4 beats a bar.
const TICKS_PER_BEAT: f64 = 24.0;
const TICKS_PER_BAR: f64 = 96.0;
/// Allpass lengths (ms) per channel; different so the two sides decorrelate.
const AP_MS: [[f32; 4]; 2] = [[3.1, 5.3, 8.9, 13.7], [3.7, 6.1, 9.7, 12.9]];
/// Longest reverse window.
const MAX_REV_SEC: f32 = 6.0;

#[derive(Clone, Copy)]
struct Rng(u64);
impl Rng {
    fn new(seed: u32) -> Self {
        Rng(seed as u64 ^ 0x9E37_79B9_7F4A_7C15)
    }
    fn f(&mut self) -> f32 {
        // splitmix64
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^= z >> 31;
        (z >> 40) as f32 / (1u64 << 24) as f32
    }
}

/// Half, normal or double, from a 0..1 roll.
fn pick3(x: f32) -> f32 {
    [0.5, 1.0, 2.0][((x * 3.0) as usize).min(2)]
}

/// A delay line run by its own clock, like a bucket-brigade chip: `r` cells pass per
/// sample. At r = 0.5 the delay is twice as long and twice as rough; sound written at one
/// clock and read at another comes out an octave apart.
struct Bbd {
    buf: Vec<f32>,
    mask: usize,
    pos: f64,
    acc: f32,
    accn: f32,
}

impl Bbd {
    fn new(cells: usize) -> Self {
        let n = cells.next_power_of_two();
        Bbd {
            buf: vec![0.0; n],
            mask: n - 1,
            pos: 0.0,
            acc: 0.0,
            accn: 0.0,
        }
    }
    fn read(&self, d: f64) -> f32 {
        let p = self.pos - d;
        let i = libm::floor(p);
        let f = (p - i) as f32;
        let i = i as i64;
        let a = self.buf[(i & self.mask as i64) as usize];
        let b = self.buf[((i + 1) & self.mask as i64) as usize];
        a + (b - a) * f
    }
    fn write(&mut self, x: f32, r: f64) {
        self.acc += x;
        self.accn += 1.0;
        let next = self.pos + r;
        let (from, to) = (libm::floor(self.pos) as i64, libm::floor(next) as i64);
        if to > from {
            let v = self.acc / self.accn;
            for k in from + 1..=to {
                self.buf[(k & self.mask as i64) as usize] = v;
            }
            self.acc = 0.0;
            self.accn = 0.0;
        }
        self.pos = next;
    }
}

/// Schroeder allpass: a pure delay of `len` samples when g = 0.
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

/// Plays what comes in backwards, in windows of `win` samples, with two Hann-windowed
/// readers half a window apart so the joins don't click.
pub(crate) struct Reverse {
    buf: [Vec<f32>; 2],
    mask: usize,
    w: usize,
    m_age: f32,
    m_win: f32,
    rd: [(usize, f32, f32); 2], // (start, age, window)
}

impl Reverse {
    pub(crate) fn new(len: usize) -> Self {
        let n = len.next_power_of_two();
        Reverse {
            buf: [vec![0.0; n], vec![0.0; n]],
            mask: n - 1,
            w: 0,
            m_age: f32::MAX,
            m_win: 1.0,
            rd: [(0, f32::MAX, 1.0); 2],
        }
    }
    pub(crate) fn tick(&mut self, x: [f32; 2], win: f32) -> [f32; 2] {
        let wi = self.w & self.mask;
        self.buf[0][wi] = x[0];
        self.buf[1][wi] = x[1];
        // Reader 0 restarts at each window; reader 1 half-way through it.
        if self.m_age >= self.m_win {
            self.m_age = 0.0;
            self.m_win = win.max(2.0);
            self.rd[0] = (self.w, 0.0, self.m_win);
        } else if self.m_age < self.m_win * 0.5 && self.m_age + 1.0 >= self.m_win * 0.5 {
            self.rd[1] = (self.w, 0.0, self.m_win);
        }
        self.m_age += 1.0;
        let mut y = [0.0; 2];
        for r in self.rd.iter_mut() {
            if r.1 >= r.2 {
                continue;
            }
            let idx = r.0.wrapping_sub(r.1 as usize) & self.mask;
            let h = 0.5 - 0.5 * libm::cosf(2.0 * PI * r.1 / r.2);
            y[0] += self.buf[0][idx] * h;
            y[1] += self.buf[1][idx] * h;
            r.1 += 1.0;
        }
        self.w = self.w.wrapping_add(1);
        y
    }
}

#[derive(Default, Clone, Copy)]
struct Svf {
    ic1: f32,
    ic2: f32,
}

/// The pedal's effect.
pub struct Effect {
    sr: f32,
    // controls
    chance: f32,
    time: f32,
    div: usize,
    sync: bool,
    rate: f32,
    rdiv: usize,
    depth: f32,
    width: f32,
    shape: usize,
    vib: bool,
    smear: f32,
    glitch: f32,
    dissolve: f32,
    filter: f32,
    hp: bool,
    mix: f32,
    all: bool,
    repeat: usize,
    seed: u32,
    // the desk transport, at the start of this block
    bpm: f32,
    tick0: f64,
    ticks_per_frame: f64,
    // chance and clock
    rng: Rng,
    phase: f64,
    last_bar: i64,
    glfo: f32,
    gclk: f32,
    gdis: f32,
    rnd: [f32; 2],
    burst_new: u32,
    burst_old: u32,
    g_new: f32,
    g_old: f32,
    env: f32,
    env_hold: u32,
    lfo_sm: [f32; 2],
    // audio
    bbd: [Bbd; 2],
    d_sm: f64,
    ap: [[Allpass; 4]; 2],
    ap_lat: [f64; 2],
    loop_lp: [f32; 2],
    dc: [(f32, f32); 2],
    rev: Reverse,
    rev_win: f32,
    hold_ph: f32,
    hold_v: [f32; 2],
    vib_buf: [Vec<f32>; 2],
    vib_w: usize,
    svf: [Svf; 2],
    fc_sm: f32,
    // for the display
    peak_in: f32,
    peak_wet: f32,
    gate_code: u8,
    lfo_out: f32,
}

impl Effect {
    /// Fixed (lfo, delay clock) multipliers for GLITCH below noon.
    fn glitch_zone(&self) -> (f32, f32) {
        if self.glitch >= 0.45 {
            return (1.0, 1.0);
        }
        [(0.5, 0.5), (1.0, 0.5), (0.5, 1.0), (1.0, 2.0), (2.0, 1.0)]
            [((self.glitch / 0.09) as usize).min(4)]
    }

    /// Back to the start of the dice: same seed, same moments from here.
    fn reset_chance(&mut self) {
        self.rng = Rng::new(self.seed);
        self.rnd = [0.5; 2];
        self.burst_new = 0;
        self.burst_old = 0;
    }

    /// Delay time in seconds at the normal clock.
    fn delay_secs(&self, bpm: f32) -> f32 {
        let beat = if self.sync {
            60.0 / bpm.max(20.0)
        } else {
            self.time
        };
        (beat * DIVS[self.div]).clamp(0.01, 2.0)
    }

    /// Top of an LFO cycle: the moment of chance.
    fn cycle_top(&mut self, cycle: f32) {
        // Always draw the same numbers, whatever the knobs, so turning a knob doesn't
        // shift every later moment.
        let (rg, a, b, c, roll, coin, nr) = {
            let r = &mut self.rng;
            (r.f(), r.f(), r.f(), r.f(), r.f(), r.f(), r.f())
        };
        if self.glitch > 0.55 && rg < (self.glitch - 0.55) / 0.45 {
            (self.glfo, self.gclk, self.gdis) = (pick3(a), pick3(b), pick3(c));
        } else {
            (self.glfo, self.gclk) = self.glitch_zone();
            self.gdis = 1.0;
        }
        self.rnd = [self.rnd[1], nr];
        if self.shape == SHAPE_ENV {
            return;
        }
        let ch = self.chance;
        if ch <= 0.5 {
            if roll < ch * 2.0 {
                let burst = (cycle * 0.5) as u32;
                if coin < 0.5 {
                    self.burst_new = burst;
                } else {
                    self.burst_old = burst;
                }
            }
        } else if roll < (ch - 0.5) * 2.0 {
            self.burst_old = cycle as u32;
        }
    }

    /// FXboard's set_param: `v` in the parameter's own units.
    pub(crate) fn set_param(&mut self, id: usize, v: f32) {
        match id {
            P_CHANCE => self.chance = v.clamp(0.0, 1.0),
            P_TIME => self.time = v.clamp(0.02, 2.0),
            P_DIV => self.div = (libm::roundf(v.max(0.0)) as usize).min(DIVS.len() - 1),
            P_SYNC => self.sync = v >= 0.5,
            P_RATE => self.rate = v.clamp(0.01, 20.0),
            P_RDIV => self.rdiv = (libm::roundf(v.max(0.0)) as usize).min(RDIVS.len() - 1),
            P_DEPTH => self.depth = v.clamp(0.0, 1.0),
            P_WIDTH => self.width = v.clamp(0.0, 1.0),
            P_SHAPE => self.shape = (libm::roundf(v.max(0.0)) as usize).min(SHAPE_ENV),
            P_MOD => self.vib = v >= 0.5,
            P_SMEAR => self.smear = v.clamp(0.0, 1.0),
            P_GLITCH => {
                self.glitch = v.clamp(0.0, 1.0);
                if self.glitch <= 0.55 {
                    (self.glfo, self.gclk) = self.glitch_zone();
                    self.gdis = 1.0;
                }
            }
            P_DISSOLVE => self.dissolve = v.clamp(0.0, 1.0),
            P_FILTER => self.filter = v.clamp(0.0, 1.0),
            P_FTYPE => self.hp = v >= 0.5,
            P_MIX => self.mix = v.clamp(0.0, 1.0),
            P_MIXMODE => self.all = v >= 0.5,
            P_REPEAT => self.repeat = (libm::roundf(v.max(0.0)) as usize).min(REPEATS.len() - 1),
            P_SEED => {
                let s = v.max(0.0) as u32;
                if s != self.seed {
                    self.seed = s;
                    self.reset_chance();
                }
            }
            _ => {}
        }
    }

    #[cfg(test)]
    pub(crate) fn gate(&self) -> u8 {
        self.gate_code
    }
    #[cfg(test)]
    pub(crate) fn reverse_window(&self) -> f32 {
        self.rev_win
    }
}

fn soft(x: f32) -> f32 {
    let a = x.abs();
    if a < 0.8 {
        x
    } else {
        x.signum() * (0.8 + 0.2 * libm::tanhf((a - 0.8) / 0.2))
    }
}

impl Pedal for Effect {
    const ID: &'static str = "fray";
    const PATCH: &'static [ControlInfo] = &params::PATCH_CONTROLS;
    const PATCH_VERSION: u32 = params::PATCH_VERSION;
    /// The face's lamps and display: the LFO (0..1, smoothed), the gate (1 new sound
    /// getting in, 2 old, both 3), the clocks GLITCH chose (LFO, delay, DISSOLVE: ½, 1 or
    /// 2), the peaks in and of the wet sound, and the delay time heard, in seconds.
    const INDICATORS: &'static [&'static str] = &[
        "lfo",
        "gate",
        "glitch_lfo",
        "glitch_clock",
        "glitch_dissolve",
        "peak_in",
        "peak_wet",
        "delay_s",
    ];

    fn new(sample_rate: f32, _seed: u64) -> Option<Self> {
        if !crate::rate_ok(sample_rate) {
            return None;
        }
        let sr = sample_rate;
        let aps = |ch: usize| {
            AP_MS[ch].map(|ms| Allpass {
                buf: vec![0.0; ((ms * 0.001 * sr) as usize).max(1)],
                i: 0,
            })
        };
        let ap = [aps(0), aps(1)];
        let ap_lat = [0, 1].map(|ch| ap[ch].iter().map(|a| a.buf.len() as f64).sum());
        let cells = (sr * 2.6) as usize;
        Some(Effect {
            sr,
            chance: 0.5,
            time: 0.5,
            div: 5,
            sync: true,
            rate: 1.0,
            rdiv: 3,
            depth: 0.0,
            width: 0.0,
            shape: 0,
            vib: false,
            smear: 0.2,
            glitch: 0.5,
            dissolve: 0.5,
            filter: 1.0,
            hp: false,
            mix: 0.5,
            all: false,
            repeat: 0,
            seed: 1,
            bpm: 120.0,
            tick0: 0.0,
            ticks_per_frame: 0.0,
            rng: Rng::new(1),
            phase: 0.0,
            last_bar: i64::MIN,
            glfo: 1.0,
            gclk: 1.0,
            gdis: 1.0,
            rnd: [0.5; 2],
            burst_new: 0,
            burst_old: 0,
            g_new: 0.0,
            g_old: 0.0,
            env: 0.0,
            env_hold: 0,
            lfo_sm: [0.0; 2],
            bbd: [Bbd::new(cells), Bbd::new(cells)],
            d_sm: -1.0,
            ap,
            ap_lat,
            loop_lp: [0.0; 2],
            dc: [(0.0, 0.0); 2],
            rev: Reverse::new((sr * MAX_REV_SEC * 2.0) as usize + 16),
            rev_win: 0.0,
            hold_ph: 0.0,
            hold_v: [0.0; 2],
            vib_buf: [vec![0.0; 2048], vec![0.0; 2048]],
            vib_w: 0,
            svf: [Svf::default(); 2],
            fc_sm: 13000.0,
            peak_in: 0.0,
            peak_wet: 0.0,
            gate_code: 0,
            lfo_out: 0.0,
        })
    }

    fn set(&mut self, i: usize, v: f32) {
        let exp = |lo: f32, hi: f32| lo * libm::powf(hi / lo, v);
        match params::PATCH_CONTROLS[i].id {
            "chance" => self.set_param(P_CHANCE, v),
            "time" => self.set_param(P_TIME, exp(TIME_MIN, TIME_MAX)),
            "smear" => self.set_param(P_SMEAR, v),
            "glitch" => self.set_param(P_GLITCH, v),
            "div" => self.set_param(P_DIV, v),
            "sync" => self.set_param(P_SYNC, v),
            "repeat" => self.set_param(P_REPEAT, v),
            "rate" => self.set_param(P_RATE, exp(RATE_MIN, RATE_MAX)),
            "depth" => self.set_param(P_DEPTH, v),
            "width" => self.set_param(P_WIDTH, v),
            "rdiv" => self.set_param(P_RDIV, v),
            "vibrato" => self.set_param(P_MOD, v),
            "shape" => self.set_param(P_SHAPE, v),
            "dissolve" => self.set_param(P_DISSOLVE, v),
            "filter" => self.set_param(P_FILTER, v),
            "mix" => self.set_param(P_MIX, v),
            "ftype" => self.set_param(P_FTYPE, v),
            "mixmode" => self.set_param(P_MIXMODE, v),
            "seed" => self.set_param(P_SEED, v),
            // "prev" is the face's (UNDO).
            _ => {}
        }
    }

    fn transport(&mut self, t: &Transport) {
        // FXboard: a board without a tempo counts as 120 BPM; its ticks run while the
        // transport runs.
        self.bpm = if t.bpm > 1.0 { t.bpm } else { 120.0 };
        self.tick0 = t.beat * TICKS_PER_BEAT;
        self.ticks_per_frame = if t.running {
            self.bpm as f64 / 60.0 * TICKS_PER_BEAT / self.sr as f64
        } else {
            0.0
        };
    }

    fn indicator(&self, k: usize) -> f32 {
        match k {
            0 => self.lfo_out,
            1 => self.gate_code as f32,
            2 => self.glfo,
            3 => self.gclk,
            4 => self.gdis,
            5 => self.peak_in,
            6 => self.peak_wet,
            // The delay time actually heard (the clock stretches it).
            7 => (self.d_sm.max(0.0) as f32 / self.sr) / self.gclk,
            _ => f32::NAN,
        }
    }

    fn process(&mut self, input: [&[f32]; 2], out: [&mut [f32]; 2]) {
        let sr = self.sr;
        let bpm = self.bpm;
        let (tick0, tpf) = (self.tick0, self.ticks_per_frame);
        let base_hz = if self.sync { bpm / 60.0 } else { self.rate };
        let secs = self.delay_secs(bpm);
        let d_target = (secs * sr) as f64;
        if self.d_sm < 0.0 {
            self.d_sm = d_target;
        }
        let d_slew = 1.0 / (0.08 * sr as f64);
        let kg = 1.0 - libm::expf(-1.0 / (0.003 * sr));
        let k_lfo = 1.0 - libm::expf(-1.0 / (0.0015 * sr));
        let g_ap = 0.68 * self.smear;
        let xfeed = 0.25 * self.smear;
        let env_mode = self.shape == SHAPE_ENV;
        let thr = libm::powf(10.0, (-10.0 - 50.0 * self.chance) / 20.0);
        let env_rel = libm::expf(-1.0 / (0.1 * sr));
        let lp_k = 1.0 - libm::expf(-2.0 * PI * 9000.0 / sr);

        // Dissolve: below noon a lower sample rate; above, a reverse whose window
        // doubles in 4 steps, each also halving the sample rate.
        let dis = self.dissolve;
        let (rev_on, rev_n) = if dis > 0.52 {
            (true, (((dis - 0.52) / 0.48 * 4.0) as i32).min(3))
        } else {
            (false, 0)
        };
        let lofi = if dis < 0.48 { (0.48 - dis) / 0.48 } else { 0.0 };

        // Filter: clockwise always opens up.
        let fc = if self.hp {
            2000.0 * libm::powf(0.01, self.filter)
        } else {
            100.0 * libm::powf(130.0, self.filter)
        };
        self.fc_sm += (fc - self.fc_sm) * 0.3;
        let g = libm::tanf(PI * (self.fc_sm / sr).min(0.45));
        let kf = 1.4;
        let a1 = 1.0 / (1.0 + g * (g + kf));
        let (a2, a3) = (g * a1, g * g * a1);
        let filter_off = !self.hp && self.filter > 0.995;

        let mix_a = self.mix * PI * 0.5;
        let (dry_g, wet_g) = (libm::cosf(mix_a), libm::sinf(mix_a));
        let repeat = REPEATS[self.repeat];
        let bars_matter = self.sync || repeat > 0;

        let [o0, o1] = out;
        let (mut pk_in, mut pk_wet) = (0.0f32, 0.0f32);
        for i in 0..input[0].len() {
            let dry = [input[0][i], input[1][i]];
            let ain = dry[0].abs().max(dry[1].abs());
            pk_in = pk_in.max(ain);

            // ---- clock: bar lines and LFO cycle tops ----
            let tick = tick0 + i as f64 * tpf;
            let hz = (base_hz * RDIVS[self.rdiv] * self.glfo).max(0.01);
            let cycle = sr / hz;
            let mut top = false;
            let mut near_bar = false;
            if bars_matter && tpf > 0.0 {
                let bar = libm::floor(tick / TICKS_PER_BAR) as i64;
                if bar != self.last_bar {
                    self.last_bar = bar;
                    if repeat > 0 && bar.rem_euclid(repeat) == 0 {
                        self.reset_chance();
                    }
                    self.phase = 0.0;
                    top = true;
                }
                let to_next = TICKS_PER_BAR - (tick - bar as f64 * TICKS_PER_BAR);
                near_bar = to_next < 2.0 * tpf;
            }
            if !top {
                self.phase += (hz / sr) as f64;
                if self.phase >= 1.0 {
                    self.phase -= libm::floor(self.phase);
                    // A cycle ending on a bar line is fired by the bar line.
                    top = !near_bar;
                }
            }
            if top {
                self.cycle_top(cycle);
            }

            // ---- LFO (0..1) ----
            let ph = self.phase as f32;
            let shape = self.shape;
            let shape_at = |p: f32, rnd: [f32; 2]| -> f32 {
                match shape {
                    1 => (p < 0.5) as u8 as f32,
                    2 => 1.0 - p,
                    3 => p,
                    4 => rnd[0] + (rnd[1] - rnd[0]) * (0.5 - 0.5 * libm::cosf(PI * p)),
                    5 => rnd[1],
                    _ => 0.5 - 0.5 * libm::cosf(2.0 * PI * p),
                }
            };
            let ul = shape_at(ph, self.rnd);
            let ur = if self.shape == 4 || self.shape == 5 {
                ul + (1.0 - 2.0 * ul) * self.width
            } else {
                let q = ph + 0.5 * self.width;
                shape_at(q - libm::floorf(q), self.rnd)
            };
            self.lfo_sm[0] += (ul - self.lfo_sm[0]) * k_lfo;
            self.lfo_sm[1] += (ur - self.lfo_sm[1]) * k_lfo;
            let u = self.lfo_sm;

            // ---- gates ----
            self.env = ain.max(self.env * env_rel);
            let tn = if env_mode {
                if self.env > thr {
                    self.env_hold = (0.06 * sr) as u32;
                }
                (self.env_hold > 0) as u8 as f32
            } else if self.chance > 0.5 || self.burst_new > 0 {
                1.0
            } else {
                0.0
            };
            let to = (!env_mode && self.burst_old > 0) as u8 as f32;
            self.env_hold = self.env_hold.saturating_sub(1);
            self.burst_new = self.burst_new.saturating_sub(1);
            self.burst_old = self.burst_old.saturating_sub(1);
            self.g_new += (tn - self.g_new) * kg;
            self.g_old += (to - self.g_old) * kg;
            self.gate_code = (tn > 0.5) as u8 | (((to > 0.5) as u8) << 1);

            // ---- delay loop ----
            self.d_sm += (d_target - self.d_sm) * d_slew;
            let r = self.gclk as f64;
            let fb = (0.7 * self.smear).max(0.93 * self.g_old);
            let mut y = [0.0f32; 2];
            for (ch, yc) in y.iter_mut().enumerate() {
                let d = (self.d_sm - self.ap_lat[ch] * r).max(4.0);
                let mut v = self.bbd[ch].read(d);
                for ap in self.ap[ch].iter_mut() {
                    v = ap.tick(v, g_ap);
                }
                *yc = v;
            }
            for ch in 0..2 {
                let mut f = y[ch] * (1.0 - xfeed) + y[1 - ch] * xfeed;
                self.loop_lp[ch] += (f - self.loop_lp[ch]) * lp_k;
                f = self.loop_lp[ch];
                let (px, py) = self.dc[ch];
                let hp = f - px + 0.995 * py;
                self.dc[ch] = (f, hp);
                let w = dry[ch] * self.g_new + hp * fb;
                self.bbd[ch].write(soft(w), r);
            }
            pk_wet = pk_wet.max(y[0].abs().max(y[1].abs()));

            // ---- dissolve ----
            let mut s = if self.all {
                [
                    dry[0] * (1.0 - self.mix) + y[0] * self.mix,
                    dry[1] * (1.0 - self.mix) + y[1] * self.mix,
                ]
            } else {
                y
            };
            let mut period = 1.0;
            if rev_on {
                self.rev_win = (secs * (1 << rev_n) as f32).min(MAX_REV_SEC) * sr;
                s = self.rev.tick(s, self.rev_win);
                period = (1 << rev_n) as f32;
            } else {
                self.rev_win = 0.0;
                if lofi > 0.0 {
                    period = 1.0 + lofi * lofi * 47.0;
                }
            }
            if period > 1.0 || rev_on {
                period /= self.gdis;
            }
            self.hold_ph += 1.0;
            if self.hold_ph >= period.max(1.0) {
                self.hold_ph -= period.max(1.0);
                self.hold_v = s;
            }
            if period > 1.0 {
                s = self.hold_v;
            }

            // ---- modulation ----
            if self.vib {
                let wi = self.vib_w & 2047;
                for (ch, sc) in s.iter_mut().enumerate() {
                    self.vib_buf[ch][wi] = *sc;
                    let dd = sr * (0.005 + 0.004 * self.depth * (2.0 * u[ch] - 1.0));
                    let p = self.vib_w as f32 - dd;
                    let ip = libm::floorf(p);
                    let fr = p - ip;
                    let ia = (ip as i64 & 2047) as usize;
                    let a = self.vib_buf[ch][ia];
                    let b = self.vib_buf[ch][(ia + 1) & 2047];
                    *sc = a + (b - a) * fr;
                }
                self.vib_w = self.vib_w.wrapping_add(1);
            } else {
                for (ch, sc) in s.iter_mut().enumerate() {
                    *sc *= 1.0 - self.depth * u[ch];
                }
            }

            // ---- filter ----
            if !filter_off {
                for (st, sc) in self.svf.iter_mut().zip(s.iter_mut()) {
                    let v3 = *sc - st.ic2;
                    let v1 = a1 * st.ic1 + a2 * v3;
                    let v2 = st.ic2 + a2 * st.ic1 + a3 * v3;
                    st.ic1 = 2.0 * v1 - st.ic1;
                    st.ic2 = 2.0 * v2 - st.ic2;
                    *sc = if self.hp { *sc - kf * v1 - v2 } else { v2 };
                }
            }

            let o = if self.all {
                s
            } else {
                [dry[0] * dry_g + s[0] * wet_g, dry[1] * dry_g + s[1] * wet_g]
            };
            o0[i] = o[0];
            o1[i] = o[1];
            self.lfo_out = u[0];
        }
        self.peak_in = pk_in.max(self.peak_in * 0.8);
        self.peak_wet = pk_wet.max(self.peak_wet * 0.8);
        // The ticks of the next block, should the transport not say (tests drive it).
        self.tick0 += input[0].len() as f64 * tpf;
    }
}

/// FRAY as a kit instrument.
pub type Fray = Engine<Effect>;
