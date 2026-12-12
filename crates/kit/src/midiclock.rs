//! A clock follower for MIDI clock (24 ticks per quarter note) or an analog clock at
//! N pulses per quarter (J2, D-066).
//!
//! The instrument says how many ticks a step lasts, possibly fractional (1/64 = 1.5
//! ticks at 24 ppqn). Steps on a tick come back as [`ClockEvent::Step`]; a step that
//! falls between two ticks is announced at the tick before it as
//! [`ClockEvent::StepIn`] with the fraction of a tick to wait, which the instrument
//! turns into samples with [`MidiClock::tick_period`]. START makes the next tick the
//! downbeat; CONTINUE resumes; STOP halts. [`MidiClock::elapse`] (once per block)
//! keeps the tick period estimate and the age of the last tick, for a timeout that
//! falls back to the internal clock.

/// What a clock message means for the sequencer.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ClockEvent {
    /// Nothing to do.
    None,
    /// START: reset to the first step; the next tick is the downbeat.
    Start,
    /// CONTINUE: resume from the current step.
    Continue,
    /// STOP.
    Stop,
    /// The first tick after START: play the current (first) step.
    Downbeat,
    /// A step boundary at this tick: advance.
    Step,
    /// A step boundary this many ticks after this one (0 < t < 1): advance then.
    StepIn(f32),
}

const EPS: f32 = 1e-4;

/// Follows a stream of clock ticks and transport messages.
#[derive(Clone, Copy, Debug)]
pub struct MidiClock {
    /// Ticks since the last step boundary (negative while a scheduled step is pending).
    phase: f32,
    first: bool,
    since_tick: u32,
    period: f32,
}

impl Default for MidiClock {
    fn default() -> Self {
        Self::new()
    }
}

impl MidiClock {
    pub const fn new() -> Self {
        Self {
            phase: 0.0,
            first: false,
            since_tick: u32::MAX,
            period: 0.0,
        }
    }

    /// A real-time status byte: 0xF8 tick, 0xFA start, 0xFB continue, 0xFC stop.
    /// `ticks_per_step` (≥ 1) applies to ticks.
    pub fn message(&mut self, status: u8, ticks_per_step: f32) -> ClockEvent {
        match status {
            0xFA => {
                self.phase = 0.0;
                self.first = true;
                ClockEvent::Start
            }
            0xFB => ClockEvent::Continue,
            0xFC => {
                self.first = false;
                ClockEvent::Stop
            }
            0xF8 => self.tick(ticks_per_step),
            _ => ClockEvent::None,
        }
    }

    /// One clock tick (an analog clock pulse calls this directly).
    pub fn tick(&mut self, ticks_per_step: f32) -> ClockEvent {
        if self.since_tick != u32::MAX {
            let p = self.since_tick as f32;
            self.period = if self.period > 0.0 {
                0.5 * (self.period + p)
            } else {
                p
            };
        }
        self.since_tick = 0;
        if self.first {
            self.first = false;
            self.phase = 0.0;
            return ClockEvent::Downbeat;
        }
        let tps = ticks_per_step.max(1.0);
        self.phase += 1.0;
        if self.phase >= tps - EPS {
            self.phase -= tps;
            if self.phase.abs() < EPS {
                self.phase = 0.0;
            }
            ClockEvent::Step
        } else if self.phase + 1.0 > tps + EPS {
            let wait = tps - self.phase;
            self.phase -= tps;
            ClockEvent::StepIn(wait)
        } else {
            ClockEvent::None
        }
    }

    /// Back to the start of a step (e.g. a reset from the panel), keeping the tempo.
    pub fn realign(&mut self) {
        self.phase = 0.0;
    }

    /// `n` samples passed (once per block, after its messages).
    pub fn elapse(&mut self, n: u32) {
        self.since_tick = self.since_tick.saturating_add(n);
    }

    /// Samples per tick, smoothed over the last ticks; 0 before two ticks.
    pub fn tick_period(&self) -> f32 {
        self.period
    }

    /// Samples since the last tick (`u32::MAX` before the first).
    pub fn since_tick(&self) -> u32 {
        self.since_tick
    }

