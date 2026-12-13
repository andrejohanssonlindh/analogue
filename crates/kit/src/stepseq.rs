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
//! Timing extensions (`tick_with`, S3.2): swing, ratchets, gate-offs and ties.
//! - Swing warps time. Pairs of swing intervals (an interval in steps, independent of
//!   the step) stay on the clock. The on-beat takes `share` of the pair, the off-beat the
//!   rest, and a step that crosses a boundary finishes at the other rate.
//! - Each step has a [`Shape`]: ratchet 1–4 divides it into sub-notes; each sub-note
//!   ends after `gate` of its sub-step; a tie holds the last sub-note into the next step.
//! - Events go to a [`Host`] in time order. `begin` asks for a step's shape when its
//!   time comes; a step of zero length (a full swing collapses half the pair) is begun
//!   but never sounded.
//! - The plain `tick` ignores all of this.
//!
//! Fixed-size state only: no allocation.

/// A step that starts: its index and when, as a fraction of the current sample interval
/// (0 = at the previous sample, 1 = at this one).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hit {
    pub step: usize,
    pub at: f32,
}

/// How a step plays: ratchet sub-notes, each one's gate as a fraction of its sub-step
/// (0..=1), and whether the last one is tied into the next step (no gate-off).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shape {
    pub ratchet: u8,
    pub gate: f32,
    pub tie: bool,
}

impl Shape {
    /// One note held for the whole step: no events inside the step.
    pub const TIED: Shape = Shape {
        ratchet: 1,
        gate: 1.0,
        tie: true,
    };
}

/// What `tick_with` reports, with its time as a fraction of the sample interval.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Event {
    /// A step starts (its first sub-note).
    Step { step: usize, at: f32 },
    /// Sub-note `k` (1..ratchet) of the current step starts.
    Sub { k: u8, at: f32 },
    /// The sounding sub-note ends.
    Off { at: f32 },
}

/// The engine side of `tick_with`.
pub trait Host {
    /// Step `step` is due: return its shape. Called in time order, before the step's
    /// events, and also for steps of zero length, which then report no events.
    fn begin(&mut self, step: usize) -> Shape;
    /// An event, in time order.
    fn event(&mut self, e: Event);
}

/// Events inside one step, by phase: offs and sub-hits (at most 7 for ratchet 4).
#[derive(Clone, Copy, Debug)]
struct Inner {
    at: [f64; 7],
    off: [bool; 7],
    k: [u8; 7],
    n: usize,
}

impl Inner {
    fn of(shape: Shape) -> Self {
        let mut s = Inner {
            at: [0.0; 7],
            off: [false; 7],
            k: [0; 7],
            n: 0,
        };
        let r = shape.ratchet.clamp(1, 4);
        let g = f64::from(shape.gate).clamp(0.0, 1.0);
        let rf = f64::from(r);
        for k in 0..r {
            if !(shape.tie && k + 1 == r) {
                s.push(true, 0, (f64::from(k) + g) / rf);
            }
            if k + 1 < r {
                s.push(false, k + 1, f64::from(k + 1) / rf);
            }
        }
        s
    }

    fn push(&mut self, off: bool, k: u8, at: f64) {
        self.at[self.n] = at;
        self.off[self.n] = off;
        self.k[self.n] = k;
        self.n += 1;
    }
}

/// Events of one `tick_with` call held until time moves on, so a step of zero length
/// can be dropped with its events.
struct Queue {
    ev: [Event; 16],
    n: usize,
    /// Real offset (in steps) of the held events.
    t: f64,
    /// Index of the held step's `Step` event, while no time has passed since it.
    mark: Option<usize>,
    dt: f64,
}

const EPS: f64 = 1e-9;

impl Queue {
    fn new(dt: f64) -> Self {
        Self {
            ev: [Event::Off { at: 0.0 }; 16],
            n: 0,
            t: 0.0,
            mark: None,
            dt,
        }
    }

    fn at(&self, t: f64) -> f32 {
        ((t / self.dt) as f32).clamp(0.0, 1.0)
    }

    /// Reports what is held once time has moved past it.
    fn settle(&mut self, t: f64, host: &mut impl Host) {
        if self.n > 0 && t > self.t + EPS {
            self.flush(host);
        }
    }

    fn flush(&mut self, host: &mut impl Host) {
        for e in &self.ev[..self.n] {
            host.event(*e);
        }
        self.n = 0;
        self.mark = None;
    }

    fn push(&mut self, e: Event, t: f64, host: &mut impl Host) {
        self.settle(t, host);
        if self.n == self.ev.len() {
            self.flush(host);
        }
        self.ev[self.n] = e;
        self.n += 1;
        self.t = t;
    }

    /// A step starts at `t`: the held step, if no time has passed since it, had zero
    /// length and is dropped with its events.
    fn step(&mut self, step: usize, t: f64, host: &mut impl Host) {
        self.settle(t, host);
        if let Some(m) = self.mark {
            self.n = m;
        }
        let at = self.at(t);
        self.push(Event::Step { step, at }, t, host);
        self.mark = Some(self.n - 1);
    }
}

