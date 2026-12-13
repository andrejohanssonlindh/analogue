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
//! The TEMPO jack (S3.4, SPEC §3.1) adds two more:
//! - **Jack pulses** in Single Clock Advance (one pulse a step) and Analog Clock (the
//!   setup PPQN) modes, followed as MIDI clock is. The first pulse while running moves
//!   to the next step; ratchets and gate lengths follow a steady clock. Analog Clock
//!   overrides MIDI clock and returns to the other clocks when its pulses stop; Single
//!   Clock Advance keeps the internal clock off until RUN/STOP or TEMPO is touched.
//!   Pre-arm starts a stopped sequencer on the next pulse [SM p.41].
//! - **Step address**: a changed address plays that step at once (its gate and
//!   ratchets at TEMPO) and waits; RUN/STOP returns to normal playback [SM p.56].
//!
//! Swing (every time base): the on-beat takes `0.5 + 0.5 a` of a pair of swing
//! intervals (row 26); the interval is a note value of its own.
//!
//! The pattern's playhead picks the step when its time comes; the engine gets what to
//! do as [`Action`]s with the oversampled sample to do it at.

use crate::pattern::{Order, Pattern, Playhead, STEPS, TIE, division_quarters};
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

/// Steps in one pass of a pattern of `len` steps in `order` (a delayed pattern change
/// waits for it): the pendulum's pass goes up and back.
pub fn pass_len(order: Order, len: usize) -> usize {
    match order {
        Order::Pendulum => (2 * len).saturating_sub(2).max(1),
        _ => len.max(1),
    }
}

/// The engine side of the clock: the playhead picks steps, events become actions.
struct Bridge<'a> {
    pattern: &'a Pattern,
    /// A pattern waiting for the end of this one's pass (delayed pattern change).
    next: Option<&'a Pattern>,
    playhead: &'a mut Playhead,
    staged: &'a mut usize,
    plays: &'a mut u64,
    pass: &'a mut usize,
    switched: &'a mut bool,
    hold: bool,
    reset_held: bool,
    live_ratchet: Option<u8>,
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
        if self.reset_held {
            // RESET held: the first step repeats [SM p.57].
            self.playhead.reset(self.pattern.len());
            *self.pass = 0;
        } else if !self.hold {
            *self.pass += 1;
            let done = *self.pass >= pass_len(self.playhead.order, self.pattern.len());
            match self.next.filter(|_| done) {
                Some(n) => {
                    self.pattern = n;
                    self.next = None;
                    *self.switched = true;
                    self.playhead.reset(n.len());
                    *self.pass = 0;
                }
                None => {
                    self.playhead.advance(self.pattern.len());
                }
            }
        }
        // HOLD: the current step repeats [SM p.29][SM p.57].
        let i = self.playhead.step().min(self.pattern.len() - 1);
        *self.staged = i;
        let mut sh = shape(self.pattern, i);
        if let Some(r) = self.live_ratchet {
            sh.ratchet = r.clamp(1, 4);
        }
        sh
    }

    fn event(&mut self, e: Event) {
        match e {
            Event::Step { at, .. } => {
                let step = *self.staged;
                *self.plays += 1;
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
    /// Pulses at the TEMPO jack (Single Clock Advance or Analog Clock).
    Jack,
    /// The TEMPO jack's step address.
    Address,
}

/// The TEMPO jack's mode (setup page 3) [SM p.56].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TempoMode {
    Cv,
    SingleClockAdvance,
    AnalogClock,
    StepAddress,
}

impl TempoMode {
    pub fn from_index(i: f32) -> Self {
        match libm::roundf(i) as i32 {
            0 => TempoMode::Cv,
            2 => TempoMode::AnalogClock,
            3 => TempoMode::StepAddress,
            _ => TempoMode::SingleClockAdvance,
        }
    }

    pub fn index(self) -> f32 {
        match self {
            TempoMode::Cv => 0.0,
            TempoMode::SingleClockAdvance => 1.0,
            TempoMode::AnalogClock => 2.0,
            TempoMode::StepAddress => 3.0,
        }
    }
}

/// Clock input PPQN values (setup page 4) [SM p.60].
pub const PPQN_VALUES: [u8; 16] = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 24, 48];