    /// Whether a tick came within `timeout` samples (for falling back to the internal
    /// clock).
    pub fn active(&self, timeout: u32) -> bool {
        self.since_tick <= timeout
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Runs `n` ticks after START at `tps`, returning the step times in ticks after the
    /// downbeat (scheduled steps at their fractional time).
    fn steps(tps: f32, n: u32) -> Vec<f32> {
        let mut c = MidiClock::new();
        assert_eq!(c.message(0xFA, tps), ClockEvent::Start);
        assert_eq!(c.message(0xF8, tps), ClockEvent::Downbeat);
        let mut out = vec![0.0];
        for t in 1..=n {
            match c.message(0xF8, tps) {
                ClockEvent::Step => out.push(t as f32),
                ClockEvent::StepIn(w) => out.push(t as f32 + w),
                ClockEvent::None => {}
                e => panic!("{e:?}"),
            }
        }
        out
    }

    #[test]
    fn whole_ticks_step_on_the_tick() {
        for tps in [24.0, 12.0, 8.0, 6.0, 4.0, 3.0, 1.0] {
            let s = steps(tps, 96);
            let want: Vec<f32> = (0..=(96.0 / tps) as u32).map(|k| k as f32 * tps).collect();
            assert_eq!(s, want, "{tps}");
        }
    }

    #[test]
    fn fractional_ticks_land_between_ticks() {
        for tps in [1.5_f32, 2.25, 4.5, 2.0 / 3.0 * 3.0, 16.0 / 3.0] {
            // A step announced at the last tick falls after it: count those due by then.
            let s: Vec<f32> = steps(tps, 240)
                .into_iter()
                .filter(|&t| t <= 240.0 + 1e-3)
                .collect();
            for (k, t) in s.iter().enumerate() {
                assert!((t - k as f32 * tps).abs() < 1e-3, "{tps}: step {k} at {t}");
            }
            assert_eq!(s.len(), (240.0 / tps) as usize + 1, "{tps}");
        }
    }

    /// J12: step times in samples, at 60/120/240 BPM and 48 kHz, through `tick_period()`
    /// as an engine turns `StepIn` into a delay: within one sample of the ideal grid.
    #[test]
    fn step_times_in_samples_are_within_one_sample() {
        let fs = 48_000.0_f64;
        for bpm in [60.0_f64, 120.0, 240.0] {
            let period = fs * 60.0 / (bpm * 24.0); // samples per tick
            for tps in [6.0_f32, 1.5, 2.25, 4.5, 16.0 / 3.0] {
                let mut c = MidiClock::new();
                c.message(0xFA, tps);
                let mut steps = Vec::new();
                let mut at = 0_u64; // sample of this tick
                for k in 0..240_u64 {
                    let next = ((k + 1) as f64 * period).round() as u64;
                    match c.message(0xF8, tps) {
                        ClockEvent::Downbeat | ClockEvent::Step => steps.push(at as f64),
                        ClockEvent::StepIn(w) => {
                            steps.push(at as f64 + (w * c.tick_period()) as f64)
                        }
                        ClockEvent::None => {}
                        e => panic!("{e:?}"),
                    }
                    c.elapse((next - at) as u32);
                    at = next;
                }
                // The first fractional step comes before two ticks have set the period.
                for (k, &t) in steps.iter().enumerate().skip(2) {
                    let want = k as f64 * tps as f64 * period;
                    assert!(
                        (t - want).abs() < 1.0,
                        "{bpm} BPM, {tps} ticks/step: step {k} at {t}, want {want}"
                    );
                }
            }
        }
    }

    #[test]
    fn continue_stop_and_restart() {
        let mut c = MidiClock::new();
        c.message(0xFA, 6.0);
        c.message(0xF8, 6.0);
        for _ in 0..4 {
            assert_eq!(c.message(0xF8, 6.0), ClockEvent::None);
        }
        assert_eq!(c.message(0xFC, 6.0), ClockEvent::Stop);
        assert_eq!(c.message(0xFB, 6.0), ClockEvent::Continue);
        assert_eq!(c.message(0xF8, 6.0), ClockEvent::None);
        assert_eq!(
            c.message(0xF8, 6.0),
            ClockEvent::Step,
            "phase kept across stop/continue"
        );
        c.message(0xFA, 6.0);
        assert_eq!(c.message(0xF8, 6.0), ClockEvent::Downbeat);
    }

    #[test]
    fn period_and_timeout() {
        let mut c = MidiClock::new();
        assert_eq!(c.tick_period(), 0.0);
        assert!(!c.active(1000));
        for _ in 0..8 {
            c.tick(6.0);
            c.elapse(1000); // 120 BPM at 48 kHz is 1000 samples per tick
        }
        assert!((c.tick_period() - 1000.0).abs() < 1e-3);
        assert!(c.active(1000));
        c.elapse(5000);
        assert!(!c.active(2000));
    }
}
