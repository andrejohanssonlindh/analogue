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

use crate::fastmath;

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

/// Saturation scale of each section's input (P5.2), in the normalised signal units of the
/// voice (nominal oscillator peak 1.0). Provisional (D-020).
pub const STAGE_SAT: f32 = 1.2;
/// Saturation scale of the resonance feedback OTA (P5.2). Provisional (D-020).
pub const FB_SAT: f32 = 0.8;
/// Newton-Raphson iteration cap and tolerance (P5.2).
pub const NR_MAX_ITER: u32 = 16;
pub const NR_TOL: f32 = 1.0e-6;

/// Nonlinear four-pole ladder (P5.2): each section integrates a saturated difference,
/// dy_i/dt = wc * S tanh((in_i - y_i) / S), and the resonance feedback is saturated,
/// in_1 = x - k * F tanh(y_4 / F). Small signals reduce exactly to [`Ladder4`].
/// Discretised with the trapezoidal rule (cutoff prewarped, as the linear core) and
/// solved per sample by Newton-Raphson, warm-started from the previous sample. The
/// Jacobian is lower-bidiagonal plus the feedback corner, so each iteration is one scalar
/// solve and a substitution.
#[derive(Clone, Debug)]
pub struct NlLadder4 {
    /// Trapezoidal states: y_i = s_i + g f_i at the solution.
    s: [f32; 4],
    y: [f32; 4],
    g: f32,
    k: f32,
    stage_sat: f32,
    fb_sat: f32,
    tol: f32,
    max_iter: u32,
    last_iters: u32,
    last_residual: f32,
}

impl Default for NlLadder4 {
    fn default() -> Self {
        Self {
            s: [0.0; 4],
            y: [0.0; 4],
            g: 0.0,
            k: 0.0,
            stage_sat: STAGE_SAT,
            fb_sat: FB_SAT,
            tol: NR_TOL,
            max_iter: NR_MAX_ITER,
            last_iters: 0,
            last_residual: 0.0,
        }
    }
}

impl NlLadder4 {
    pub fn new() -> Self {
        Self::default()
    }

    /// As [`Ladder4::set`].
    #[inline]
    pub fn set(&mut self, fc_hz: f32, fs: f32, k: f32) {
        let ratio = (fc_hz / fs).clamp(1.0e-7, MAX_FC_RATIO);
        self.g = libm::tanf(PI * ratio);
        self.k = k.max(0.0);
    }

    /// Saturation scales (for tests and tolerance models).
    pub fn set_saturation(&mut self, stage: f32, fb: f32) {
        self.stage_sat = stage.max(1.0e-3);
        self.fb_sat = fb.max(1.0e-3);
    }

    pub fn reset(&mut self) {
        self.s = [0.0; 4];
        self.y = [0.0; 4];
    }

    /// Solver tolerance (relative, see `process`) and iteration cap; the defaults are
    /// `NR_TOL` and `NR_MAX_ITER`. The P5.4 reference uses a tighter setting.
    pub fn set_solver(&mut self, tol: f32, max_iter: u32) {
        self.tol = tol.max(0.0);
        self.max_iter = max_iter.max(1);
    }

    /// Iterations used by the last sample, and its final max |residual| relative to
    /// 1 + the largest signal magnitude.
    pub fn last_solve(&self) -> (u32, f32) {
        (self.last_iters, self.last_residual)
    }

    /// Section outputs after the last sample.
    pub fn outputs(&self) -> [f32; 4] {
        self.y
    }