/// The allowed PPQN nearest to `v`.
pub fn snap_ppqn(v: f32) -> u8 {
    let mut best = PPQN_VALUES[0];
    for &q in &PPQN_VALUES {
        if (f32::from(q) - v).abs() < (f32::from(best) - v).abs() {
            best = q;
        }
    }
    best
}

/// Where a step boundary on a pulse may be reached before the pulse: just short of it,
/// so a late pulse holds the step back.
const NEAR_TICK: f64 = 1.0 - 1e-6;

/// The sequencer's transport and clocks.
pub struct Sequencer {
    fs: f64,
    rate: f64,
    clock: StepSeq<STEPS>,
    pub playhead: Playhead,
    /// The pattern step sounding (or last sounded), and how many steps have started.
    staged: usize,
    plays: u64,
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
    /// The TEMPO jack: its mode, clock PPQN, pulse follower and step address.
    pub tempo_mode: TempoMode,
    pub ppqn: u8,
    jack: MidiClock,
    address: Option<usize>,
    /// Pre-armed: the next jack pulse starts the sequencer.
    armed: bool,
    /// The playhead's step has not played yet (power-up, RESET, a new pattern): a start
    /// plays it; otherwise a start resumes from the next step [SM p.29].
    fresh: bool,
    /// HOLD and RESET held (button or jack), and the live ratchet (SHIFT + GLIDE).
    pub hold: bool,
    pub reset_held: bool,
    pub live_ratchet: Option<u8>,
    /// Steps into the current pattern's pass, and the location waiting for its end.
    pass: usize,
    pending: Option<usize>,
}

impl Sequencer {
    pub fn new(sample_rate: f32, seed: u64) -> Self {
        Self {
            fs: f64::from(sample_rate),
            rate: 0.0,
            clock: StepSeq::new(f64::from(sample_rate)),
            playhead: Playhead::new(seed),
            staged: 0,
            plays: 0,
            midi: MidiClock::new(),
            follow_clock: true,
            follow_start_stop: true,
            source: Source::Internal,
            tick_pos: 0.0,
            pos: 0.0,
            resume_on_tick: false,
            start_on_tick: false,
            tempo_mode: TempoMode::SingleClockAdvance,
            ppqn: 4,
            jack: MidiClock::new(),
            address: None,
            armed: false,
            fresh: true,
            hold: false,
            reset_held: false,
            live_ratchet: None,
            pass: 0,
            pending: None,
        }
    }

    /// A location waiting to take over at the end of the pattern's pass.
    pub fn pending(&self) -> Option<usize> {
        self.pending
    }

    /// Queues location `loc` for the end of the pass (delayed pattern change) [SM p.38].
    pub fn queue(&mut self, loc: usize) {
        self.pending = Some(loc);
    }

    /// A new pattern takes over now: from its first step, playing it at once when
    /// running [SM p.38].
    pub fn switch_now(&mut self, p: &Pattern, out: &mut Actions) {
        self.pending = None;
        self.playhead.reset(p.len());
        self.pass = 0;
        self.fresh = true;
        if self.running() {
            self.restart_time();
            self.clock.set_running(false, false);
            self.clock.set_running(true, false);
            out.push(0, Action::Off);
            self.play_current(p, out);
        }
    }

    pub fn armed(&self) -> bool {
        self.armed
    }

    /// Clock ticks or jack pulses still coming: within half a second, or two periods of
    /// a slow clock.
    fn alive(c: &MidiClock, fs: f64) -> bool {
        let t = (MIDI_TIMEOUT_S * fs).max(2.0 * f64::from(c.tick_period()));
        c.active(t as u32)
    }

    fn jack_alive(&self) -> bool {
        Self::alive(&self.jack, self.fs)
    }

    /// Jack pulses per step in the clock modes.
    fn pulses_per_step(&self, p: &Pattern) -> f64 {
        match self.tempo_mode {
            TempoMode::AnalogClock => f64::from(self.ppqn) * division_quarters(p.division),
            _ => 1.0,
        }
    }

    /// Ends the sounding step and plays the next one now, with the step time restarted.
    fn next_now(&mut self, p: &Pattern, out: &mut Actions) {
        self.playhead.advance(p.len());
        self.pass += 1;
        self.restart_time();
        self.clock.set_running(false, false);
        self.clock.set_running(true, false);
        out.push(0, Action::Off);
        self.play_current(p, out);
    }

