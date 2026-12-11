//! Parameter smoothing: a per-sample one-pole lag toward the latest target, with an
//! optional "stepped" mode that first quantises the target to a stored resolution
//! (the rev3 digitises knob positions; the per-parameter level count comes from
//! `spec/controls.json`, not from this module).
//!
//! Targets usually arrive once per control block. A one-pole fed such steps has a
//! slope corner at every update, which the P3.1 click test hears as zipper. With
//! `set_ramp(n)` the one-pole's input instead moves linearly to each new target over
//! `n` samples (set it to the control block length), so the output slope is
//! continuous (DECISIONS.md D-003).

/// Uniform quantiser for stepped mode: `levels` evenly spaced values spanning
/// `[min, max]` inclusive.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Steps {
    pub min: f32,
    pub max: f32,
    pub levels: u32,
}

impl Steps {
    /// Nearest level to `v`; values outside `[min, max]` clamp to the end levels.
    /// With fewer than 2 levels or an empty range, returns `v` clamped to the range.
    pub fn quantise(&self, v: f32) -> f32 {
        let (lo, hi) = if self.min <= self.max {
            (self.min, self.max)
        } else {
            (self.max, self.min)
        };
        let v = v.clamp(lo, hi);
        let span = self.max - self.min;
        if self.levels < 2 || span == 0.0 {
            return v;
        }
        let n = (self.levels - 1) as f32;
        let x = ((v - self.min) / span).clamp(0.0, 1.0);
        self.min + libm::roundf(x * n) / n * span
    }
}

/// One-pole parameter smoother: `y += c * (target - y)` once per sample, with
/// `c = 1 - exp(-1 / (time * sample_rate))`, so `y` covers 1 - 1/e of a step in
/// `time` seconds. A time of 0 follows the target immediately. Once within a tiny
/// distance of the target it snaps to it exactly (no denormal tail).
#[derive(Clone, Debug)]
pub struct Smoother {
    y: f32,
    /// One-pole input: equals `target`, or ramps toward it.
    x: f32,
    x_step: f32,
    ramp_left: u32,
    ramp_len: u32,
    target: f32,
    raw_target: f32,
    coef: f32,
    steps: Option<Steps>,
}

/// Snap distance, relative to max(1, |target|).
const SNAP: f32 = 1e-7;

impl Smoother {
    /// A smoother resting at `initial` that follows targets immediately until
    /// `set_time` is called.
    pub fn new(initial: f32) -> Self {
        Self {
            y: initial,
            x: initial,
            x_step: 0.0,
            ramp_left: 0,
            ramp_len: 0,
            target: initial,
            raw_target: initial,
            coef: 1.0,
            steps: None,
        }
    }

    /// Ramp length in samples for the one-pole's input on each new target (0: step).
    pub fn set_ramp(&mut self, samples: u32) {
        self.ramp_len = samples;
    }

    /// Sets the time constant in seconds (0 or less: no smoothing).
    pub fn set_time(&mut self, sample_rate: f32, time_s: f32) {
        let n = time_s * sample_rate;
        self.coef = if n > 0.0 && n.is_finite() {
            1.0 - libm::expf(-1.0 / n)
        } else {
            1.0
        };
    }

    /// Enables (Some) or disables (None) stepped mode; the current target is
    /// re-quantised from the last unquantised value.
    pub fn set_steps(&mut self, steps: Option<Steps>) {
        self.steps = steps;
        self.retarget(self.quantised(self.raw_target));
    }

    /// New target. Non-finite values are ignored (the previous target stays).
    pub fn set_target(&mut self, v: f32) {
        if v.is_finite() {
            self.raw_target = v;
            self.retarget(self.quantised(v));
        }
    }

    fn retarget(&mut self, target: f32) {
        if target == self.target {
            return;
        }
        self.target = target;
        if self.ramp_len > 0 {
            self.x_step = (target - self.x) / self.ramp_len as f32;
            self.ramp_left = self.ramp_len;
        } else {
            self.x = target;
            self.ramp_left = 0;
        }
    }