    /// One sample in, one sample out (fourth section).
    #[inline]
    pub fn process(&mut self, x: f32) -> f32 {
        let (g, k, ss, fs) = (self.g, self.k, self.stage_sat, self.fb_sat);
        let sat = |a: f32, scale: f32| scale * fastmath::tanh(a / scale);
        let mut y = self.y;
        let mut iters = 0;
        let mut res_max;
        loop {
            // Section inputs and their slopes.
            let fb_t = fastmath::tanh(y[3] / fs);
            let fb = fs * fb_t;
            let fb_d = 1.0 - fb_t * fb_t;
            let a = [x - k * fb - y[0], y[0] - y[1], y[1] - y[2], y[2] - y[3]];
            let mut f = [0.0f32; 4];
            let mut d = [0.0f32; 4];
            for i in 0..4 {
                let t = fastmath::tanh(a[i] / ss);
                f[i] = ss * t;
                d[i] = 1.0 - t * t;
            }
            let r = [
                y[0] - self.s[0] - g * f[0],
                y[1] - self.s[1] - g * f[1],
                y[2] - self.s[2] - g * f[2],
                y[3] - self.s[3] - g * f[3],
            ];
            // Relative tolerance: f32 resolves about 1e-7 of the largest value in play.
            let scale = 1.0 + x.abs() + y.iter().fold(0.0f32, |m, v| m.max(v.abs()));
            res_max = r.iter().fold(0.0f32, |m, v| m.max(v.abs())) / scale;
            if res_max <= self.tol || iters >= self.max_iter {
                break;
            }
            // J: diag j_i = 1 + g d_i; sub-diagonal -g d_i; corner J[0][3] = g d_0 k fb_d.
            let jd = [
                1.0 + g * d[0],
                1.0 + g * d[1],
                1.0 + g * d[2],
                1.0 + g * d[3],
            ];
            let c = g * d[0] * k * fb_d;
            // Express each delta as p + q * delta_3, then close the loop on delta_3.
            let (mut p, mut q) = ((-r[0]) / jd[0], -c / jd[0]);
            let mut pq = [(p, q); 4];
            for i in 1..4 {
                let l = g * d[i];
                p = (-r[i] + l * p) / jd[i];
                q = l * q / jd[i];
                pq[i] = (p, q);
            }
            let d3 = pq[3].0 / (1.0 - pq[3].1);
            for i in 0..4 {
                y[i] += pq[i].0 + pq[i].1 * d3;
            }
            iters += 1;
        }
        // Trapezoidal state update: s' = y + g f(y).
        let fb = sat(y[3], fs);
        let a = [x - k * fb - y[0], y[0] - y[1], y[1] - y[2], y[2] - y[3]];
        for i in 0..4 {
            self.s[i] = y[i] + g * sat(a[i], ss);
        }
        self.y = y;
        self.last_iters = iters;
        self.last_residual = res_max;
        y[3]
    }
}

/// tanh(a/S) / (a/S): the secant gain of a saturator at `a` (1 at a = 0).
#[inline]
fn secant_gain(a: f32, scale: f32) -> f32 {
    let z = a / scale;
    if z.abs() < 1.0e-4 {
        1.0 - z * z / 3.0
    } else {
        fastmath::tanh(z) / z
    }
}

/// Linearised nonlinear ladder (P5.3, Mystran-style): the same model as [`NlLadder4`],
/// but each saturator is replaced by its secant gain tanh(a/S)/(a/S) evaluated at the
/// previous sample's operating point, so every sample is one linear zero-delay solve in
/// closed form (no iteration). Cheaper; less accurate when the operating point moves fast.
#[derive(Clone, Debug)]
pub struct LinNlLadder4 {
    s: [f32; 4],
    /// Previous sample's section-input differences and last output (operating point).
    a: [f32; 4],
    y4: f32,
    g: f32,
    k: f32,
    stage_sat: f32,
    fb_sat: f32,
}

impl Default for LinNlLadder4 {
    fn default() -> Self {
        Self {
            s: [0.0; 4],
            a: [0.0; 4],
            y4: 0.0,
            g: 0.0,
            k: 0.0,
            stage_sat: STAGE_SAT,
            fb_sat: FB_SAT,
        }
    }
}

impl LinNlLadder4 {
    pub fn new() -> Self {
        Self::default()
    }

    /// As [`Ladder4::set`].
    #[inline]
    pub fn set(&mut self, fc_hz: f32, fs: f32, k: f32) {
        let ratio = (fc_hz / fs).clamp(1.0e-7, MAX_FC_RATIO);
        self.g = libm::tanf(PI * ratio);
        self.k = k.max(0.0);
    }

