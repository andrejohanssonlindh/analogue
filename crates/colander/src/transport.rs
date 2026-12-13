//! Clock, rhythm generators, sequencers and transport (C3.1–C3.4), once per host sample.
//!
//! Clock (SPEC §2 Clock, D-112 row 19, D-118): one base pulse stream from
//! - MIDI clock, one pulse per 6 ticks (kit::midiclock), while ticks keep coming
//!   (`MIDI_TIMEOUT_S`, or two tick periods of a slow clock); else
//! - the CLOCK input's rising edges (kit::gate) while it is patched; else
//! - TEMPO, an internal phase. PLAY starts it with a pulse at once.
//!
//! Only while playing do pulses drive the rhythm generators and appear at CLOCK out.
//!
//! Rhythm generators (kit::clockdiv, D-112 rows 20–22): four dividers of the base pulse;
//! each sequencer advances on a pulse where its assigned generators fire, under OR or
//! XOR. After RESET or PLAY every generator fires on the first pulse, which plays step 1
//! without advancing.
//!
//! Transport (SPEC §2 Transport):
//! - PLAY starts from step 1 (a reset) and stops in place;
//! - RESET (button or input rising) puts both sequencers on step 1 and the generators at
//!   their start; while it is held, pulses replay the current step instead of moving
//!   (the EGs keep triggering) and NEXT moves it on;
//! - NEXT moves both sequencers one step at once, running or stopped; it plays the new
//!   step only while RESET is held.
//!
//! Output pulses (D-112 rows 23–24): CLOCK and SEQ CLK high for half a base period, at
//! most `CLOCK_OUT_MAX_S`; TRIGGER 1 ms. The engine decides which steps trigger the EGs.

use kit::clockdiv::{ClockDiv, Merge};
use kit::gate::{Gate, Pulse};
use kit::midiclock::{ClockEvent, MidiClock};

/// Sequencer steps.
pub const STEPS: usize = 4;
/// Rhythm generators.
pub const GENERATORS: usize = 4;
/// MIDI ticks per base pulse: 16th notes at 24 ppqn [CM p.24].
pub const MIDI_TICKS_PER_PULSE: f32 = 6.0;
/// MIDI clock counts as present while a tick came within this time (D-118).
pub const MIDI_TIMEOUT_S: f64 = 0.5;
/// CLOCK and SEQ CLK outputs: high for half a base period, at most this (D-112 row 23).
pub const CLOCK_OUT_MAX_S: f32 = 0.010;
/// TRIGGER output pulse (C3.4).
pub const TRIGGER_OUT_S: f32 = 0.001;

/// Where the base pulses come from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
    Tempo,
    ClockInput,
    Midi,
}

/// What happened in one sample.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Tick {
    /// A base pulse while playing.
    pub base: bool,
    /// The generators that fired (bit k = generator k).
    pub fired: u32,
    /// Sequencer i played a step (moved to it, or replayed it while RESET is held).
    pub played: [bool; 2],
}

/// Per-sample controls.
#[derive(Clone, Copy, Debug)]
pub struct Controls {
    pub tempo_hz: f32,
    /// Divisor of each generator, 1..=16.
    pub div: [u8; GENERATORS],
    /// Generators assigned to each sequencer (bit k = generator k).
    pub assigned: [u32; 2],
    pub merge: Merge,
    /// The CLOCK input's volts, `None` while unpatched.
    pub clock_in: Option<f32>,
}

#[derive(Clone, Debug)]
pub struct Transport {
    fs: f64,
    playing: bool,
    phase: f64,
    clock_gate: Gate,
    midi: MidiClock,
    midi_due: bool,
    div: ClockDiv<GENERATORS>,
    step: [usize; 2],
    /// Sequencer i's next advance plays the current step without moving (after a reset).
    fresh: [bool; 2],
    /// After MIDI START, MIDI is the source until its first tick (or the timeout).
    midi_awaited: u32,
    /// Length of the SEQ CLK pulses fired from now on, samples.
    clk_len: f32,
    reset_held: bool,
    /// Samples since the last base pulse, and the last interval between two.
    since_pulse: u64,
    period: f64,
    clock_out: Pulse,
    seq_clk: [Pulse; 2],
    trigger_out: Pulse,
}

impl Transport {
    pub fn new(sample_rate: f32) -> Self {
        let fs = f64::from(sample_rate);
        Self {
            fs,
            playing: false,
            phase: 0.0,
            clock_gate: Gate::default(),
            midi: MidiClock::new(),
            midi_due: false,
            div: ClockDiv::new(),
            step: [0; 2],
            fresh: [true; 2],
            midi_awaited: 0,
            clk_len: CLOCK_OUT_MAX_S * sample_rate,
            reset_held: false,
            since_pulse: u64::MAX,
            period: 0.0,
            clock_out: Pulse::new(CLOCK_OUT_MAX_S, sample_rate),
            seq_clk: [Pulse::new(CLOCK_OUT_MAX_S, sample_rate); 2],
            trigger_out: Pulse::new(TRIGGER_OUT_S, sample_rate),
        }
    }

    pub fn playing(&self) -> bool {
        self.playing
    }

    /// Current step (0-based) of sequencer `i`.
    pub fn step(&self, i: usize) -> usize {
        self.step[i]
    }

    pub fn reset_held(&self) -> bool {
        self.reset_held
    }

    fn midi_alive(&self) -> bool {
        let t = (MIDI_TIMEOUT_S * self.fs).max(2.0 * f64::from(self.midi.tick_period()));
        self.midi_awaited > 0 || (self.midi.since_tick() != u32::MAX && self.midi.active(t as u32))
    }