    /// Jumps to `v` (quantised in stepped mode) with no smoothing, e.g. on patch load.
    pub fn reset(&mut self, v: f32) {
        if v.is_finite() {
            self.raw_target = v;
            self.target = self.quantised(v);
            self.x = self.target;
            self.y = self.target;
            self.ramp_left = 0;
        }
    }

    fn quantised(&self, v: f32) -> f32 {
        match self.steps {
            Some(s) => s.quantise(v),
            None => v,
        }
    }

    /// Advances one sample and returns the smoothed value.
    #[inline]
    pub fn next_value(&mut self) -> f32 {
        if self.ramp_left > 0 {
            self.ramp_left -= 1;
            self.x = if self.ramp_left == 0 {
                self.target
            } else {
                self.x + self.x_step
            };
        }
        let d = self.x - self.y;
        let next = self.y + self.coef * d;
        // Once the ramp is done, snap when close, or when f32 rounding stops the step
        // making progress (coef * d below half an ulp of y), which would otherwise
        // stall short of the target forever.
        let stalled = next == self.y || libm::fabsf(d) <= SNAP * libm::fabsf(self.x).max(1.0);
        self.y = if self.ramp_left == 0 && stalled {
            self.x
        } else {
            next
        };
        self.y
    }

    /// Fills `out` with successive smoothed values.
    pub fn fill(&mut self, out: &mut [f32]) {
        for o in out {
            *o = self.next_value();
        }
    }

    /// At its target with no ramp left: `next_value` returns the target unchanged.
    #[inline]
    pub fn settled(&self) -> bool {
        self.ramp_left == 0 && self.y == self.x && self.x == self.target
    }

    pub fn value(&self) -> f32 {
        self.y
    }

    pub fn target(&self) -> f32 {
        self.target
    }

