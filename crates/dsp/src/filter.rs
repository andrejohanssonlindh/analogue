//! Voice filter: CEM3320 four-pole low-pass in the rev3 configuration (Phase 5).
//!
//! P5.1: the linear core. Four identical one-pole sections in cascade with global
//! negative feedback `k` from the last output to the input (SPEC §4.1, §4.3), discretised
//! with the topology-preserving transform (trapezoidal integrators, zero-delay feedback
//! solved in closed form). Analog prototype: H(s) = 1 / ((1 + s/wc)^4 + k); DC gain
//! 1 / (1 + k); self-oscillation at k = 4.
//!
//! Each section: v = (x - s) G, y = v + s, s' = y + v with G = g / (1 + g),
//! g = tan(pi fc / fs) (cutoff prewarped). A section's output is y = G x + (1 - G) s, so
//! the cascade output is y4 = G^4 u + S with S from the states, and the loop
//! u = x - k y4 gives y4 = (G^4 x + S) / (1 + k G^4) without iteration.

use core::f32::consts::PI;

/// Highest cutoff as a fraction of the sample rate (keeps tan() finite and the
/// trapezoidal map well-conditioned).
pub const MAX_FC_RATIO: f32 = 0.45;

/// Linear four-pole ladder with zero-delay global feedback.
#[derive(Clone, Debug, Default)]
pub struct Ladder4 {
    s: [f32; 4],
    big_g: f32,
    k: f32,
}

impl Ladder4 {
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets the cutoff (Hz, at sample rate `fs`) and the feedback amount `k` (0..4).
    #[inline]
    pub fn set(&mut self, fc_hz: f32, fs: f32, k: f32) {
        let ratio = (fc_hz / fs).clamp(1.0e-7, MAX_FC_RATIO);
        let g = libm::tanf(PI * ratio);
        self.big_g = g / (1.0 + g);
        self.k = k.max(0.0);
    }

    pub fn reset(&mut self) {
        self.s = [0.0; 4];
    }

    /// One sample in, one sample out.
    #[inline]
    pub fn process(&mut self, x: f32) -> f32 {
        let gg = self.big_g;
        let h = 1.0 - gg;
        let [s1, s2, s3, s4] = self.s;
        let big_s = gg * gg * gg * h * s1 + gg * gg * h * s2 + gg * h * s3 + h * s4;
        let g4 = gg * gg * gg * gg;
        let y4 = (g4 * x + big_s) / (1.0 + self.k * g4);
        let mut u = x - self.k * y4;
        for s in self.s.iter_mut() {
            let v = (u - *s) * gg;
            let y = v + *s;
            *s = y + v;
            u = y;
        }
        u
    }
}

/// Fixed correction for the trapezoidal frequency warp, applied after the ladder (P5.1,
/// D-019). The trapezoidal map makes a one-pole's stopband fall faster than the analog
/// one by r(f) = tan(pi f / fs) / (pi f / fs); a symmetric 3-tap FIR
/// [-c, 1 + 2c, -c] has gain 1 + 2c (1 - cos w) ~ 1 + 4c x^2 (x = pi f / fs), and
/// r^p ~ 1 + p x^2 / 3, so c = p / 12 restores r^p. `WARP_EQ_POWER` = 2 (two stages' worth)
/// balances the stopband against the passband near cutoff. Latency one sample, linear
/// phase, outside the feedback loop.
pub const WARP_EQ_POWER: f32 = 2.0;

#[derive(Clone, Debug, Default)]
pub struct WarpEq {
    x1: f32,
    x2: f32,
}

impl WarpEq {
    const C: f32 = WARP_EQ_POWER / 12.0;

    pub fn new() -> Self {
        Self::default()
    }

    #[inline]
    pub fn process(&mut self, x: f32) -> f32 {
        let y = (1.0 + 2.0 * Self::C) * self.x1 - Self::C * (x + self.x2);
        self.x2 = self.x1;
        self.x1 = x;
        y
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FS: f32 = 96_000.0;

    #[test]
    fn dc_gain_is_one_over_one_plus_k() {
        for k in [0.0, 1.0, 2.0, 3.0] {
            let mut f = Ladder4::new();
            f.set(1000.0, FS, k);
            let mut y = 0.0;
            for _ in 0..20_000 {
                y = f.process(1.0);
            }
            assert!((y - 1.0 / (1.0 + k)).abs() < 1e-4, "k {k}: {y}");
        }
    }

    #[test]
    fn closed_form_matches_the_loop_output() {
        // The solved y4 equals what the cascade actually produced.
        let mut f = Ladder4::new();
        f.set(3000.0, FS, 3.0);
        for n in 0..2000 {
            let x = libm::sinf(n as f32 * 0.37) + if n == 10 { 1.0 } else { 0.0 };
            let gg = f.big_g;
            let h = 1.0 - gg;
            let [s1, s2, s3, s4] = f.s;
            let big_s = gg * gg * gg * h * s1 + gg * gg * h * s2 + gg * h * s3 + h * s4;
            let g4 = gg * gg * gg * gg;
            let solved = (g4 * x + big_s) / (1.0 + f.k * g4);
            let y = f.process(x);
            assert!((y - solved).abs() < 1e-5);
        }
    }

    #[test]
    fn stays_bounded_below_self_oscillation() {
        let mut f = Ladder4::new();
        f.set(10_000.0, FS, 3.9);
        let mut peak = 0.0f32;
        for n in 0..200_000 {
            let x = if n % 97 < 48 { 1.0 } else { -1.0 };
            peak = peak.max(f.process(x).abs());
        }
        assert!(peak.is_finite() && peak < 20.0, "{peak}");
    }

    #[test]
    fn warp_eq_has_unit_dc_gain_and_lifts_the_top() {
        let mut e = WarpEq::new();
        let mut y = 0.0;
        for _ in 0..10 {
            y = e.process(1.0);
        }
        assert!((y - 1.0).abs() < 1e-6);
        // Alternating input (Nyquist): gain 1 + 4c.
        let mut e = WarpEq::new();
        let mut y = 0.0;
        for n in 0..10 {
            y = e.process(if n % 2 == 0 { 1.0 } else { -1.0 });
        }
        assert!((y.abs() - (1.0 + 4.0 * WARP_EQ_POWER / 12.0)).abs() < 1e-6);
    }
}