    /// The source the next pulse comes from.
    pub fn source(&self, clock_patched: bool) -> Source {
        if self.midi_alive() {
            Source::Midi
        } else if clock_patched {
            Source::ClockInput
        } else {
            Source::Tempo
        }
    }

    /// Back to step 1 with the generators at their start.
    fn rewind(&mut self) {
        self.div.reset();
        self.step = [0; 2];
        self.fresh = [true; 2];
    }

    /// PLAY on or off. Starting rewinds, and on TEMPO pulses at once.
    pub fn set_playing(&mut self, on: bool) {
        if on && !self.playing {
            self.rewind();
            self.phase = 1.0;
        }
        self.playing = on;
    }

    /// MIDI START: rewind and play, the next tick the downbeat (D-112 row 26). TEMPO
    /// waits a full period meanwhile.
    pub fn midi_start(&mut self) {
        self.rewind();
        self.phase = 0.0;
        self.playing = true;
        // Until the first tick (at most the timeout) nothing else takes the downbeat.
        self.midi_awaited = (MIDI_TIMEOUT_S * self.fs) as u32;
    }

    /// MIDI CONTINUE: play on from where it stopped.
    pub fn midi_continue(&mut self) {
        self.playing = true;
    }

    /// RESET's level (button or input). A rising level rewinds.
    pub fn set_reset(&mut self, high: bool) {
        if high && !self.reset_held {
            self.rewind();
        }
        self.reset_held = high;
    }

    /// NEXT: both sequencers one step on, at once. Returns whether the new step plays
    /// (only while RESET is held).
    pub fn next_step(&mut self) -> bool {
        for s in &mut self.step {
            *s = (*s + 1) % STEPS;
        }
        self.fresh = [false; 2];
        self.reset_held
    }

    /// A MIDI real-time byte. Clock ticks become base pulses (C3.1); START, STOP and
    /// CONTINUE are returned for the engine's transport (C3.5).
    pub fn midi_realtime(&mut self, status: u8) -> ClockEvent {
        let e = self.midi.message(status, MIDI_TICKS_PER_PULSE);
        if status == 0xF8 {
            self.midi_awaited = 0;
        }
        if matches!(
            e,
            ClockEvent::Step | ClockEvent::Downbeat | ClockEvent::StepIn(_)
        ) {
            self.midi_due = true;
        }
        e
    }

    /// Time passes for MIDI clock tracking (once per block, `n` samples).
    pub fn elapse(&mut self, n: u32) {
        self.midi.elapse(n);
        self.midi_awaited = self.midi_awaited.saturating_sub(n);
    }

    /// Fires the TRIGGER output pulse.
    pub fn fire_trigger_out(&mut self) {
        self.trigger_out.fire();
    }

    /// One sample. Output pulses fired in this sample are high from it on.
    pub fn tick(&mut self, c: &Controls) -> Tick {
        self.clock_out.tick();
        for p in &mut self.seq_clk {
            p.tick();
        }
        self.trigger_out.tick();
        for (k, &n) in c.div.iter().enumerate() {
            self.div.set_div(k, n);
        }
        let edge = c
            .clock_in
            .is_some_and(|v| self.clock_gate.edge(v) == Some(true));
        let source = self.source(c.clock_in.is_some());
        let mut pulse = match source {
            Source::Midi => core::mem::take(&mut self.midi_due),
            Source::ClockInput => edge,
            Source::Tempo => {
                let p = self.phase >= 1.0;
                if p {
                    self.phase -= 1.0;
                    if self.phase >= 1.0 {
                        self.phase = 0.0;
                    }
                }
                self.phase += f64::from(c.tempo_hz.max(0.0)) / self.fs;
                p
            }
        };
        if source != Source::Midi {
            self.midi_due = false;
        }
        pulse &= self.playing;
        self.since_pulse = self.since_pulse.saturating_add(1);
        let mut t = Tick::default();
        if !pulse {
            return t;
        }
        if self.since_pulse != u64::MAX {
            self.period = self.since_pulse as f64;
        }
        self.since_pulse = 0;
        let period = match source {
            Source::Tempo => self.fs / f64::from(c.tempo_hz.max(1e-3)),
            _ => self.period,
        };
        self.set_width((0.5 * period).min(f64::from(CLOCK_OUT_MAX_S) * self.fs));
        t.base = true;
        self.clock_out.fire();
        t.fired = self.div.pulse();
        for i in 0..2 {
            if c.merge.advances(t.fired, c.assigned[i]) {
                let fresh = core::mem::take(&mut self.fresh[i]);
                if !fresh && !self.reset_held {
                    self.step[i] = (self.step[i] + 1) % STEPS;
                }
                t.played[i] = true;
                self.seq_clk[i] = Pulse::new(self.clk_len / self.fs as f32, self.fs as f32);
                self.seq_clk[i].fire();
            }
        }
        t
    }

    /// Length of the clock pulses from this one on, samples. CLOCK's previous pulse, half
    /// a period long at most, has ended; a SEQ CLK pulse takes the length when it fires.
    fn set_width(&mut self, samples: f64) {
        let fs = self.fs as f32;
        self.clk_len = libm::round(samples).max(1.0) as f32;
        self.clock_out = Pulse::new(self.clk_len / fs, fs);
    }

    /// CLOCK out high.
    pub fn clock_out(&self) -> bool {
        self.clock_out.is_high()
    }

    /// SEQ 1 / SEQ 2 CLK out high.
    pub fn seq_clk_out(&self, i: usize) -> bool {
        self.seq_clk[i].is_high()
    }

    /// TRIGGER out high.
    pub fn trigger_out(&self) -> bool {
        self.trigger_out.is_high()
    }
}
