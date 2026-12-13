//! The sequencer's clock (S3.3, SPEC §2.2, §4.2, §5 rows 24–26, 37).
//!
//! Steps come from `kit::stepseq::StepSeq::tick_with` (swing, ratchets, gate-offs, ties)
//! on one of two time bases:
//! - **Internal**: TEMPO in BPM counts quarter notes; a step lasts the pattern's clock
//!   division (row 24), so the rate is `bpm / 60 / quarters(division)` steps a second.
//! - **MIDI clock** (24 per quarter note), when following it (setup page 8, default on).
//!   Each tick is `1 / ticks_per_step` of a step on; between ticks the position moves on
//!   at the measured tick period and stops at the next tick's place if a tick is late,
//!   so a step that falls between ticks (1/64 = 1.5 ticks) comes at its fraction and a
//!   steady clock puts every step on its tick. TEMPO becomes a divider: it selects the
//!   eight straight note values (row 37). START runs from the first step on the next
//!   tick, STOP stops on the current step, CONTINUE plays the next step on the next tick
//!   [SM p.58]. Once a tick has come, the sequencer stays on MIDI clock; when ticks have
//!   stopped, RUN/STOP goes back to the internal clock [SM p.58].
//!
//! Swing (both time bases): the on-beat takes `0.5 + 0.5 a` of a pair of swing
//! intervals (row 26); the interval is a note value of its own.
//!
//! The pattern's playhead picks the step when its time comes; the engine gets what to
//! do as [`Action`]s with the oversampled sample to do it at.

use crate::pattern::{Pattern, Playhead, STEPS, TIE, division_quarters};
use kit::midiclock::{ClockEvent, MidiClock};
use kit::stepseq::{Event, Host, Shape, StepSeq};

/// MIDI clock ticks per quarter note.
pub const MIDI_PPQN: f64 = 24.0;
/// Without a tick for this long, MIDI clock has stopped: RUN/STOP returns to the
/// internal clock.
pub const MIDI_TIMEOUT_S: f64 = 0.5;
/// Most actions in one host sample (more are dropped; a full step at the highest rate
/// has 8).
pub const MAX_ACTIONS: usize = 16;

/// What the voice does, and when: at oversampled sample `j` of this host sample.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Action {
    /// Step `step` of the pattern starts.
    Play { step: usize },
    /// A ratchet sub-note of the current step starts.
    Retrigger,
    /// The sounding note ends.
    Off,
}

/// The actions of one host sample.
#[derive(Clone, Copy, Debug)]
pub struct Actions {
    a: [(usize, Action); MAX_ACTIONS],
    n: usize,
}

impl Default for Actions {
    fn default() -> Self {
        Self {
            a: [(0, Action::Off); MAX_ACTIONS],
            n: 0,
        }
    }
}

impl Actions {
    pub fn clear(&mut self) {
        self.n = 0;
    }

    pub fn push(&mut self, j: usize, a: Action) {
        if self.n < MAX_ACTIONS {
            self.a[self.n] = (j, a);
            self.n += 1;
        }
    }

    pub fn as_slice(&self) -> &[(usize, Action)] {
        &self.a[..self.n]
    }
}

/// A step's shape for the clock: ratchet, gate in eighths, the tie (gate 8/8).
pub fn shape(p: &Pattern, step: usize) -> Shape {
    let s = p.steps[step.min(STEPS - 1)];
    Shape {
        ratchet: s.ratchet.clamp(1, 4),
        gate: f32::from(s.gate.min(TIE)) / f32::from(TIE),
        tie: s.gate >= TIE,
    }
}

/// The straight note value TEMPO selects while it is a divider (row 37): 2/1 at the
/// left end to 1/64 at the right, as the clock division index.
pub fn divider_division(tempo_knob: f32) -> u8 {
    let k = libm::roundf(tempo_knob.clamp(0.0, 10.0) / 10.0 * 7.0) as u8;
    3 * k + 1
}