    pub fn set_saturation(&mut self, stage: f32, fb: f32) {
        self.stage_sat = stage.max(1.0e-3);
        self.fb_sat = fb.max(1.0e-3);
    }

    pub fn reset(&mut self) {
        self.s = [0.0; 4];
        self.a = [0.0; 4];
        self.y4 = 0.0;
    }

    #[inline]
    pub fn process(&mut self, x: f32) -> f32 {
        let g = self.g;
        // Section i: y = s + g t (in - y)  ->  y = G in + H s, G = g t / (1 + g t),
        // H = 1 / (1 + g t). Cascade: y4 = A in_1 + B.
        let mut gi = [0.0f32; 4];
        let mut hi = [0.0f32; 4];
        for i in 0..4 {
            let gt = g * secant_gain(self.a[i], self.stage_sat);
            hi[i] = 1.0 / (1.0 + gt);
            gi[i] = gt * hi[i];
        }
        let (mut aa, mut bb) = (1.0f32, 0.0f32);
        for i in 0..4 {
            aa *= gi[i];
            bb = gi[i] * bb + hi[i] * self.s[i];
        }
        let tf = secant_gain(self.y4, self.fb_sat);
        let y4 = (aa * x + bb) / (1.0 + self.k * tf * aa);
        let mut u = x - self.k * tf * y4;
        for i in 0..4 {
            let y = gi[i] * u + hi[i] * self.s[i];
            self.a[i] = u - y;
            self.s[i] = 2.0 * y - self.s[i];
            u = y;
        }
        self.y4 = u;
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

    #[test]
    fn small_signals_match_the_linear_ladder() {
        for (fc, k) in [(200.0, 0.0), (2000.0, 2.0), (8000.0, 3.5)] {
            let mut lin = Ladder4::new();
            let mut nl = NlLadder4::new();
            lin.set(fc, FS, k);
            nl.set(fc, FS, k);
            let mut err = 0.0f32;
            let mut peak = 0.0f32;
            for n in 0..20_000 {
                let x = 1.0e-3 * if n % 101 < 50 { 1.0 } else { -1.0 };
                let (a, b) = (lin.process(x), nl.process(x));
                err = err.max((a - b).abs());
                peak = peak.max(a.abs());
            }
            assert!(err < 1e-3 * peak, "fc {fc} k {k}: {err} vs {peak}");
        }
    }

    #[test]
    fn large_signals_saturate() {
        let mut nl = NlLadder4::new();
        nl.set(20_000.0, FS, 0.0);
        let mut peak = 0.0f32;
        for n in 0..20_000 {
            let x = 20.0 * if n % 200 < 100 { 1.0 } else { -1.0 };
            peak = peak.max(nl.process(x).abs());
        }
        // Still follows a slow square to its level, but slews: output bounded by input.
        assert!(peak <= 20.0 + 1e-3, "{peak}");
    }

    /// Seeded fuzz (P5.2): random cutoffs (fixed and audio-rate modulated), resonance up to
    /// and past self-oscillation, inputs from silence to 20x nominal. Every sample must be
    /// finite and bounded, and every Newton solve must converge within the cap.
    #[test]
    fn nr_solver_is_stable_and_converges_under_fuzz() {
        use crate::rng::Rng;
        let mut rng = Rng::new(0xf11e_5202);
        let (mut worst_iters, mut worst_res, mut total) = (0u32, 0.0f32, 0usize);
        let mut hist = [0usize; 17];
        for case in 0..400 {
            let fs = [44_100.0, 48_000.0, 96_000.0, 192_000.0][case % 4];
            let mut f = NlLadder4::new();
            let k = 5.0 * rng.next_f32();
            let amp = [0.0, 1.0e-3, 0.3, 1.0, 3.0, 20.0][(rng.next_u32() % 6) as usize];
            let lfc = 3.0 + 4.0 * rng.next_f32(); // ln Hz: 20 Hz .. 22 kHz
            let fm = rng.next_f32() < 0.3;
            let kind = rng.next_u32() % 4;
            let mut phase = 0.0f32;
            let df = (50.0 + 2000.0 * rng.next_f32()) / fs;
            for n in 0..4000 {
                let fc = libm::expf(
                    lfc + if fm {
                        2.0 * libm::sinf(n as f32 * 0.05)
                    } else {
                        0.0
                    },
                );
                f.set(fc, fs, k);
                phase += df;
                phase -= libm::floorf(phase);
                let x = amp
                    * match kind {
                        0 => rng.next_bipolar(),
                        1 => 2.0 * phase - 1.0,
                        2 => {
                            if phase < 0.5 {
                                1.0
                            } else {
                                -1.0
                            }
                        }
                        _ => {
                            if n == 7 {
                                1.0
                            } else {
                                0.0
                            }
                        }
                    };
                let y = f.process(x);
                assert!(y.is_finite() && y.abs() < 100.0, "case {case} n {n}: {y}");
                let (it, res) = f.last_solve();
                worst_iters = worst_iters.max(it);
                hist[it.min(16) as usize] += 1;
                worst_res = worst_res.max(res);
                total += 1;
            }
        }
        eprintln!(
            "fuzz iterations: worst {worst_iters}, histogram {hist:?}, worst residual {worst_res:e}"
        );
        // Every solve met the tolerance before the cap.
        assert!(worst_res <= NR_TOL, "unconverged: residual {worst_res}");
        assert!(worst_iters < NR_MAX_ITER, "hit the cap: {worst_iters}");
        assert!(total == 1_600_000);
    }

    #[test]
    fn linearised_matches_linear_for_small_signals() {
        let mut lin = Ladder4::new();
        let mut ln = LinNlLadder4::new();
        lin.set(3000.0, FS, 3.0);
        ln.set(3000.0, FS, 3.0);
        let mut err = 0.0f32;
        let mut peak = 0.0f32;
        for n in 0..20_000 {
            let x = 1.0e-3 * if n % 101 < 50 { 1.0 } else { -1.0 };
            let (a, b) = (lin.process(x), ln.process(x));
            err = err.max((a - b).abs());
            peak = peak.max(a.abs());
        }
        assert!(err < 1e-3 * peak, "{err} vs {peak}");
    }

    /// Seeded fuzz (P5.3), same cases as the NR fuzz: finite and bounded.
    #[test]
    fn linearised_solver_is_stable_under_fuzz() {
        use crate::rng::Rng;
        let mut rng = Rng::new(0xf11e_5202);
        for case in 0..400 {
            let fs = [44_100.0, 48_000.0, 96_000.0, 192_000.0][case % 4];
            let mut f = LinNlLadder4::new();
            let k = 5.0 * rng.next_f32();
            let amp = [0.0, 1.0e-3, 0.3, 1.0, 3.0, 20.0][(rng.next_u32() % 6) as usize];
            let lfc = 3.0 + 4.0 * rng.next_f32();
            let fm = rng.next_f32() < 0.3;
            let kind = rng.next_u32() % 4;
            let mut phase = 0.0f32;
            let df = (50.0 + 2000.0 * rng.next_f32()) / fs;
            for n in 0..4000 {
                let fc = libm::expf(
                    lfc + if fm {
                        2.0 * libm::sinf(n as f32 * 0.05)
                    } else {
                        0.0
                    },
                );
                f.set(fc, fs, k);
                phase += df;
                phase -= libm::floorf(phase);
                let x = amp
                    * match kind {
                        0 => rng.next_bipolar(),
                        1 => 2.0 * phase - 1.0,
                        2 => {
                            if phase < 0.5 {
                                1.0
                            } else {
                                -1.0
                            }
                        }
                        _ => {
                            if n == 7 {
                                1.0
                            } else {
                                0.0
                            }
                        }
                    };
                let y = f.process(x);
                assert!(y.is_finite() && y.abs() < 100.0, "case {case} n {n}: {y}");
            }
        }
    }
}
