//! The desk transport (DK0.3): one tempo and beat position for every engine of a host.
//!
//! The host keeps a [`Clock`] and hands each engine a [`Transport`] at the start of every
//! block ([`crate::Instrument::transport`]); then it advances the clock by the block.
//!
//! - **Internal:** a tempo of 20–10 000 BPM (D-167); the beat runs while the transport runs.
//!   START (also [`Clock::start`]) resets to beat 0 and runs, STOP halts, CONTINUE runs
//!   on from where it stopped.
//! - **MIDI clock:** 24 ticks per quarter note from the host's MIDI input. START resets
//!   to beat 0 and the first tick after it is that downbeat; every later tick is 1/24 of
//!   a beat. Between ticks the beat moves on at the measured tick rate, but never past
//!   the next tick, so it never runs backwards. SONG POSITION (in sixteenths) moves the
//!   beat while stopped; the first tick after CONTINUE then plays that position. The
//!   tempo is measured over the last beat of ticks; a gap longer than a tick at 20 BPM,
//!   or one across START, is a pause and not counted.
//!
//! The web host (web/src/kit/audio/transport.ts) follows the same rules; the tests here
//! and there share their cases.

/// What an engine is told each block.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Transport {
    /// Tempo, beats (quarter notes) per minute.
    pub bpm: f32,
    /// Beat position at the start of the block (0 = the downbeat after START).
    pub beat: f64,
    pub running: bool,
}

impl Default for Transport {
    fn default() -> Self {
        Self {
            bpm: 120.0,
            beat: 0.0,
            running: false,
        }
    }
}

pub const MIN_BPM: f32 = 20.0;
/// Up to the instruments' own clock ranges (Kettle 10 000 BPM), not a song's (D-167).
pub const MAX_BPM: f32 = 10_000.0;
/// MIDI clock ticks per beat.
pub const PPQ: u32 = 24;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
    Internal,
    MidiClock,
}

#[derive(Clone, Copy, Debug)]
pub struct Clock {
    rate: f64,
    source: Source,
    bpm: f64,
    beat: f64,
    running: bool,
    // MIDI clock.
    ticks: u64,
    /// The next tick is the downbeat of the position in `ticks` (after START, or after
    /// CONTINUE following a song position).
    armed: bool,
    /// Samples since the last tick (u64::MAX: none yet).
    since_tick: u64,
    /// Samples between the last PPQ + 1 ticks (a ring of tick intervals), and its sum.
    intervals: [u64; PPQ as usize],
    filled: usize,
    next: usize,
    sum: u64,
}

impl Clock {
    /// A stopped clock at beat 0, internal, 120 BPM. `rate` in Hz.
    pub fn new(rate: f32) -> Self {
        Self {
            rate: f64::from(rate),
            source: Source::Internal,
            bpm: 120.0,
            beat: 0.0,
            running: false,
            ticks: 0,
            armed: false,
            since_tick: u64::MAX,
            intervals: [0; PPQ as usize],
            filled: 0,
            next: 0,
            sum: 0,
        }
    }

    pub fn source(&self) -> Source {
        self.source
    }

    /// Choose the source; the position and running state stay.
    pub fn set_source(&mut self, s: Source) {
        if s != self.source {
            self.source = s;
            self.since_tick = u64::MAX;
            self.filled = 0;
            self.next = 0;
            self.sum = 0;
            self.ticks = self.ticks_at(self.beat);
            // The next tick moves on from here (DK0.5): no downbeat pending.
            self.armed = false;
        }
    }

    /// The internal tempo, clamped to MIN_BPM..=MAX_BPM (ignored while following MIDI
    /// clock, which measures its own).
    pub fn set_bpm(&mut self, bpm: f32) {
        if bpm.is_finite() && self.source == Source::Internal {
            self.bpm = f64::from(bpm.clamp(MIN_BPM, MAX_BPM));
        }
    }

    pub fn start(&mut self) {
        self.realtime(0xFA);
    }

    pub fn stop(&mut self) {
        self.realtime(0xFC);
    }

    /// What engines are told now.
    pub fn transport(&self) -> Transport {
        Transport {
            bpm: self.bpm as f32,
            beat: self.beat,
            running: self.running,
        }
    }

    fn ticks_at(&self, beat: f64) -> u64 {
        libm::floor(beat * f64::from(PPQ)).max(0.0) as u64
    }

    /// A MIDI real-time byte (0xF8 tick, 0xFA start, 0xFB continue, 0xFC stop). Ticks
    /// count only with the MIDI clock source; the others work with either source.
    pub fn realtime(&mut self, status: u8) {
        match status {
            0xFA => {
                self.beat = 0.0;
                self.ticks = 0;
                self.running = true;
                self.armed = true;
                // The interval across START is not a tempo (DK0.5).
                self.since_tick = u64::MAX;
            }
            0xFB => self.running = true,
            0xFC => self.running = false,
            0xF8 if self.source == Source::MidiClock => self.tick(),
            _ => {}
        }
    }