/// Swing for the clock: the on-beat share and the interval in steps.
pub fn swing(p: &Pattern) -> (f64, f64) {
    let share = 0.5 + 0.5 * f64::from(p.swing.clamp(-1.0, 1.0));
    let interval = division_quarters(p.swing_interval) / division_quarters(p.division);
    (share, interval)
}

/// The engine side of the clock: the playhead picks steps, events become actions.
struct Bridge<'a> {
    pattern: &'a Pattern,
    playhead: &'a mut Playhead,
    staged: &'a mut usize,
    out: &'a mut Actions,
    os: usize,
}

impl Bridge<'_> {
    /// The oversampled sample of a time `at` (0..=1) in the host interval: the first one
    /// at or after it.
    fn j(&self, at: f32) -> usize {
        let j = libm::ceilf(at * self.os as f32) as usize;
        j.saturating_sub(1).min(self.os - 1)
    }
}

impl Host for Bridge<'_> {
    fn begin(&mut self, _clock_step: usize) -> Shape {
        let i = self.playhead.advance(self.pattern.len());
        *self.staged = i;
        shape(self.pattern, i)
    }

    fn event(&mut self, e: Event) {
        match e {
            Event::Step { at, .. } => {
                let step = *self.staged;
                self.out.push(self.j(at), Action::Play { step });
            }
            Event::Sub { at, .. } => self.out.push(self.j(at), Action::Retrigger),
            Event::Off { at } => self.out.push(self.j(at), Action::Off),
        }
    }
}

/// Which clock moves the sequencer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
    Internal,
    Midi,
}

/// The sequencer's transport and clocks.
pub struct Sequencer {
    fs: f64,
    clock: StepSeq<STEPS>,
    pub playhead: Playhead,
    /// The pattern step sounding (or last sounded).
    staged: usize,
    midi: MidiClock,
    pub follow_clock: bool,
    pub follow_start_stop: bool,
    source: Source,
    /// MIDI time base: where the ticks have put the step clock, and where it is, in
    /// steps since the last (re)start.
    tick_pos: f64,
    pos: f64,
    /// CONTINUE came: the next tick plays the next step.
    resume_on_tick: bool,
    /// START came: the next tick (the downbeat) plays the first step.
    start_on_tick: bool,
}

impl Sequencer {
    pub fn new(sample_rate: f32, seed: u64) -> Self {
        Self {
            fs: f64::from(sample_rate),
            clock: StepSeq::new(f64::from(sample_rate)),
            playhead: Playhead::new(seed),
            staged: 0,
            midi: MidiClock::new(),
            follow_clock: true,
            follow_start_stop: true,
            source: Source::Internal,
            tick_pos: 0.0,
            pos: 0.0,
            resume_on_tick: false,
            start_on_tick: false,
        }
    }

    pub fn running(&self) -> bool {
        self.clock.running()
    }

    pub fn source(&self) -> Source {
        self.source
    }

    /// The pattern step sounding, or the last one.
    pub fn step(&self) -> usize {
        self.staged
    }

    fn restart_time(&mut self) {
        self.tick_pos = 0.0;
        self.pos = 0.0;
    }

    /// Plays the playhead's current step now (a start), with its shape for the clock.
    fn play_current(&mut self, p: &Pattern, out: &mut Actions) {
        self.staged = self.playhead.step().min(p.len() - 1);
        self.clock.set_shape(shape(p, self.staged));
        out.push(0, Action::Play { step: self.staged });
    }

    /// Starts from the current step (playing it now) or stops (ending the note).
    pub fn run(&mut self, on: bool, p: &Pattern, out: &mut Actions) {
        if on == self.running() {
            return;
        }
        if on {
            if self.source == Source::Midi && !self.midi_alive() {
                self.source = Source::Internal; // ticks have stopped [SM p.58]
            }
            self.restart_time();
            self.clock.set_running(true, false);
            self.play_current(p, out);
        } else {
            self.clock.set_running(false, false);
            self.start_on_tick = false;
            self.resume_on_tick = false;
            out.push(0, Action::Off);
        }
    }