    /// A rising edge at the TEMPO jack in a clock mode (the engine checks the level and
    /// the slope).
    pub fn jack_pulse(&mut self, p: &Pattern, out: &mut Actions) {
        if !matches!(
            self.tempo_mode,
            TempoMode::SingleClockAdvance | TempoMode::AnalogClock
        ) {
            return;
        }
        let tps = self.pulses_per_step(p);
        self.jack.tick(tps as f32);
        if self.armed {
            self.armed = false;
            self.source = Source::Jack;
            self.run(true, p, out);
            return;
        }
        if !self.running() {
            return;
        }
        if self.source != Source::Jack {
            self.source = Source::Jack;
            self.next_now(p, out);
            return;
        }
        self.tick_pos += 1.0 / tps;
    }

    /// The TEMPO jack's level in step-address mode, as a fraction 0..1 of its range: a
    /// new address plays its step; the first reading only sets the reference.
    pub fn jack_address(&mut self, frac: f32, p: &Pattern, out: &mut Actions) {
        let n = p.len();
        let a = ((frac.clamp(0.0, 1.0) * n as f32) as usize).min(n - 1);
        match self.address {
            None => self.address = Some(a),
            Some(b) if b == a => {}
            Some(_) => {
                self.address = Some(a);
                self.source = Source::Address;
                self.playhead.go(a);
                self.restart_time();
                self.clock.set_running(false, false);
                self.clock.set_running(true, false);
                out.push(0, Action::Off);
                self.play_current(p, out);
            }
        }
    }

    /// The TEMPO jack lost its cable: back to the other clocks.
    pub fn jack_unplugged(&mut self) {
        self.address = None;
        self.armed = false;
        if matches!(self.source, Source::Jack | Source::Address) {
            self.source = Source::Internal;
            self.restart_time();
        }
    }

    /// Pre-arm (KB + STEP + RUN/STOP) in the clock modes: a stopped sequencer starts on
    /// the next pulse [SM p.41]. False in the other modes.
    pub fn arm(&mut self) -> bool {
        let clock_mode = matches!(
            self.tempo_mode,
            TempoMode::SingleClockAdvance | TempoMode::AnalogClock
        );
        if clock_mode && !self.running() {
            self.armed = true;
        }
        clock_mode
    }

