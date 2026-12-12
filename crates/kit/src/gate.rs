//! Gate and trigger inputs, and trigger pulses (J1, D-065).
//!
//! [`Gate`] turns a voltage into edges with hysteresis: rising to `on_v` or above is a
//! rising edge, falling to `off_v` or below re-arms it. It also reports where between
//! two samples the threshold was crossed ([`Gate::edge_time`]), and can ignore rises
//! slower than a minimum slope ([`Gate::with_min_slope`], a clock input that a slow ramp
//! must not clock). [`Pulse`] is a fixed-length
//! trigger output whose length is set in seconds, so it is the same at any sample rate.

/// Edge detector with hysteresis for a gate or trigger input.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Gate {
    high: bool,
    on_v: f32,
    off_v: f32,
    /// The previous sample.
    prev: f32,
    /// Where the last edge crossed its threshold, 0 (the previous sample) to 1 (this one).
    at: f32,
    /// Smallest rise per sample that may make a rising edge; 0 = any.
    min_rise: f32,
}

/// Default thresholds: 2.5 V on, 1 V off (D-065).
impl Default for Gate {
    fn default() -> Self {
        Self::new(2.5, 1.0)
    }
}

impl Gate {
    /// A gate that rises at `on_v` and falls at `off_v` (`off_v` < `on_v`).
    pub const fn new(on_v: f32, off_v: f32) -> Self {
        Self {
            high: false,
            on_v,
            off_v,
            prev: 0.0,
            at: 1.0,
            min_rise: 0.0,
        }
    }

    /// Rising edges only when the input rises at least `v_per_s` volts a second (from the
    /// previous sample to this one) at sample rate `fs`; slower rises stay low.
    pub fn with_min_slope(mut self, v_per_s: f32, fs: f32) -> Self {
        self.min_rise = (v_per_s / fs).max(0.0);
        self
    }

    /// Feeds one sample; returns `Some(true)` on a rising edge, `Some(false)` on a fall.
    #[inline]
    pub fn edge(&mut self, v: f32) -> Option<bool> {
        let prev = self.prev;
        self.prev = v;
        if !self.high && v >= self.on_v && (self.min_rise == 0.0 || v - prev >= self.min_rise) {
            self.high = true;
            self.at = Self::cross(prev, v, self.on_v);
            Some(true)
        } else if self.high && v <= self.off_v {
            self.high = false;
            self.at = Self::cross(prev, v, self.off_v);
            Some(false)
        } else {
            None
        }
    }

    /// Where a straight line from `a` (at 0) to `b` (at 1) meets `t`, in 0..=1.
    #[inline]
    fn cross(a: f32, b: f32, t: f32) -> f32 {
        let d = b - a;
        if d == 0.0 {
            1.0
        } else {
            ((t - a) / d).clamp(0.0, 1.0)
        }
    }

    /// Where the last edge crossed its threshold, linearly between the previous sample
    /// (0.0) and the sample that reported it (1.0): its sub-sample time. A rise that
    /// starts above the threshold (a slow ramp ignored for its slope, then a fast step)
    /// counts from the previous sample (0.0).
    #[inline]
    pub fn edge_time(&self) -> f32 {
        self.at
    }

    /// Whether the gate is high.
    #[inline]
    pub fn is_high(&self) -> bool {
        self.high
    }

    /// Back to low (an unpatched input).
    pub fn reset(&mut self) {
        self.high = false;
        self.prev = 0.0;
        self.at = 1.0;
    }
}

/// A trigger pulse of fixed length. [`Pulse::fire`] starts it; [`Pulse::tick`] once per
/// sample says whether it is high. A pulse of `n` samples is high for `n - 1` ticks
/// after the one it was fired in counts down.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Pulse {
    left: u32,
    len: u32,
}

impl Pulse {
    /// A pulse of `len_s` seconds at sample rate `fs` (at least one sample).
    pub fn new(len_s: f32, fs: f32) -> Self {
        Self {
            left: 0,
            len: Self::samples(len_s, fs),
        }
    }

    /// Length in samples for `len_s` seconds at `fs` (rounded, at least 1).
    pub fn samples(len_s: f32, fs: f32) -> u32 {
        libm::roundf(len_s * fs).max(1.0) as u32
    }

    /// Starts (or restarts) the pulse.
    #[inline]
    pub fn fire(&mut self) {
        self.left = self.len;
    }

    /// One sample: counts down and returns whether the pulse is high.
    #[inline]
    pub fn tick(&mut self) -> bool {
        self.left = self.left.saturating_sub(1);
        self.left > 0
    }