    /// Back to the first step of the playback order; a running sequence plays it now.
    pub fn reset(&mut self, p: &Pattern, out: &mut Actions) {
        self.playhead.reset(p.len());
        self.clock.reset();
        self.restart_time();
        if self.running() {
            self.clock.set_running(false, false);
            self.clock.set_running(true, false);
            self.play_current(p, out);
        }
    }

    fn midi_alive(&self) -> bool {
        self.midi.active((MIDI_TIMEOUT_S * self.fs) as u32)
    }

    /// A MIDI real-time byte: clock, START, CONTINUE, STOP.
    pub fn midi_realtime(&mut self, status: u8, p: &Pattern, out: &mut Actions) {
        let follow = match status {
            0xF8 => self.follow_clock,
            0xFA..=0xFC => self.follow_start_stop,
            _ => false,
        };
        if !follow {
            return;
        }
        if status == 0xF8 {
            self.source = Source::Midi;
        }
        let tps = division_quarters(p.division) * MIDI_PPQN;
        match self.midi.message(status, tps as f32) {
            ClockEvent::Start => {
                self.playhead.reset(p.len());
                self.clock.reset();
                if self.running() {
                    self.clock.set_running(false, false);
                    out.push(0, Action::Off);
                }
                if self.follow_clock && self.source == Source::Midi {
                    self.start_on_tick = true;
                } else {
                    self.run(true, p, out);
                }
            }
            ClockEvent::Continue => {
                if self.running() {
                    return;
                }
                if self.follow_clock && self.source == Source::Midi {
                    self.resume_on_tick = true;
                } else {
                    self.playhead.advance(p.len());
                    self.run(true, p, out);
                }
            }
            ClockEvent::Stop => {
                self.start_on_tick = false;
                self.resume_on_tick = false;
                self.run(false, p, out);
            }
            ClockEvent::Downbeat => {
                if self.start_on_tick {
                    self.start_on_tick = false;
                    self.run(true, p, out);
                }
            }
            ClockEvent::Step | ClockEvent::StepIn(_) | ClockEvent::None => {
                if self.resume_on_tick {
                    self.resume_on_tick = false;
                    self.playhead.advance(p.len());
                    self.run(true, p, out);
                } else if self.running() {
                    self.tick_pos += 1.0 / tps;
                }
            }
        }
    }

    /// One host sample: the clock moves on and the actions due in this sample go to
    /// `out` (oversampled samples `0..os`). `tempo_bpm` is the internal clock's tempo.
    pub fn tick(&mut self, tempo_bpm: f64, p: &Pattern, os: usize, out: &mut Actions) {
        let (share, interval) = swing(p);
        self.clock.set_swing(share, interval);
        let rate = match self.source {
            Source::Internal => tempo_bpm / 60.0 / division_quarters(p.division),
            Source::Midi => {
                // Position from the ticks; between ticks at the measured period, up to
                // the next tick's place.
                let tps = division_quarters(p.division) * MIDI_PPQN;
                let period = f64::from(self.midi.tick_period());
                let since = f64::from(self.midi.since_tick());
                let ahead = if period > 0.0 {
                    (since / period).min(1.0)
                } else {
                    0.0
                };
                let goal = self.tick_pos + ahead / tps;
                let dt = (goal - self.pos).clamp(0.0, 1.0);
                if self.running() {
                    self.pos += dt;
                }
                dt * self.fs
            }
        };
        self.midi.elapse(1);
        let mut b = Bridge {
            pattern: p,
            playhead: &mut self.playhead,
            staged: &mut self.staged,
            out,
            os: os.max(1),
        };
        self.clock.tick_with(rate, &mut b);
    }
}