    /// TEMPO turned: in Single Clock Advance, once pulses have stopped, the internal
    /// clock takes over again [SM p.56].
    pub fn tempo_turned(&mut self) {
        if self.source == Source::Jack && !self.jack_alive() {
            self.source = Source::Internal;
            self.restart_time();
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

    /// Steps started so far (each `Action::Play`), for tests and step indicators.
    pub fn plays(&self) -> u64 {
        self.plays
    }

    /// The step clock's rate at the last tick, steps a second (before swing).
    pub fn rate(&self) -> f64 {
        self.rate
    }

    fn restart_time(&mut self) {
        self.tick_pos = 0.0;
        self.pos = 0.0;
    }

    /// Plays the playhead's current step now (a start), with its shape for the clock.
    fn play_current(&mut self, p: &Pattern, out: &mut Actions) {
        self.staged = self.playhead.step().min(p.len() - 1);
        let mut sh = shape(p, self.staged);
        if let Some(r) = self.live_ratchet {
            sh.ratchet = r.clamp(1, 4);
        }
        self.clock.set_shape(sh);
        self.plays += 1;
        self.fresh = false;
        out.push(0, Action::Play { step: self.staged });
    }

    /// Starts (playing the step at once: the playhead's step when fresh, else the next)
    /// or stops on the step played (ending the note) [SM p.29].
    pub fn run(&mut self, on: bool, p: &Pattern, out: &mut Actions) {
        self.armed = false;
        if on == self.running() {
            return;
        }
        if on {
            let stale = match self.source {
                Source::Midi => !self.midi_alive(), // ticks have stopped [SM p.58]
                Source::Jack => !self.jack_alive(),
                Source::Address => true,
                Source::Internal => false,
            };
            if stale {
                self.source = Source::Internal;
            }
            self.restart_time();
            self.clock.set_running(true, false);
            if !self.fresh {
                self.playhead.advance(p.len()); // resume from the next step [SM p.29]
                self.pass += 1;
            }
            self.play_current(p, out);
        } else {
            self.clock.set_running(false, false);
            self.start_on_tick = false;
            self.resume_on_tick = false;
            out.push(0, Action::Off);
        }
    }

    /// Back to the first step of the playback order; a running sequence plays it now, a
    /// stopped one plays it on the next start [SM p.29].
    pub fn reset(&mut self, p: &Pattern, out: &mut Actions) {
        self.playhead.reset(p.len());
        self.clock.reset();
        self.restart_time();
        self.pass = 0;
        self.fresh = true;
        if self.running() {
            self.clock.set_running(false, false);
            self.clock.set_running(true, false);
            out.push(0, Action::Off);
            self.play_current(p, out);
        }
    }

    fn midi_alive(&self) -> bool {
        Self::alive(&self.midi, self.fs)
    }

    /// RUN/STOP: after a step address took over, normal playback again (running);
    /// otherwise start or stop.
    pub fn run_stop(&mut self, p: &Pattern, out: &mut Actions) {
        if self.source == Source::Address {
            self.source = Source::Internal;
            self.restart_time();
            if !self.running() {
                self.run(true, p, out);
            }
            return;
        }
        let on = !self.running();
        self.run(on, p, out);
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
        // MIDI clock overrides the internal clock; a jack clock overrides MIDI clock while
        // its pulses come, and a step address overrides both [SM p.55][SM p.56].
        let takes_over = match self.source {
            Source::Internal => true,
            Source::Jack => !self.jack_alive(),
            Source::Midi | Source::Address => false,
        };
        if status == 0xF8 && takes_over {
            self.source = Source::Midi;
            self.restart_time();
        }
        let tps = division_quarters(p.division) * MIDI_PPQN;
        match self.midi.message(status, tps as f32) {
            ClockEvent::Start => {
                self.playhead.reset(p.len());
                self.clock.reset();
                self.pass = 0;
                self.fresh = true;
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
                    self.run(true, p, out); // resumes on the next step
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
                if self.source != Source::Midi {
                    return;
                }
                if self.resume_on_tick {
                    self.resume_on_tick = false;
                    self.run(true, p, out); // resumes on the next step
                } else if self.running() {
                    self.tick_pos += 1.0 / tps;
                }
            }
        }
    }

    /// One host sample: the clock moves on and the actions due in this sample go to
    /// `out` (oversampled samples `0..os`). `tempo_bpm` is the internal clock's tempo.
    /// `next` is the pending location's pattern (see `queue`); true when it took over
    /// in this sample (the engine then makes it the active pattern).
    pub fn tick(
        &mut self,
        tempo_bpm: f64,
        p: &Pattern,
        next: Option<&Pattern>,
        os: usize,
        out: &mut Actions,
    ) -> bool {
        let (share, interval) = swing(p);
        self.clock.set_swing(share, interval);
        // An analog clock that has stopped gives way to the other clocks [SM p.56].
        if self.source == Source::Jack
            && self.tempo_mode == TempoMode::AnalogClock
            && !self.jack_alive()
        {
            self.source = Source::Internal;
            self.restart_time();
        }
        self.clock.set_wait(self.source == Source::Address);
        let internal = tempo_bpm / 60.0 / division_quarters(p.division);
        let rate = match self.source {
            Source::Internal | Source::Address => internal,
            Source::Midi => {
                let tps = division_quarters(p.division) * MIDI_PPQN;
                self.follow(self.midi, tps)
            }
            Source::Jack => {
                let tps = self.pulses_per_step(p);
                self.follow(self.jack, tps)
            }
        };
        self.rate = rate;
        self.midi.elapse(1);
        self.jack.elapse(1);
        let mut switched = false;
        let mut b = Bridge {
            pattern: p,
            next: next.filter(|_| self.pending.is_some()),
            playhead: &mut self.playhead,
            staged: &mut self.staged,
            plays: &mut self.plays,
            pass: &mut self.pass,
            switched: &mut switched,
            hold: self.hold,
            reset_held: self.reset_held,
            live_ratchet: self.live_ratchet,
            out,
            os: os.max(1),
        };
        self.clock.tick_with(rate, &mut b);
        if switched {
            self.pending = None;
        }
        switched
    }

    /// The step clock's rate (steps per second) to follow a clock of `tps` ticks a step:
    /// on from the last tick's place at the measured period, up to just short of the
    /// next tick's.
    fn follow(&mut self, c: MidiClock, tps: f64) -> f64 {
        let period = f64::from(c.tick_period());
        let since = f64::from(c.since_tick());
        let ahead = if period > 0.0 {
            (since / period).min(NEAR_TICK)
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
}
