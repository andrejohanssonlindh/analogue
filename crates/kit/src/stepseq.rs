//! Step sequencer: `N` steps on an internal clock or on external clock edges, with
//! run/stop, advance and trigger. The engine owns the step values (pitch, velocity, ...);
//! this part only says which step plays and when.
//!
//! Clock: a step phase in f64, advanced by `rate / fs` per sample. The rate may change
//! every sample (a tempo CV) without a jump in the grid. A step that starts inside a
//! sample interval is reported with its fractional time in that interval, so an engine
//! running its voice oversampled can fire the envelopes at the right sub-sample. That
//! keeps an audio-rate sequence (hundreds of steps per second) free of jitter.
//!
//! Transport:
//! - `set_running(true, trigger)` starts from the current step. The current step then
//!   lasts one full step from now. With `trigger` it also plays at once (a start button
//!   fires it; a start gate does not).
//! - `set_running(false, _)` stops and keeps the current step.
//! - `advance` moves to the next step and plays nothing.
//! - `trigger` names the current step to play and does not move.
//! - `clock` (an external edge) moves to the next step and plays it.
//!
//! Fixed-size state only: no allocation.

/// A step that starts: its index and when, as a fraction of the current sample interval
/// (0 = at the previous sample, 1 = at this one).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hit {
    pub step: usize,
    pub at: f32,
}

/// An `N`-step sequencer.
#[derive(Clone, Debug)]
pub struct StepSeq<const N: usize> {
    fs: f64,
    step: usize,
    phase: f64,
    running: bool,
}

impl<const N: usize> StepSeq<N> {
    /// Stopped on the first step.
    pub fn new(sample_rate: f64) -> Self {
        Self {
            fs: sample_rate,
            step: 0,
            phase: 0.0,
            running: false,
        }
    }

    pub fn step(&self) -> usize {
        self.step
    }

    pub fn running(&self) -> bool {
        self.running
    }

    /// Start or stop. Starting restarts the current step's time. Returns the step to
    /// play now: the current step when starting with `trigger_on_start`, else nothing.
    pub fn set_running(&mut self, on: bool, trigger_on_start: bool) -> Option<usize> {
        let starting = on && !self.running;
        self.running = on;
        if starting {
            self.phase = 0.0;
            if trigger_on_start {
                return Some(self.step);
            }
        }
        None
    }

    /// Next step, without playing it. The step clock keeps its phase.
    pub fn advance(&mut self) -> usize {
        self.step = (self.step + 1) % N;
        self.step
    }

    /// The step to play for a TRIGGER: the current one, unmoved.
    pub fn trigger(&self) -> usize {
        self.step
    }

    /// An external clock edge: the next step, to be played. Restarts the step's time,
    /// so a later switch back to the internal clock continues from here.
    pub fn clock(&mut self) -> usize {
        self.phase = 0.0;
        self.advance()
    }

    /// Back to the first step (time restarted), running or not.
    pub fn reset(&mut self) {
        self.step = 0;
        self.phase = 0.0;
    }