    /// Song position: `sixteenths` since the start (MIDI 0xF2). Taken while stopped.
    pub fn song_position(&mut self, sixteenths: u16) {
        if self.running {
            return;
        }
        self.ticks = u64::from(sixteenths) * u64::from(PPQ / 4);
        self.beat = self.ticks as f64 / f64::from(PPQ);
        self.armed = self.source == Source::MidiClock;
    }

    fn tick(&mut self) {
        // A gap longer than a tick at MIN_BPM is a pause, not a tempo (DK0.5).
        let slowest = 60.0 * self.rate / f64::from(MIN_BPM * PPQ as f32);
        if self.since_tick != u64::MAX && (self.since_tick as f64) <= slowest {
            let dt = self.since_tick;
            if self.filled == self.intervals.len() {
                self.sum -= self.intervals[self.next];
            } else {
                self.filled += 1;
            }
            self.intervals[self.next] = dt;
            self.sum += dt;
            self.next = (self.next + 1) % self.intervals.len();
            if self.sum > 0 {
                let per_tick = self.sum as f64 / self.filled as f64;
                self.bpm = (60.0 * self.rate / (per_tick * f64::from(PPQ)))
                    .clamp(f64::from(MIN_BPM), f64::from(MAX_BPM));
            }
        }
        self.since_tick = 0;
        if !self.running {
            return;
        }
        if self.armed {
            self.armed = false;
        } else {
            self.ticks += 1;
        }
        self.beat = self.ticks as f64 / f64::from(PPQ);
    }

