//! TAPE (DK4.3): records whatever passes through it into the desk's sample library.
//!
//! Audio passes straight through, always: TAPE has no bypass, its footswitch is REC. While
//! recording, every frame goes into a ring of [`RING_SECONDS`] made when the pedal is made
//! (its sample slot `take`), and the page reads the new frames out as they come (the take's
//! frame count is an indicator), so a take can be longer than the ring. With SYNC on
//! (FXboard's CLOCK) a take starts and ends on a bar line of the desk transport, so
//! several TAPEs armed together line up exactly.
//!
//! FXboard's tape node (refs/fxboard engine/src/nodes/tape.rs) ported: its state machine
//! unchanged; its tap ring to disk is the ring here, read by the page between blocks; its
//! ticks (24 a beat, 96 a bar) from the desk's beat position at the start of each block.

pub mod params;
#[cfg(test)]
mod tests;

use crate::{Engine, Pedal};
use alloc::vec;
use alloc::vec::Vec;
use kit::params::ControlInfo;
use kit::transport::Transport;

// FXboard's parameter and action numbers.
pub const P_SYNC: usize = 0;
pub const P_BARS: usize = 1;
pub const A_REC: usize = 0;
/// Bar counts for BARS; 0 = open (until REC is pressed again).
pub const BARS: [u32; 6] = [0, 1, 2, 4, 8, 16];
/// The ring the page reads takes out of, in seconds at the engine's rate.
pub const RING_SECONDS: f32 = 10.0;
/// The longest take: its frame count stays exact as an indicator (an f32).
pub const MAX_TAKE_FRAMES: u64 = (1 << 24) - 1;
const TICKS_PER_BEAT: f64 = 24.0;
const TICKS_PER_BAR: f64 = 96.0;
/// A transport more than this many ticks behind where it was going has jumped back (a
/// START, a loop, a song position), not made a clock's small correction. A jump forward
/// is counted as the clock running on: a MIDI clock catching up after a stall crosses
/// its bar line, which counts once.
const JUMP_TICKS: f64 = 2.0;

#[derive(Clone, Copy, PartialEq, Debug)]
enum State {
    Idle,
    /// CLOCK: waiting for the next bar line to start.
    Armed,
    /// Recording `done` frames so far. `lines`: CLOCK stops on the bar line that brings
    /// this to 0 (bar lines are counted, not bar numbers, so a loop or a START counts).
    /// `stop_at`: FREE stops after this many frames.
    Rec {
        done: u64,
        lines: Option<u32>,
        stop_at: Option<u64>,
    },
}

/// FXboard's tape state machine: REC, SYNC and BARS against the desk transport, frame by
/// frame. TAPE records one input with it, REEL (DK7.2) all its channels, so they start
/// and end on the same frame.
pub(crate) struct Takes {
    sr: f32,
    sync: bool,
    bars: u32,
    state: State,
    last_bar: i64,
    /// The transport ran in the last block: a START or a STOP shows as a change.
    running: bool,
    /// Takes finished, takes started, and the frames of the current or last take.
    takes: u32,
    take_no: u32,
    frames: u64,
    bpm: f32,
    tick0: f64,
    ticks_per_frame: f64,
}

impl Takes {
    pub(crate) fn new(sr: f32) -> Self {
        Takes {
            sr,
            sync: true,
            bars: 0,
            state: State::Idle,
            last_bar: i64::MIN,
            running: false,
            takes: 0,
            take_no: 0,
            frames: 0,
            bpm: 120.0,
            tick0: 0.0,
            ticks_per_frame: 0.0,
        }
    }

    fn start(&mut self) {
        let bars = self.bars;
        let lines = (self.sync && bars > 0).then_some(bars);
        let stop_at = (!self.sync && bars > 0).then(|| self.bar_frames() * bars as u64);
        self.state = State::Rec {
            done: 0,
            lines,
            stop_at,
        };
        self.take_no += 1;
        self.frames = 0;
    }

    fn stop(&mut self) {
        self.state = State::Idle;
        self.takes += 1;
    }

    /// One bar (4 beats) in frames at the current tempo. FREE mode only.
    fn bar_frames(&self) -> u64 {
        libm::round(4.0 * 60.0 / self.bpm.max(20.0) as f64 * self.sr as f64) as u64
    }