    /// One sample of the internal clock at `rate_hz` steps per second: the step that
    /// starts in this sample interval, if any. Nothing while stopped. At most one step
    /// per sample: rates are limited to `fs / 2`.
    #[inline]
    pub fn tick(&mut self, rate_hz: f64) -> Option<Hit> {
        if !self.running {
            return None;
        }
        let inc = rate_hz / self.fs;
        if inc.is_nan() || inc <= 0.0 {
            return None; // stopped clock, or not a number
        }
        let inc = inc.min(0.5);
        self.phase += inc;
        if self.phase < 1.0 {
            return None;
        }
        self.phase -= 1.0;
        // The boundary was crossed `phase / inc` of a sample before this sample.
        let at = (1.0 - self.phase / inc) as f32;
        Some(Hit {
            step: self.advance(),
            at: at.clamp(0.0, 1.0),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FS: f64 = 48_000.0;

    /// Times (in samples, with the fraction) of the first `n` steps after a start.
    fn grid(rate: f64, n: usize) -> Vec<(usize, f64)> {
        let mut s = StepSeq::<8>::new(FS);
        assert_eq!(s.set_running(true, true), Some(0));
        let mut out = Vec::new();
        let mut i = 0usize;
        while out.len() < n {
            i += 1;
            if let Some(h) = s.tick(rate) {
                out.push((h.step, i as f64 - 1.0 + f64::from(h.at)));
            }
        }
        out
    }

    #[test]
    fn steps_land_on_the_grid_at_120_bpm_and_at_700_hz() {
        // 120 BPM in sixteenths (8 steps/s) and quarters (2/s), and an audio-rate 700 Hz.
        for rate in [8.0, 2.0, 700.0] {
            let period = FS / rate;
            for (k, &(step, t)) in grid(rate, 2000).iter().enumerate() {
                let ideal = (k + 1) as f64 * period;
                assert_eq!(step, (k + 1) % 8);
                assert!(
                    (t.ceil() - ideal).abs() <= 1.0,
                    "rate {rate} step {k}: {t} vs {ideal}"
                );
                assert!(
                    (t - ideal).abs() < 1e-3,
                    "rate {rate} step {k}: sub-sample {t} vs {ideal}"
                );
            }
        }
    }

    #[test]
    fn start_button_plays_the_current_step_and_a_gate_does_not() {
        let mut s = StepSeq::<8>::new(FS);
        s.advance();
        s.advance();
        assert_eq!(s.set_running(true, true), Some(2));
        assert_eq!(s.set_running(true, true), None, "already running");
        assert_eq!(s.set_running(false, true), None);
        assert_eq!(s.step(), 2, "stop keeps the step");
        assert_eq!(s.set_running(true, false), None);
        // The current step lasts one full step from the start.
        let period = 4800;
        for i in 1..period {
            assert_eq!(s.tick(10.0), None, "early step at {i}");
        }
        assert_eq!(s.tick(10.0).map(|h| h.step), Some(3));
    }

    #[test]
    fn advance_trigger_and_clock() {
        let mut s = StepSeq::<8>::new(FS);
        assert_eq!(s.trigger(), 0);
        assert_eq!(s.trigger(), 0, "trigger does not move");
        assert_eq!(s.advance(), 1);
        for _ in 0..7 {
            s.advance();
        }
        assert_eq!(s.step(), 0, "wraps after 8");
        assert_eq!(s.clock(), 1);
        assert_eq!(s.tick(100.0), None, "stopped: the internal clock is idle");
        s.reset();
        assert_eq!(s.step(), 0);
    }

    #[test]
    fn rate_changes_keep_the_phase() {
        // Half a step at 10 Hz, then the rate doubles: the step ends a quarter period of
        // the old rate later, not a full new period.
        let mut s = StepSeq::<8>::new(FS);
        s.set_running(true, false);
        for _ in 0..2400 {
            assert!(s.tick(10.0).is_none());
        }
        let mut n = 0usize;
        let at = loop {
            n += 1;
            if let Some(h) = s.tick(20.0) {
                break f64::from(h.at);
            }
        };
        let t = n as f64 - 1.0 + at;
        assert!((t - 1200.0).abs() < 1e-6, "{t}");
    }

    #[test]
    fn extreme_rates_stay_bounded() {
        let mut s = StepSeq::<8>::new(FS);
        s.set_running(true, false);
        let mut hits = 0;
        for _ in 0..1000 {
            if let Some(h) = s.tick(1.0e9) {
                assert!((0.0..=1.0).contains(&h.at));
                hits += 1;
            }
        }
        assert!(hits <= 500, "at most one step per two samples: {hits}");
        for r in [0.0, -5.0, f64::NAN] {
            let mut s = StepSeq::<8>::new(FS);
            s.set_running(true, false);
            for _ in 0..1000 {
                assert!(s.tick(r).is_none(), "rate {r}");
            }
        }
    }
}