/// An `N`-step sequencer.
#[derive(Clone, Debug)]
pub struct StepSeq<const N: usize> {
    fs: f64,
    step: usize,
    phase: f64,
    running: bool,
    /// Swing: the on-beat's share of a pair (0.5 = none) and the interval in steps.
    share: f64,
    interval: f64,
    /// Position in the swing pair: the half (0 on-beat, 1 off-beat) and the straight
    /// time into it, in steps.
    half: u8,
    half_pos: f64,
    /// The current step's events and the next one due.
    inner: Inner,
    next: usize,
    /// `tick_with` stops at the end of the current step instead of starting the next.
    wait: bool,
}

impl<const N: usize> StepSeq<N> {
    /// Stopped on the first step.
    pub fn new(sample_rate: f64) -> Self {
        Self {
            fs: sample_rate,
            step: 0,
            phase: 0.0,
            running: false,
            share: 0.5,
            interval: 1.0,
            half: 0,
            half_pos: 0.0,
            inner: Inner::of(Shape::TIED),
            next: 0,
            wait: false,
        }
    }

    /// With `wait`, `tick_with` plays the current step's events and then stays at its
    /// end: no next step until a start (an instrument that picks steps itself).
    pub fn set_wait(&mut self, wait: bool) {
        self.wait = wait;
    }

    /// Swing for `tick_with`: the on-beat's share of a pair of swing intervals (0..=1,
    /// 0.5 = straight) and the swing interval in steps (> 0).
    pub fn set_swing(&mut self, share: f64, interval_steps: f64) {
        if share.is_finite() {
            self.share = share.clamp(0.0, 1.0);
        }
        if interval_steps.is_finite() && interval_steps > 1e-6 {
            self.interval = interval_steps;
        }
    }

    /// The current step's shape, for a step started outside `tick_with` (a start, an
    /// advance, a trigger). Events already past in the step are not reported again.
    pub fn set_shape(&mut self, shape: Shape) {
        self.inner = Inner::of(shape);
        self.next = self.inner.at[..self.inner.n]
            .iter()
            .take_while(|a| **a <= self.phase)
            .count();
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
            self.half = 0;
            self.half_pos = 0.0;
            self.next = 0;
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
        self.half = 0;
        self.half_pos = 0.0;
        self.next = 0;
    }

    /// One sample of the internal clock at `rate_hz` steps per second with swing, ratchets
    /// and gates: the events of this sample interval go to `host` in time order. Nothing
    /// while stopped; rates are limited to `fs` (one step per sample, so a follower can
    /// catch up a whole clock tick at once).
    pub fn tick_with(&mut self, rate_hz: f64, host: &mut impl Host) {
        if !self.running {
            return;
        }
        let dt = rate_hz / self.fs;
        if dt.is_nan() || dt <= 0.0 {
            return;
        }
        let dt = dt.min(1.0);
        let mut q = Queue::new(dt);
        let i = self.interval;
        let mut rem = dt; // real time left in this sample, in steps
        let mut t = 0.0; // real time used
        loop {
            let share = if self.half == 0 {
                self.share
            } else {
                1.0 - self.share
            };
            let c = 2.0 * share; // real time per straight time in this half
            let left = (i - self.half_pos).max(0.0);
            let need = left * c;
            if need <= rem + EPS {
                // The half ends in this sample (at once if it has no length).
                self.walk(left, t, c, &mut q, host);
                t += need;
                rem = (rem - need).max(0.0);
                self.half ^= 1;
                self.half_pos = 0.0;
            } else {
                let adv = rem / c;
                self.walk(adv, t, c, &mut q, host);
                self.half_pos += adv;
                break;
            }
        }
        q.flush(host);
    }

    /// Moves `adv` of straight time on from real offset `t0` at `c` real per straight,
    /// reporting the events passed.
    fn walk(&mut self, adv: f64, t0: f64, c: f64, q: &mut Queue, host: &mut impl Host) {
        let mut base = self.phase;
        let mut end = base + adv;
        loop {
            let due = if self.next < self.inner.n {
                self.inner.at[self.next]
            } else {
                1.0
            };
            if due > end + EPS || (self.wait && self.next >= self.inner.n) {
                break;
            }
            let t = t0 + (due - base).max(0.0) * c;
            if self.next < self.inner.n {
                let j = self.next;
                let at = q.at(t);
                let e = if self.inner.off[j] {
                    Event::Off { at }
                } else {
                    Event::Sub {
                        k: self.inner.k[j],
                        at,
                    }
                };
                q.push(e, t, host);
                self.next += 1;
            } else {
                base -= 1.0;
                end -= 1.0;
                q.settle(t, host);
                let step = self.advance();
                self.inner = Inner::of(host.begin(step));
                self.next = 0;
                q.step(step, t, host);
            }
        }
        self.phase = if self.wait {
            end.clamp(0.0, 1.0)
        } else {
            end.max(0.0)
        };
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