    pub fn is_settled(&self) -> bool {
        self.y == self.target
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SR: f32 = 48_000.0;

    #[test]
    fn zero_time_follows_immediately() {
        let mut s = Smoother::new(0.0);
        s.set_target(0.7);
        assert_eq!(s.next_value(), 0.7);
    }

    #[test]
    fn covers_one_minus_1_over_e_in_one_time_constant() {
        for &time in &[0.001f32, 0.005, 0.05] {
            let mut s = Smoother::new(0.0);
            s.set_time(SR, time);
            s.set_target(1.0);
            let n = libm::roundf(time * SR) as usize;
            let mut v = 0.0;
            for _ in 0..n {
                v = s.next_value();
            }
            let expected = 1.0 - libm::expf(-1.0);
            assert!(
                (v - expected).abs() < 2e-3,
                "time {time}: {v} vs {expected}"
            );
        }
    }

    #[test]
    fn approaches_monotonically_without_overshoot_and_settles_exactly() {
        let mut s = Smoother::new(1.0);
        s.set_time(SR, 0.01);
        s.set_target(-0.25);
        let mut prev = s.value();
        let mut settled_at = None;
        for i in 0..SR as usize {
            let v = s.next_value();
            assert!(v <= prev && v >= -0.25, "sample {i}: {v} after {prev}");
            prev = v;
            if settled_at.is_none() && s.is_settled() {
                settled_at = Some(i);
            }
        }
        // Snaps after about ln(1.25 / 1e-7) = 16.3 time constants (0.163 s).
        let at = settled_at.expect("never settled");
        assert!(at < (0.2 * SR) as usize, "settled at {at}");
        assert_eq!(s.value(), -0.25);
    }

    #[test]
    fn tiny_values_settle_without_denormals() {
        let mut s = Smoother::new(1e-3);
        s.set_time(SR, 0.05);
        s.set_target(0.0);
        for _ in 0..SR as usize {
            let v = s.next_value();
            assert!(v == 0.0 || v.is_normal(), "denormal {v:e}");
        }
        assert_eq!(s.value(), 0.0);
    }

    #[test]
    fn non_finite_targets_are_ignored() {
        let mut s = Smoother::new(0.5);
        s.set_target(f32::NAN);
        s.set_target(f32::INFINITY);
        s.reset(f32::NEG_INFINITY);
        assert_eq!(s.target(), 0.5);
        assert_eq!(s.next_value(), 0.5);
    }

    #[test]
    fn steps_quantise_to_nearest_level_and_clamp() {
        let q = Steps {
            min: 0.0,
            max: 1.0,
            levels: 128,
        };
        assert_eq!(q.quantise(0.5), 64.0 / 127.0);
        assert_eq!(q.quantise(0.0), 0.0);
        assert_eq!(q.quantise(1.0), 1.0);
        assert_eq!(q.quantise(-3.0), 0.0);
        assert_eq!(q.quantise(7.0), 1.0);
        let bipolar = Steps {
            min: -5.0,
            max: 5.0,
            levels: 11,
        };
        assert_eq!(bipolar.quantise(1.4), 1.0);
        assert_eq!(bipolar.quantise(-2.6), -3.0);
        // Degenerate: no quantisation, only clamping.
        assert_eq!(
            Steps {
                min: 0.0,
                max: 1.0,
                levels: 1
            }
            .quantise(0.3),
            0.3
        );
        assert_eq!(
            Steps {
                min: 0.0,
                max: 1.0,
                levels: 0
            }
            .quantise(1.3),
            1.0
        );
    }

    #[test]
    fn every_input_maps_to_a_level() {
        let q = Steps {
            min: 0.0,
            max: 1.0,
            levels: 16,
        };
        for i in 0..=1000 {
            let v = q.quantise(i as f32 / 1000.0);
            let k = v * 15.0;
            assert!((k - libm::roundf(k)).abs() < 1e-5, "{v} is not a level");
        }
    }

    #[test]
    fn stepped_mode_quantises_target_and_can_be_switched() {
        let mut s = Smoother::new(0.0);
        s.set_steps(Some(Steps {
            min: 0.0,
            max: 1.0,
            levels: 5,
        }));
        s.set_target(0.3);
        assert_eq!(s.target(), 0.25);
        s.set_steps(None);
        assert_eq!(s.target(), 0.3);
        s.reset(0.6);
        assert_eq!(s.value(), 0.6);
        s.set_steps(Some(Steps {
            min: 0.0,
            max: 1.0,
            levels: 5,
        }));
        assert_eq!(s.target(), 0.5);
    }

    #[test]
    fn ramp_reaches_target_and_has_no_slope_jump() {
        // Without smoothing, the output is the ramp itself.
        let mut s = Smoother::new(0.0);
        s.set_ramp(4);
        s.set_target(1.0);
        let v: [f32; 5] = core::array::from_fn(|_| s.next_value());
        assert_eq!(v, [0.25, 0.5, 0.75, 1.0, 1.0]);
        // With smoothing: the first output step is tiny (no slope corner), and the
        // output still settles exactly on the target.
        let mut s = Smoother::new(0.0);
        s.set_time(SR, 0.005);
        s.set_ramp(128);
        s.set_target(1.0);
        let first = s.next_value();
        let plain = 1.0 - libm::expf(-1.0 / (0.005 * SR));
        assert!(first < plain / 50.0, "{first} vs step response {plain}");
        for _ in 0..SR as usize {
            s.next_value();
        }
        assert!(s.is_settled());
        assert_eq!(s.value(), 1.0);
    }

    #[test]
    fn retarget_mid_ramp_continues_from_current_input() {
        let mut s = Smoother::new(0.0);
        s.set_ramp(4);
        s.set_target(1.0);
        s.next_value();
        s.next_value(); // input at 0.5
        s.set_target(0.0);
        assert_eq!(s.next_value(), 0.375);
    }

    #[test]
    fn fill_matches_repeated_next_value() {
        let mut a = Smoother::new(0.0);
        a.set_time(SR, 0.002);
        a.set_target(1.0);
        let mut b = a.clone();
        let mut buf = [0.0f32; 128];
        a.fill(&mut buf);
        for (i, &v) in buf.iter().enumerate() {
            assert_eq!(v, b.next_value(), "sample {i}");
        }
    }
}