    pub(crate) fn set_param(&mut self, id: usize, v: f32) {
        match id {
            P_SYNC => self.sync = v >= 0.5,
            P_BARS => self.bars = BARS[(libm::roundf(v.max(0.0)) as usize).min(BARS.len() - 1)],
            _ => {}
        }
    }

    pub(crate) fn trigger(&mut self, id: usize) {
        if id != A_REC {
            return;
        }
        match self.state {
            State::Idle if self.sync => self.state = State::Armed,
            State::Idle => self.start(),
            State::Armed => self.state = State::Idle,
            // CLOCK: finish at the next bar line so the take loops cleanly.
            // CLOCK with the transport stopped: no bar line is coming, so end now.
            State::Rec { .. } if self.sync && !self.running => self.stop(),
            State::Rec { done, stop_at, .. } if self.sync => {
                self.state = State::Rec {
                    done,
                    stop_at,
                    lines: Some(1),
                }
            }
            State::Rec { .. } => self.stop(),
        }
    }

    pub(crate) fn transport(&mut self, t: &Transport) {
        let predicted = self.tick0;
        self.bpm = if t.bpm > 1.0 { t.bpm } else { 120.0 };
        self.tick0 = t.beat * TICKS_PER_BEAT;
        self.ticks_per_frame = if t.running {
            self.bpm as f64 / 60.0 * TICKS_PER_BEAT / self.sr as f64
        } else {
            0.0
        };
        // Where the last block's ticks said this one would start (before tick0 is reset).
        let jumped = t.running && self.running && t.beat * TICKS_PER_BEAT < predicted - JUMP_TICKS;
        if t.running && (!self.running || jumped) {
            // START, CONTINUE, or a jump back while running (MIDI START during play, a
            // DAW's loop or song position): the bar it lands in is the current one, and landing on
            // a bar line (PLAY from beat 0, a loop back to its first bar) is a bar line.
            let at = self.tick0 / TICKS_PER_BAR;
            let bar = libm::floor(at) as i64;
            self.last_bar = if at == bar as f64 { bar - 1 } else { bar };
        }
        if !t.running && self.running && self.sync && matches!(self.state, State::Rec { .. }) {
            // STOP ends a synced take where it is (it would never reach its bar line).
            self.stop();
        }
        self.running = t.running;
    }

    /// FXboard's status: the state (0 stopped, 1 armed, 2 recording, 3 recording but
    /// ending at the bar line), the seconds recorded, takes finished, the number of the
    /// current or last take and its frames.
    pub(crate) fn state(&self) -> f32 {
        match self.state {
            State::Idle => 0.0,
            State::Armed => 1.0,
            State::Rec { lines: Some(_), .. } if self.bars == 0 => 3.0,
            State::Rec { .. } => 2.0,
        }
    }
    pub(crate) fn seconds(&self) -> f32 {
        match self.state {
            State::Rec { done, .. } => done as f32 / self.sr,
            _ => 0.0,
        }
    }
    pub(crate) fn takes(&self) -> f32 {
        self.takes as f32
    }
    pub(crate) fn take_no(&self) -> u32 {
        self.take_no
    }
    pub(crate) fn frames(&self) -> f32 {
        self.frames as f32
    }

    /// Frame `i` of the block the last [`Takes::transport`] began: moves the state on a
    /// bar line or at a take's end, and gives the take's frame number when this frame is
    /// recorded.
    pub(crate) fn frame(&mut self, i: usize) -> Option<u64> {
        // A bar line: the clock moves into a later bar than any since the last start or
        // jump (a clock stepping back a little does not count its bar line twice), and
        // only while the transport runs.
        let tpf = self.ticks_per_frame;
        let bar = libm::floor((self.tick0 + i as f64 * tpf) / TICKS_PER_BAR) as i64;
        let new_bar = tpf > 0.0 && bar > self.last_bar;
        if new_bar {
            self.last_bar = bar;
        }
        match self.state {
            State::Armed if new_bar => self.start(),
            State::Rec {
                lines: Some(left),
                done,
                stop_at,
            } if new_bar => {
                if left <= 1 {
                    self.stop();
                } else {
                    self.state = State::Rec {
                        done,
                        stop_at,
                        lines: Some(left - 1),
                    };
                }
            }
            State::Rec {
                stop_at: Some(m),
                done,
                ..
            } if done >= m => self.stop(),
            State::Rec { done, .. } if done >= MAX_TAKE_FRAMES => self.stop(),
            _ => {}
        }
        if let State::Rec { done, .. } = &mut self.state {
            let w = *done;
            *done += 1;
            self.frames = *done;
            Some(w)
        } else {
            None
        }
    }