    /// Whether the pulse is high (without counting down).
    #[inline]
    pub fn is_high(&self) -> bool {
        self.left > 0
    }

    /// Stops the pulse.
    pub fn clear(&mut self) {
        self.left = 0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn edge_time_is_sub_sample_on_a_ramp() {
        // 0.3 V a sample from 0: 2.5 V is crossed at sample 8.333, reported at 9.
        let mut g = Gate::default();
        let mut found = None;
        for n in 0..20 {
            if g.edge(0.3 * n as f32) == Some(true) {
                found = Some(n as f32 - 1.0 + g.edge_time());
            }
        }
        let t = found.unwrap();
        assert!((t - 2.5 / 0.3).abs() < 1e-3, "{t}");
        // Falling through 1 V from 3 V at −0.7 V a sample: at 2.857 samples after 3 V.
        let mut g = Gate::default();
        g.edge(3.0);
        let mut n = 0.0;
        let mut v = 3.0;
        loop {
            n += 1.0;
            v -= 0.7;
            if g.edge(v) == Some(false) {
                break;
            }
        }
        let t = n - 1.0 + g.edge_time();
        assert!((t - 2.0 / 0.7).abs() < 1e-3, "{t}");
    }

    #[test]
    fn a_slow_ramp_does_not_clock_with_a_minimum_slope() {
        let fs = 48_000.0;
        // 1 V/ms: a rise of 1/48 V a sample at least.
        let ramp = |rate_v_per_s: f32, g: &mut Gate| {
            (0..48_000)
                .map(|n| g.edge((rate_v_per_s / fs * n as f32).min(5.0)))
                .filter(|e| *e == Some(true))
                .count()
        };
        let mut g = Gate::default().with_min_slope(1000.0, fs);
        assert_eq!(ramp(500.0, &mut g), 0, "0.5 V/ms is too slow");
        let mut g = Gate::default().with_min_slope(1000.0, fs);
        assert_eq!(ramp(2000.0, &mut g), 1, "2 V/ms clocks");
        // A square edge always clocks; without a minimum slope the slow ramp does too.
        let mut g = Gate::default().with_min_slope(1000.0, fs);
        assert_eq!(g.edge(5.0), Some(true));
        let mut g = Gate::default();
        assert_eq!(ramp(500.0, &mut g), 1);
        // Slow to 3 V (ignored), then a step to 5 V: an edge at the step's start.
        let mut g = Gate::default().with_min_slope(1000.0, fs);
        let slow: Vec<_> = (0..=300).map(|n| g.edge(0.01 * n as f32)).collect();
        assert!(slow.iter().all(|e| e.is_none()));
        assert_eq!(g.edge(5.0), Some(true));
        assert_eq!(g.edge_time(), 0.0);
        g.reset();
        assert_eq!(g.edge_time(), 1.0);
    }

    #[test]
    fn edges_with_hysteresis() {
        let mut g = Gate::default();
        let seq = [0.0, 2.4, 2.5, 3.0, 1.1, 2.6, 1.0, 0.5, 2.5];
        let got: Vec<Option<bool>> = seq.iter().map(|&v| g.edge(v)).collect();
        assert_eq!(
            got,
            [
                None,
                None,
                Some(true),
                None,
                None,
                None,
                Some(false),
                None,
                Some(true)
            ]
        );
        assert!(g.is_high());
        g.reset();
        assert!(!g.is_high());
    }

    #[test]
    fn custom_thresholds() {
        let mut g = Gate::new(1.0, 0.4);
        assert_eq!(g.edge(0.9), None);
        assert_eq!(g.edge(1.0), Some(true));
        assert_eq!(g.edge(0.5), None);
        assert_eq!(g.edge(0.4), Some(false));
    }

    #[test]
    fn pulse_length_is_rate_independent() {
        for fs in [44_100.0_f32, 48_000.0, 96_000.0, 192_000.0] {
            let mut p = Pulse::new(0.001, fs);
            p.fire();
            let high = (0..10_000).filter(|_| p.tick()).count() as f32;
            // n samples long, n - 1 ticks high after the firing one counts down.
            let want = libm::roundf(0.001 * fs) - 1.0;
            assert_eq!(high, want, "{fs}");
            assert!((high + 1.0) / fs - 0.001 < 1.0 / fs);
        }
        let mut short = Pulse::new(0.0, 48_000.0);
        short.fire();
        assert!(
            !short.tick(),
            "a one-sample pulse is done after its first tick"
        );
    }
}
