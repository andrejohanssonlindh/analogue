//! The ASSIGN output (S4.2) [SM p.52–53]: 16 sources chosen on setup page 1 [SM p.59],
//! with the clock output PPQN (page 5) and swing (8.3) [SM p.60–61]. SPEC §5 rows 30, 31
//! and 45 (D-104).
//!
//! - Clock, /2, /4: 5 ms pulses at +5 V at the clock-out PPQN while the sequencer runs,
//!   the first with the first step. With clock output swing on, the pulses on step
//!   boundaries come with the (swung) steps and the ones inside a step are spread at
//!   the step rate; off, they run straight at the step rate. A pulse is at most half
//!   its period long.
//! - Step ramp / saw: −5 V at step 1 to +5 V at the end step (saw the reverse), by the
//!   step's number; triangle: ramp and saw on alternate runs (a run starts at step 1).
//! - Step random: uniform −5..+5 V a step, seeded (row 31).
//! - Step 1 trigger: a 5 ms pulse when step 1 plays.
//! - Accent: the accent envelope (row 20) × 5 V, from accented pattern steps only.
//! - MIDI: velocity, channel pressure, pitch bend, CC 1/2/4/7 as −5..+5 V.

use crate::engine::MidiCv;
use dsp::rng::Rng;

/// Pulse level and length (row 30).
pub const PULSE_V: f32 = 5.0;
pub const PULSE_S: f32 = 0.005;

#[derive(Clone, Debug)]
pub struct Assign {
    fs: f32,
    rng: Rng,
    /// Clock position in pulses since the start, and the last pulse index fired.
    pos: f64,
    fired: i64,
    /// Steps started since the start, the place inside the current one (0..1), runs.
    steps: u64,
    frac: f64,
    runs: u64,
    /// Samples left of the clock pulse at ÷1, ÷2, ÷4, and of the step 1 trigger.
    pulse_left: [u32; 3],
    trig_left: u32,
    /// The step sources' values, held between steps.
    ramp: f32,
    random: f32,
    /// The playing step is an accented pattern step.
    pub step_accent: bool,
    width: u32,
}

impl Assign {
    pub fn new(fs: f32, seed: u64) -> Self {
        Self {
            fs,
            rng: Rng::stream(seed, 9),
            pos: 0.0,
            fired: -1,
            steps: 0,
            frac: 0.0,
            runs: 0,
            pulse_left: [0; 3],
            trig_left: 0,
            ramp: -PULSE_V,
            random: 0.0,
            step_accent: false,
            width: (PULSE_S * fs) as u32,
        }
    }

    /// The sequencer started: the clock counts from its first step.
    pub fn start(&mut self) {
        self.pos = 0.0;
        self.fired = -1;
        self.steps = 0;
        self.frac = 0.0;
        self.runs = 0;
    }

    /// A step starts: `step` of a pattern of `len`; `pps` clock pulses a step; `locked`:
    /// clock output swing on.
    pub fn play(&mut self, step: usize, len: usize, pps: f64, locked: bool, accent: bool) {
        if locked || self.steps == 0 {
            self.pos = self.steps as f64 * pps;
            self.frac = 0.0;
        }
        self.fire_due();
        self.steps += 1;
        let t = if len > 1 {
            step.min(len - 1) as f32 / (len - 1) as f32
        } else {
            0.0
        };
        self.ramp = -PULSE_V + 2.0 * PULSE_V * t;
        self.random = PULSE_V * self.rng.next_bipolar();
        if step == 0 {
            self.runs += 1;
            self.trig_left = self.width;
        }
        self.step_accent = accent;
    }

    /// One host sample: `rate` steps a second, `pps` pulses a step.
    pub fn tick(&mut self, running: bool, rate: f64, pps: f64, locked: bool) {
        for l in self.pulse_left.iter_mut().chain([&mut self.trig_left]) {
            *l = l.saturating_sub(1);
        }
        if !running || self.steps == 0 {
            return;
        }
        // A pulse lasts 5 ms, or half its period when they come faster.
        let period = f64::from(self.fs) / (rate * pps).max(1e-9);
        self.width = ((PULSE_S * self.fs) as f64).min(0.5 * period).max(1.0) as u32;
        let d = rate / f64::from(self.fs);
        if locked {
            // Up to the next step boundary only: that pulse comes with the step.
            // (Well short of 1: `fire_due`'s rounding allowance must not reach it.)
            self.frac = (self.frac + d).min(1.0 - 1e-6);
            self.pos = ((self.steps - 1) as f64 + self.frac) * pps;
        } else {
            self.pos += d * pps;
        }
        self.fire_due();
    }

    fn fire_due(&mut self) {
        let k = libm::floor(self.pos + 1e-9) as i64;
        if k > self.fired {
            self.fired = k;
            self.pulse_left[0] = self.width;
            if k % 2 == 0 {
                self.pulse_left[1] = self.width;
            }
            if k % 4 == 0 {
                self.pulse_left[2] = self.width;
            }
        }
    }

    /// The jack for source `mode` (0..16, setup page 1's order); `acc` the accent
    /// envelope (0..1).
    pub fn value(&self, mode: u8, midi: &MidiCv, acc: f32) -> f32 {
        let pulse = |n: u32| if n > 0 { PULSE_V } else { 0.0 };
        match mode {
            0 if self.step_accent => PULSE_V * acc,
            0 => 0.0,
            1..=3 => pulse(self.pulse_left[usize::from(mode - 1)]),
            4 => self.ramp,
            5 => -self.ramp,
            6 if self.runs % 2 == 1 => self.ramp,
            6 => -self.ramp,
            7 => self.random,
            8 => pulse(self.trig_left),
            9 => midi.velocity,
            10 => midi.pressure,
            11 => midi.bend,
            12..=15 => midi.cc[usize::from(mode - 12)],
            _ => 0.0,
        }
    }
}
