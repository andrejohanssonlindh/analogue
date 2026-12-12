//! Gate and trigger inputs, and trigger pulses (J1; from Kettle, D-065).
//!
//! [`Gate`] turns a voltage into edges with hysteresis: rising to `on_v` or above is a
//! rising edge, falling to `off_v` or below re-arms it. [`Pulse`] is a fixed-length
//! trigger output whose length is set in seconds, so it is the same at any sample rate.

/// Edge detector with hysteresis for a gate or trigger input.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Gate {
    high: bool,
    on_v: f32,
    off_v: f32,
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
        }
    }

    /// Feeds one sample; returns `Some(true)` on a rising edge, `Some(false)` on a fall.
    #[inline]
    pub fn edge(&mut self, v: f32) -> Option<bool> {
        if !self.high && v >= self.on_v {
            self.high = true;
            Some(true)
        } else if self.high && v <= self.off_v {
            self.high = false;
            Some(false)
        } else {
            None
        }
    }

    /// Whether the gate is high.
    #[inline]
    pub fn is_high(&self) -> bool {
        self.high
    }

    /// Back to low (an unpatched input).
    pub fn reset(&mut self) {
        self.high = false;
    }
}

/// A trigger pulse of fixed length. [`Pulse::fire`] starts it; [`Pulse::tick`] once per
/// sample says whether it is high. A pulse of `n` samples is high for `n - 1` ticks
/// after the one it was fired in counts down (Kettle's trigger out, kept bit-identical).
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