    /// Advance by a block of `frames` (after the engines have rendered it).
    pub fn advance(&mut self, frames: usize) {
        let n = frames as u64;
        match self.source {
            Source::Internal => {
                if self.running {
                    self.beat += n as f64 * self.bpm / (60.0 * self.rate);
                }
            }
            Source::MidiClock => {
                if self.since_tick != u64::MAX {
                    self.since_tick = self.since_tick.saturating_add(n);
                }
                if self.running && !self.armed && self.filled > 0 {
                    // Between ticks: on at the measured rate, short of the next tick.
                    let per_tick = self.sum as f64 / self.filled as f64;
                    let frac = (self.since_tick as f64 / per_tick).min(0.999);
                    self.beat = (self.ticks as f64 + frac) / f64::from(PPQ);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const RATE: f32 = 48_000.0;

    /// 120 BPM at 48 kHz: one beat is 24 000 samples. After N samples, in blocks of
    /// any size, the beat is N / 24 000 to within one sample.
    #[test]
    fn internal_beat_is_exact_to_a_sample() {
        let mut c = Clock::new(RATE);
        c.set_bpm(120.0);
        c.start();
        let mut n = 0usize;
        for (i, block) in (0..20_000).map(|i| (i, 1 + (i * 37) % 128)) {
            c.advance(block);
            n += block;
            if i % 997 == 0 {
                let err = c.transport().beat * 24_000.0 - n as f64;
                assert!(err.abs() < 1.0, "after {n} samples: {err} samples off");
            }
        }
        assert!(n > 1_000_000);
        let err = c.transport().beat * 24_000.0 - n as f64;
        assert!(err.abs() < 1.0, "after {n} samples: {err} samples off");
    }

    #[test]
    fn internal_stop_continue_start_and_tempo_range() {
        let mut c = Clock::new(RATE);
        c.advance(48_000);
        assert_eq!(c.transport().beat, 0.0, "a stopped clock stays");
        c.start();
        c.advance(24_000);
        c.stop();
        c.advance(24_000);
        assert_eq!(c.transport().beat, 1.0);
        c.realtime(0xFB);
        c.advance(12_000);
        assert_eq!(c.transport().beat, 1.5);
        c.start();
        assert_eq!(
            c.transport(),
            Transport {
                bpm: 120.0,
                beat: 0.0,
                running: true
            }
        );
        // The instruments' own clocks run far past a song's tempo (Kettle's to 10 000 BPM,
        // Colander's to 3000), and the desk's clock reaches them (D-167).
        c.set_bpm(3000.0);
        assert_eq!(c.transport().bpm, 3000.0);
        c.set_bpm(10_000.0);
        assert_eq!(c.transport().bpm, 10_000.0);
        c.set_bpm(20_000.0);
        assert_eq!(c.transport().bpm, MAX_BPM);
        assert_eq!(MAX_BPM, 10_000.0);
        c.set_bpm(1.0);
        assert_eq!(c.transport().bpm, MIN_BPM);
        c.set_bpm(f32::NAN);
        assert_eq!(c.transport().bpm, MIN_BPM);
    }

    /// Ticks every 1000 samples at 48 kHz: 24 per 24 000 samples, 120 BPM. START, the
    /// downbeat tick and 48 more: beat 2. Between ticks the beat moves on, never past
    /// the next tick.
    #[test]
    fn midi_clock_gives_the_expected_beats() {
        let mut c = Clock::new(RATE);
        c.set_source(Source::MidiClock);
        // Ticks before START set the tempo but not the beat.
        for _ in 0..30 {
            c.realtime(0xF8);
            c.advance(1000);
        }
        assert_eq!(c.transport().beat, 0.0);
        assert!(!c.transport().running);
        assert!(
            (c.transport().bpm - 120.0).abs() < 1e-3,
            "{}",
            c.transport().bpm
        );
        c.realtime(0xFA);
        let mut last = 0.0;
        for k in 0..=48 {
            c.realtime(0xF8);
            let at_tick = c.transport().beat;
            assert_eq!(at_tick, f64::from(k) / 24.0, "tick {k}");
            assert!(at_tick >= last, "never backwards");
            for _ in 0..4 {
                c.advance(250);
                let b = c.transport().beat;
                assert!(
                    b >= at_tick && b < at_tick + 1.0 / 24.0,
                    "between ticks {b}"
                );
                last = b;
            }
        }
        assert!((c.transport().beat - (2.0 + 0.999 / 24.0)).abs() < 1e-9);
        // A late tick does not overshoot: the beat waits at the next tick.
        c.advance(5000);
        assert!(c.transport().beat < 2.0 + 1.0 / 24.0);
        // Faster ticks: the tempo follows within a beat.
        for _ in 0..25 {
            c.realtime(0xF8);
            c.advance(500);
        }
        assert!(
            (c.transport().bpm - 240.0).abs() < 1e-3,
            "{}",
            c.transport().bpm
        );
    }

    #[test]
    fn start_resets_to_beat_0_and_song_position_moves_while_stopped() {
        let mut c = Clock::new(RATE);
        c.set_source(Source::MidiClock);
        c.realtime(0xFA);
        for _ in 0..30 {
            c.realtime(0xF8);
            c.advance(1000);
        }
        assert!(c.transport().beat > 1.0);
        c.realtime(0xFA);
        assert_eq!(c.transport().beat, 0.0);
        c.realtime(0xF8);
        assert_eq!(
            c.transport().beat,
            0.0,
            "the first tick after START is the downbeat"
        );
        c.realtime(0xF8);
        assert_eq!(c.transport().beat, 1.0 / 24.0);
        // Ignored while running; taken while stopped.
        c.song_position(16);
        assert_eq!(c.transport().beat, 1.0 / 24.0);
        c.realtime(0xFC);
        c.song_position(16);
        assert_eq!(c.transport().beat, 4.0, "16 sixteenths = 4 beats");
        c.realtime(0xFB);
        c.realtime(0xF8);
        assert_eq!(
            c.transport().beat,
            4.0,
            "the first tick after CONTINUE plays the position"
        );
        c.realtime(0xF8);
        assert_eq!(c.transport().beat, 4.0 + 1.0 / 24.0);
        // Internal START works the same.
        c.set_source(Source::Internal);
        c.start();
        assert_eq!(c.transport().beat, 0.0);
    }

    /// DK0.5: switching to MIDI clock while running carries on from where the internal
    /// clock was: the next tick never steps back.
    #[test]
    fn a_source_change_while_running_never_steps_back() {
        let mut c = Clock::new(RATE);
        c.start();
        c.advance(10_500); // beat 0.4375: 10.5 ticks
        let before = c.transport().beat;
        c.set_source(Source::MidiClock);
        c.realtime(0xF8);
        assert!(
            c.transport().beat >= before,
            "{} < {before}",
            c.transport().beat
        );
        assert!(c.transport().beat <= before + 1.0 / 24.0);
    }

    /// DK0.5: a pause in the clock (a gap longer than a 20 BPM tick, or one across START)
    /// does not drag the tempo down.
    #[test]
    fn tick_gaps_do_not_skew_the_tempo() {
        let mut c = Clock::new(RATE);
        c.set_source(Source::MidiClock);
        let ticks = |c: &mut Clock, n: usize| {
            for _ in 0..n {
                c.realtime(0xF8);
                c.advance(1000);
            }
        };
        ticks(&mut c, 30);
        c.advance(48_000 * 5); // the clock pauses 5 s
        ticks(&mut c, 3);
        assert!(
            (c.transport().bpm - 120.0).abs() < 1e-3,
            "{}",
            c.transport().bpm
        );
        // A short pause across START: the interval that spans it is not counted.
        c.advance(3000);
        c.realtime(0xFA);
        ticks(&mut c, 3);
        assert!(
            (c.transport().bpm - 120.0).abs() < 1e-3,
            "{}",
            c.transport().bpm
        );
    }
}