    /// The block of `n` frames is done: the ticks of the next block, should the transport
    /// not say.
    pub(crate) fn end_block(&mut self, n: usize) {
        self.tick0 += n as f64 * self.ticks_per_frame;
    }
}

/// The pedal's effect.
pub struct Effect {
    sr: f32,
    takes: Takes,
    ring: [Vec<f32>; 2],
    peak: [f32; 2],
}

impl Effect {
    pub(crate) fn set_param(&mut self, id: usize, v: f32) {
        self.takes.set_param(id, v);
    }

    pub(crate) fn trigger(&mut self, id: usize) {
        self.takes.trigger(id);
    }
}

impl Pedal for Effect {
    const ID: &'static str = "tape";
    const PATCH: &'static [ControlInfo] = &params::PATCH_CONTROLS;
    const PATCH_VERSION: u32 = params::PATCH_VERSION;
    const ACTIONS: &'static [&'static str] = &["rec"];
    /// FXboard's status: the state (0 stopped, 1 armed, 2 recording, 3 recording but
    /// ending at the bar line), the seconds recorded, the peaks, takes finished; then the
    /// number of the current or last take and its frames (exact).
    const INDICATORS: &'static [&'static str] = &[
        "state", "seconds", "peak_l", "peak_r", "takes", "take", "frames",
    ];
    /// The ring the page reads takes out of: frame k of a take is at k mod its length.
    const SAMPLES: &'static [&'static str] = &["take"];

    fn new(sample_rate: f32, _seed: u64) -> Option<Self> {
        if !crate::rate_ok(sample_rate) {
            return None;
        }
        let cap = (sample_rate * RING_SECONDS) as usize;
        Some(Effect {
            sr: sample_rate,
            takes: Takes::new(sample_rate),
            ring: [vec![0.0; cap], vec![0.0; cap]],
            peak: [0.0; 2],
        })
    }

    fn set(&mut self, i: usize, v: f32) {
        match params::PATCH_CONTROLS[i].id {
            "sync" => self.set_param(P_SYNC, v),
            "bars" => self.set_param(P_BARS, v),
            _ => {}
        }
    }

    fn action(&mut self, k: usize) {
        self.trigger(k);
    }

    fn transport(&mut self, t: &Transport) {
        self.takes.transport(t);
    }

    fn indicator(&self, k: usize) -> f32 {
        match k {
            0 => self.takes.state(),
            1 => self.takes.seconds(),
            2 => self.peak[0],
            3 => self.peak[1],
            4 => self.takes.takes(),
            5 => self.takes.take_no() as f32,
            6 => self.takes.frames(),
            _ => f32::NAN,
        }
    }

    fn sample(&self, k: usize) -> Option<([&[f32]; 2], f32)> {
        (k == 0 && self.takes.take_no() > 0)
            .then(|| ([&self.ring[0][..], &self.ring[1][..]], self.sr))
    }

    fn process(&mut self, input: [&[f32]; 2], out: [&mut [f32]; 2]) {
        let n = input[0].len();
        let cap = self.ring[0].len() as u64;
        let [o0, o1] = out;
        let fall = libm::expf(-(n as f32) / (0.3 * self.sr));
        let mut pk = [self.peak[0] * fall, self.peak[1] * fall];
        for i in 0..n {
            let (l, r) = (input[0][i], input[1][i]);
            o0[i] = l;
            o1[i] = r;
            if let Some(k) = self.takes.frame(i) {
                let w = (k % cap) as usize;
                self.ring[0][w] = l;
                self.ring[1][w] = r;
                pk[0] = pk[0].max(l.abs());
                pk[1] = pk[1].max(r.abs());
            }
        }
        self.peak = pk;
        self.takes.end_block(n);
    }
}

/// TAPE as a kit instrument.
pub type Tape = Engine<Effect>;
