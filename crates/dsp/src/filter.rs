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
use crate::rng::WhiteNoise;

/// Highest cutoff as a fraction of the sample rate (keeps tan() finite and the
/// trapezoidal map well-conditioned).
pub const MAX_FC_RATIO: f32 = 0.45;

/// Cutoff knee of the nonlinear ladder, as a fraction of the internal rate (P5.6a, D-025):
/// the cutoff parameter r is mapped to r / (1 + (r / knee)^4)^(1/4), so it approaches the
/// knee smoothly instead of hitting a hard clamp. A hard clamp with the resonant peak near
/// Nyquist folds full-depth audio-rate cutoff FM into the audio band. Below 20 kHz at 4x
/// the cutoff is lowered by at most 6.3 cents (0.39 cent at 10 kHz).
pub const CUTOFF_KNEE_RATIO: f32 = 0.3;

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
/// voice (nominal oscillator peak 1.0). Set (before the asymmetry) so the self-oscillation
/// THD at RESONANCE 10 is the V3320 typical 0.5 % [S10 p4]; UNVERIFIED (D-020, D-022, D-023).
pub const STAGE_SAT: f32 = 7.0;
/// Section asymmetry `a` (P5.5a): each section's saturator is S t / (1 + a t) with
/// t = tanh(in / S), i.e. a tanh biased by atanh(a) and renormalised to unit slope at 0.
/// Limits +S/(1 + a) and -S/(1 - a): uneven, so even harmonics appear, as the V3320's
/// "predominantly second harmonic" distortion [S10 p4]; negative, as the section
/// buffers sink far less current than they source [S10 p6]. UNVERIFIED (D-023).
pub const STAGE_ASYM: f32 = -0.07;
/// Saturation scale of the resonance feedback OTA (P5.2). Provisional (D-020).
pub const FB_SAT: f32 = 0.8;
/// Self-oscillation threshold of the ladder: loop gain k = 4 (linear core and small-signal
/// nonlinear model alike).
pub const K_SELF_OSC: f32 = 4.0;
/// RESONANCE knob setting where self-oscillation begins, nominal: 8, inside the service
/// window 7 to 9.5 with voices within 1.5 marks of each other [S2 4-6] and near the
/// owner's manual's "about 7" [S3 2-7], leaving room for the per-voice spread
/// (`FilterTolerance`). Linear knob-to-k law; UNVERIFIED (D-022, D-026).
pub const RES_KNOB_SELF_OSC: f32 = 8.0;

/// Loop gain k for a RESONANCE knob setting 0-10 (D-022).
#[inline]
pub fn resonance_k(knob: f32) -> f32 {
    K_SELF_OSC * knob.clamp(0.0, 10.0) / RES_KNOB_SELF_OSC
}

/// Internal noise at the filter input, RMS in voice units, so self-oscillation starts from
/// silence: the V3320 output noise, -86 dB re the peak-to-peak maximum output [S10 p4],
/// with the maximum output taken as +-1 voice unit; UNVERIFIED (D-022).
pub const SELF_NOISE_RMS: f32 = 1.0e-4;

/// Filter CV of the service trim point: A3 held with CUTOFF CV 2.000 V and keyboard
/// tracking on gives 5.75 V, trimmed to 440 Hz (A4 to 880 Hz) [S2 4-14; SPEC 4.2].
pub const CAL_CV_V: f32 = 5.75;
/// Offset (cents) applied to the cutoff so the self-oscillation at RESONANCE 10 lands on
/// the control law, as the INIT FREQ / SCALE trim does on the hardware [S2 4-14].
/// Measured from this model at 4x (D-022; re-measured for the threshold at 8, D-026); the
/// scale trim is 1 (measured A3-A4 interval error below 0.01 cent).
pub const SELF_OSC_TRIM_CENTS: f32 = 25.19;

/// Cutoff parameter (Hz) for a total filter CV (volts, 1 V/oct), including the trim.
#[inline]
pub fn cutoff_hz(cv_v: f32) -> f32 {
    440.0 * libm::exp2f(cv_v - CAL_CV_V + SELF_OSC_TRIM_CENTS / 1200.0)
}

/// Tolerance-profile slots of the filter: [cutoff offset, cutoff scale, resonance scale].
pub const TOLERANCE_SLOTS: [usize; 3] = [10, 11, 12];
/// Per-voice spreads at slop 1, one sigma (P5.7, D-026), UNVERIFIED:
/// cutoff offset after the trim, cents;
pub const CUTOFF_OFFSET_SIGMA_CENTS: f32 = 10.0;
/// cutoff CV scale (1 V/oct error), relative;
pub const CUTOFF_SCALE_SIGMA: f32 = 0.003;
/// resonance loop-gain scale, relative: 0.39 knob mark at the threshold (8), so five
/// voices fall within 1.5 marks of each other 95 % of the time [S2 4-6].
pub const RES_SCALE_SIGMA: f32 = 0.39 / 8.0;

/// One voice's static filter tolerances (P5.7): seeded from its tolerance profile and
/// scaled by slop (0 = ideal, 1 = typical, 2 = worn). The trims (INIT FREQ and SCALE,
/// [S2 4-14]) leave an offset and a scale error about the trim point; the resonance
/// control path scales the loop gain.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FilterTolerance {
    pub offset_cents: f32,
    pub cv_scale: f32,
    pub res_scale: f32,
}

impl FilterTolerance {
    pub const IDEAL: Self = Self {
        offset_cents: 0.0,
        cv_scale: 1.0,
        res_scale: 1.0,
    };

    pub fn new(profile: &crate::rng::ToleranceProfile, slop: f32) -> Self {
        let [a, b, c] = TOLERANCE_SLOTS;
        Self {
            offset_cents: slop * profile.offset(a, CUTOFF_OFFSET_SIGMA_CENTS),
            cv_scale: 1.0 + slop * profile.offset(b, CUTOFF_SCALE_SIGMA),
            res_scale: (1.0 + slop * profile.offset(c, RES_SCALE_SIGMA)).max(0.0),
        }
    }

    /// Cutoff parameter (Hz) for a total filter CV, with this voice's errors.
    #[inline]
    pub fn cutoff_hz(&self, cv_v: f32) -> f32 {
        cutoff_hz(CAL_CV_V + (cv_v - CAL_CV_V) * self.cv_scale + self.offset_cents / 1200.0)
    }

    /// Loop gain for a RESONANCE knob setting, with this voice's error.
    #[inline]
    pub fn resonance_k(&self, knob: f32) -> f32 {
        resonance_k(knob) * self.res_scale
    }

    /// RESONANCE knob setting where this voice starts to self-oscillate.
    pub fn self_osc_knob(&self) -> f32 {
        RES_KNOB_SELF_OSC / self.res_scale
    }
}

/// Newton-Raphson iteration cap and tolerance (P5.2).
pub const NR_MAX_ITER: u32 = 16;
pub const NR_TOL: f32 = 1.0e-5;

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
    stage_asym: f32,
    fb_sat: f32,
    tol: f32,
    max_iter: u32,
    last_iters: u32,
    last_residual: f32,
    noise: WhiteNoise,
    noise_rms: f32,
    max_ratio: f32,
    soft_limit: bool,
    /// Previous solution's operating point, for the predictor.
    lin_a: [f32; 4],
    lin_f: [f32; 4],
    lin_d: [f32; 4],
    lin_y3: f32,
    lin_fb: f32,
    lin_fbd: f32,
}

impl Default for NlLadder4 {
    fn default() -> Self {
        Self {
            s: [0.0; 4],
            y: [0.0; 4],
            g: 0.0,
            k: 0.0,
            stage_sat: STAGE_SAT,
            stage_asym: STAGE_ASYM,
            fb_sat: FB_SAT,
            tol: NR_TOL,
            max_iter: NR_MAX_ITER,
            last_iters: 0,
            last_residual: 0.0,
            noise: WhiteNoise::new(0),
            noise_rms: 0.0,
            max_ratio: CUTOFF_KNEE_RATIO,
            soft_limit: true,
            lin_a: [0.0; 4],
            lin_f: [0.0; 4],
            lin_d: [1.0; 4],
            lin_y3: 0.0,
            lin_fb: 0.0,
            lin_fbd: 1.0,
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
        let r = (fc_hz / fs).max(1.0e-7);
        let ratio = if self.soft_limit {
            // Smooth knee: r / (1 + (r / lim)^4)^(1/4), written as lim / (1 + q^-4)^(1/4)
            // above the knee so q^4 cannot overflow.
            let q = r / self.max_ratio;
            if q <= 1.0 {
                let q2 = q * q;
                r / libm::sqrtf(libm::sqrtf(1.0 + q2 * q2))
            } else {
                let p = 1.0 / (q * q);
                self.max_ratio / libm::sqrtf(libm::sqrtf(1.0 + p * p))
            }
        } else {
            r.min(self.max_ratio)
        };
        self.g = fastmath::tan(PI * ratio.min(MAX_FC_RATIO));
        self.k = k.max(0.0);
    }

    /// Upper cutoff limit as a fraction of the rate and whether it is approached through
    /// the smooth knee (default: `CUTOFF_KNEE_RATIO`, soft). Hard `MAX_FC_RATIO` gives the
    /// plain clamp of the linear core.
    pub fn set_cutoff_limit(&mut self, ratio: f32, soft: bool) {
        self.max_ratio = ratio.clamp(1.0e-3, MAX_FC_RATIO);
        self.soft_limit = soft;
    }

    /// Saturation scales (for tests and tolerance models).
    pub fn set_saturation(&mut self, stage: f32, fb: f32) {
        self.stage_sat = stage.max(1.0e-3);
        self.fb_sat = fb.max(1.0e-3);
    }

    /// Section asymmetry (see [`STAGE_ASYM`]), clamped to +-0.9.
    pub fn set_asymmetry(&mut self, a: f32) {
        self.stage_asym = a.clamp(-0.9, 0.9);
    }

    pub fn reset(&mut self) {
        self.s = [0.0; 4];
        self.y = [0.0; 4];
        self.lin_a = [0.0; 4];
        self.lin_f = [0.0; 4];
        self.lin_d = [1.0; 4];
        self.lin_y3 = 0.0;
        self.lin_fb = 0.0;
        self.lin_fbd = 1.0;
    }

    /// Seeded internal noise added at the input (off by default; the voice uses
    /// [`SELF_NOISE_RMS`] with a per-voice seed).
    pub fn set_noise(&mut self, seed: u64, rms: f32) {
        self.noise = WhiteNoise::new(seed);
        self.noise_rms = rms.max(0.0);
    }

    /// Solver tolerance (relative, see `process`) and iteration cap; the defaults are
    /// `NR_TOL` and `NR_MAX_ITER`. The P5.4 reference uses a tighter setting.
    pub fn set_solver(&mut self, tol: f32, max_iter: u32) {
        self.tol = tol.max(0.0);
        self.max_iter = max_iter.max(1);
    }

    /// Iterations used by the last sample, and its final max |residual| relative to the
    /// signal and state magnitudes.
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
        let x = if self.noise_rms > 0.0 {
            // Uniform noise scaled to the RMS (uniform [-1, 1) has RMS 1/sqrt(3)).
            x + self.noise_rms * 1.732_050_8 * self.noise.uniform()
        } else {
            x
        };
        let (g, k, ss, fs, asym) = (self.g, self.k, self.stage_sat, self.fb_sat, self.stage_asym);
        let (inv_ss, inv_fs) = (1.0 / ss, 1.0 / fs);
        // Predictor (P5.9a): every saturator linearised at the previous sample's solution,
        // f(a) ~ f0 + d0 (a - a0), and the linear system solved in closed form. Close
        // enough that most samples need one evaluation and no Newton step.
        let mut y = {
            let xx = x - k * (self.lin_fb - self.lin_fbd * self.lin_y3);
            let kk = k * self.lin_fbd;
            let mut pq = [(0.0f32, 0.0f32); 4];
            let (mut p, mut q) = (0.0f32, 0.0f32);
            for i in 0..4 {
                let gi = g * self.lin_d[i];
                let ci = self.s[i] + g * (self.lin_f[i] - self.lin_d[i] * self.lin_a[i]);
                let inv = 1.0 / (1.0 + gi);
                if i == 0 {
                    p = (ci + gi * xx) * inv;
                    q = -gi * kk * inv;
                } else {
                    p = (ci + gi * p) * inv;
                    q = gi * q * inv;
                }
                pq[i] = (p, q);
            }
            let y3 = pq[3].0 / (1.0 - pq[3].1);
            [
                pq[0].0 + pq[0].1 * y3,
                pq[1].0 + pq[1].1 * y3,
                pq[2].0 + pq[2].1 * y3,
                y3,
            ]
        };
        let mut iters = 0;
        let mut res_max;
        let mut f = [0.0f32; 4];
        let mut d = [0.0f32; 4];
        let mut a;
        let (mut fb, mut fb_d);
        loop {
            // Section inputs and their slopes.
            let fb_t = fastmath::tanh_pade(y[3] * inv_fs);
            fb = fs * fb_t;
            fb_d = 1.0 - fb_t * fb_t;
            a = [x - k * fb - y[0], y[0] - y[1], y[1] - y[2], y[2] - y[3]];
            for i in 0..4 {
                let t = fastmath::tanh_pade(a[i] * inv_ss);
                let den = 1.0 / (1.0 + asym * t);
                f[i] = ss * t * den;
                d[i] = (1.0 - t * t) * den * den;
            }
            let r = [
                y[0] - self.s[0] - g * f[0],
                y[1] - self.s[1] - g * f[1],
                y[2] - self.s[2] - g * f[2],
                y[3] - self.s[3] - g * f[3],
            ];
            // Relative tolerance: f32 resolves about 1e-7 of the largest value in play.
            // No absolute floor beyond the smallest normal float: tiny signals (a noise
            // floor that starts self-oscillation) must still be solved, not frozen.
            let big = |m: f32, v: &f32| m.max(v.abs());
            let scale = (x.abs() + y.iter().fold(0.0, big) + self.s.iter().fold(0.0, big))
                .max(f32::MIN_POSITIVE);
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
        // Trapezoidal state update: s' = y + g f(y). The loop exits right after evaluating
        // f at the final y, so f is reused.
        for i in 0..4 {
            self.s[i] = y[i] + g * f[i];
        }
        self.lin_a = a;
        self.lin_f = f;
        self.lin_d = d;
        self.lin_y3 = y[3];
        self.lin_fb = fb;
        self.lin_fbd = fb_d;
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

/// Secant gain of the asymmetric section saturator S t / (1 + a t), t = tanh(x / S).
#[inline]
fn stage_secant(x: f32, scale: f32, asym: f32) -> f32 {
    secant_gain(x, scale) / (1.0 + asym * fastmath::tanh(x / scale))
}

/// Linearised nonlinear ladder (P5.3, Mystran-style): the same model as [`NlLadder4`],
/// but each saturator is replaced by its secant gain (saturator output / input) at the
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
    stage_asym: f32,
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
            stage_asym: STAGE_ASYM,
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

    /// Section asymmetry (see [`STAGE_ASYM`]), clamped to +-0.9.
    pub fn set_asymmetry(&mut self, a: f32) {
        self.stage_asym = a.clamp(-0.9, 0.9);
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
            let gt = g * stage_secant(self.a[i], self.stage_sat, self.stage_asym);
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

/// N voices of [`NlLadder4`] in lanes (P5.9a; [`NlLadder4x4`] = 4 lanes): the same model, predictor and Newton
/// solve, written lane-wise without branches so the compiler vectorises it (SSE on x86,
/// SIMD128 in the browser). The lanes iterate together until every lane has converged,
/// so a lane may take an extra (tiny) Newton step; results agree with [`NlLadder4`] to the
/// solver tolerance, not bit for bit. Default cutoff limit (soft knee) and saturation.
#[derive(Clone, Debug)]
pub struct NlLadder4xN<const N: usize> {
    s: [[f32; N]; 4],
    y: [[f32; N]; 4],
    g: [f32; N],
    k: [f32; N],
    lin_a: [[f32; N]; 4],
    lin_f: [[f32; N]; 4],
    lin_d: [[f32; N]; 4],
    lin_y3: [f32; N],
    lin_fb: [f32; N],
    lin_fbd: [f32; N],
    tol: f32,
    max_iter: u32,
    last_iters: u32,
}

impl<const N: usize> Default for NlLadder4xN<N> {
    fn default() -> Self {
        Self {
            s: [[0.0; N]; 4],
            y: [[0.0; N]; 4],
            g: [0.0; N],
            k: [0.0; N],
            lin_a: [[0.0; N]; 4],
            lin_f: [[0.0; N]; 4],
            lin_d: [[1.0; N]; 4],
            lin_y3: [0.0; N],
            lin_fb: [0.0; N],
            lin_fbd: [1.0; N],
            tol: NR_TOL,
            max_iter: NR_MAX_ITER,
            last_iters: 0,
        }
    }
}

/// Four voices in lanes: one 128-bit vector (SSE, WASM SIMD128).
pub type NlLadder4x4 = NlLadder4xN<4>;

#[inline(always)]
fn ln<const N: usize>(f: impl Fn(usize) -> f32) -> [f32; N] {
    core::array::from_fn(f)
}

impl<const N: usize> NlLadder4xN<N> {
    pub fn new() -> Self {
        Self::default()
    }

    /// Cutoff (Hz, through the soft knee) and loop gain per lane.
    #[inline]
    pub fn set(&mut self, fc_hz: [f32; N], fs: f32, k: [f32; N]) {
        self.set_g(Self::coef(fc_hz, fs), k);
    }

    /// Integrator coefficient per lane (prewarped, through the soft knee) for a cutoff;
    /// with [`Self::set_g`], lets a caller compute it at a lower rate and interpolate.
    #[inline]
    pub fn coef(fc_hz: [f32; N], fs: f32) -> [f32; N] {
        let inv_fs = 1.0 / fs;
        let lim = CUTOFF_KNEE_RATIO;
        ln::<N>(|l| {
            let r = (fc_hz[l] * inv_fs).max(1.0e-7);
            let q = r / lim;
            // Both knee forms, selected without a branch (as NlLadder4::set).
            let q2 = q * q;
            let lo = r / libm::sqrtf(libm::sqrtf(1.0 + q2 * q2));
            let p = 1.0 / q2.max(1.0);
            let hi = lim / libm::sqrtf(libm::sqrtf(1.0 + p * p));
            let ratio = if q <= 1.0 { lo } else { hi };
            fastmath::tan(PI * ratio.min(MAX_FC_RATIO))
        })
    }

    /// Coefficients from [`Self::coef`] and loop gain per lane.
    #[inline]
    pub fn set_g(&mut self, g: [f32; N], k: [f32; N]) {
        self.g = g;
        self.k = ln::<N>(|l| k[l].max(0.0));
    }

    pub fn reset(&mut self) {
        *self = Self {
            g: self.g,
            k: self.k,
            tol: self.tol,
            max_iter: self.max_iter,
            ..Self::default()
        };
    }

    /// As [`NlLadder4::set_solver`].
    pub fn set_solver(&mut self, tol: f32, max_iter: u32) {
        self.tol = tol.max(0.0);
        self.max_iter = max_iter.max(1);
    }

    /// Newton iterations used by the last sample (the most of any lane).
    pub fn last_iters(&self) -> u32 {
        self.last_iters
    }

    /// One sample per lane in, one out.
    #[inline]
    pub fn process(&mut self, x: [f32; N]) -> [f32; N] {
        let (g, k) = (self.g, self.k);
        let (ss, fs, asym) = (STAGE_SAT, FB_SAT, STAGE_ASYM);
        let (inv_ss, inv_fs) = (1.0 / ss, 1.0 / fs);
        let s = self.s;
        // Predictor, as NlLadder4::process.
        let xx = ln::<N>(|l| x[l] - k[l] * (self.lin_fb[l] - self.lin_fbd[l] * self.lin_y3[l]));
        let kk = ln::<N>(|l| k[l] * self.lin_fbd[l]);
        let mut pp = [[0.0f32; N]; 4];
        let mut qq = [[0.0f32; N]; 4];
        for i in 0..4 {
            let gi = ln::<N>(|l| g[l] * self.lin_d[i][l]);
            let ci = ln::<N>(|l| {
                s[i][l] + g[l] * (self.lin_f[i][l] - self.lin_d[i][l] * self.lin_a[i][l])
            });
            let inv = ln::<N>(|l| 1.0 / (1.0 + gi[l]));
            if i == 0 {
                pp[0] = ln::<N>(|l| (ci[l] + gi[l] * xx[l]) * inv[l]);
                qq[0] = ln::<N>(|l| -gi[l] * kk[l] * inv[l]);
            } else {
                let (pm, qm) = (pp[i - 1], qq[i - 1]);
                pp[i] = ln::<N>(|l| (ci[l] + gi[l] * pm[l]) * inv[l]);
                qq[i] = ln::<N>(|l| gi[l] * qm[l] * inv[l]);
            }
        }
        let y3 = ln::<N>(|l| pp[3][l] / (1.0 - qq[3][l]));
        let mut y = [
            ln::<N>(|l| pp[0][l] + qq[0][l] * y3[l]),
            ln::<N>(|l| pp[1][l] + qq[1][l] * y3[l]),
            ln::<N>(|l| pp[2][l] + qq[2][l] * y3[l]),
            y3,
        ];
        let mut iters = 0;
        let mut f = [[0.0f32; N]; 4];
        let mut d = [[0.0f32; N]; 4];
        let mut a;
        let (mut fb, mut fb_d);
        loop {
            let fb_t = ln::<N>(|l| fastmath::tanh_pade(y[3][l] * inv_fs));
            fb = ln::<N>(|l| fs * fb_t[l]);
            fb_d = ln::<N>(|l| 1.0 - fb_t[l] * fb_t[l]);
            a = [
                ln::<N>(|l| x[l] - k[l] * fb[l] - y[0][l]),
                ln::<N>(|l| y[0][l] - y[1][l]),
                ln::<N>(|l| y[1][l] - y[2][l]),
                ln::<N>(|l| y[2][l] - y[3][l]),
            ];
            for i in 0..4 {
                let t = ln::<N>(|l| fastmath::tanh_pade(a[i][l] * inv_ss));
                let den = ln::<N>(|l| 1.0 / (1.0 + asym * t[l]));
                f[i] = ln::<N>(|l| ss * t[l] * den[l]);
                d[i] = ln::<N>(|l| (1.0 - t[l] * t[l]) * den[l] * den[l]);
            }
            let r = [
                ln::<N>(|l| y[0][l] - s[0][l] - g[l] * f[0][l]),
                ln::<N>(|l| y[1][l] - s[1][l] - g[l] * f[1][l]),
                ln::<N>(|l| y[2][l] - s[2][l] - g[l] * f[2][l]),
                ln::<N>(|l| y[3][l] - s[3][l] - g[l] * f[3][l]),
            ];
            let mut done = true;
            for l in 0..N {
                let mut scale = x[l].abs();
                let mut rm = 0.0f32;
                let (mut ym, mut sm) = (0.0f32, 0.0f32);
                for i in 0..4 {
                    ym = ym.max(y[i][l].abs());
                    sm = sm.max(s[i][l].abs());
                    rm = rm.max(r[i][l].abs());
                }
                scale = (scale + ym + sm).max(f32::MIN_POSITIVE);
                done &= rm <= self.tol * scale;
            }
            if done || iters >= self.max_iter {
                break;
            }
            let jd = [
                ln::<N>(|l| 1.0 / (1.0 + g[l] * d[0][l])),
                ln::<N>(|l| 1.0 / (1.0 + g[l] * d[1][l])),
                ln::<N>(|l| 1.0 / (1.0 + g[l] * d[2][l])),
                ln::<N>(|l| 1.0 / (1.0 + g[l] * d[3][l])),
            ];
            let c = ln::<N>(|l| g[l] * d[0][l] * k[l] * fb_d[l]);
            let mut p = [[0.0f32; N]; 4];
            let mut q = [[0.0f32; N]; 4];
            p[0] = ln::<N>(|l| -r[0][l] * jd[0][l]);
            q[0] = ln::<N>(|l| -c[l] * jd[0][l]);
            for i in 1..4 {
                let (pm, qm) = (p[i - 1], q[i - 1]);
                p[i] = ln::<N>(|l| (-r[i][l] + g[l] * d[i][l] * pm[l]) * jd[i][l]);
                q[i] = ln::<N>(|l| g[l] * d[i][l] * qm[l] * jd[i][l]);
            }
            let d3 = ln::<N>(|l| p[3][l] / (1.0 - q[3][l]));
            for i in 0..4 {
                y[i] = ln::<N>(|l| y[i][l] + p[i][l] + q[i][l] * d3[l]);
            }
            iters += 1;
        }
        for i in 0..4 {
            self.s[i] = ln::<N>(|l| y[i][l] + g[l] * f[i][l]);
        }
        self.lin_a = a;
        self.lin_f = f;
        self.lin_d = d;
        self.lin_y3 = y[3];
        self.lin_fb = fb;
        self.lin_fbd = fb_d;
        self.y = y;
        self.last_iters = iters;
        y[3]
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
            // Same plain clamp as the linear core: this compares the solvers, not the knee.
            nl.set_cutoff_limit(MAX_FC_RATIO, false);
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

    /// P5.6a: the default soft knee equals the linear core with the cutoff mapped through
    /// r / (1 + (r / knee)^4)^(1/4), and stays below the knee however high the request.
    #[test]
    fn cutoff_knee() {
        for fc in [1000.0f32, 8000.0, 20_000.0, 60_000.0] {
            let r = fc / FS;
            let q = r / CUTOFF_KNEE_RATIO;
            let mapped = r / libm::powf(1.0 + q * q * q * q, 0.25);
            let mut a = NlLadder4::new();
            let mut b = NlLadder4::new();
            a.set(fc, FS, 1.0);
            b.set_cutoff_limit(MAX_FC_RATIO, false);
            b.set(mapped * FS, FS, 1.0);
            for n in 0..2000 {
                let x = 1.0e-3 * if n % 37 < 18 { 1.0 } else { -1.0 };
                assert_eq!(a.process(x), b.process(x), "fc {fc}");
            }
        }
        // Never above the knee, and no overflow collapse for absurd requests.
        let knee_g = libm::tanf(PI * CUTOFF_KNEE_RATIO);
        for fc in [1.0e6f32, 1.0e9, 1.0e30, f32::MAX] {
            let mut f = NlLadder4::new();
            f.set(fc, FS, 0.0);
            assert!(f.g <= knee_g && f.g > 0.99 * knee_g, "fc {fc}: {}", f.g);
        }
        // Below 20 kHz at 4x (192 kHz) the knee lowers the cutoff by at most 6.3 cents.
        let r: f32 = 20_000.0 / 192_000.0;
        let q = r / CUTOFF_KNEE_RATIO;
        let cents = 1200.0 * libm::log2f(libm::powf(1.0 + q * q * q * q, 0.25));
        assert!(cents < 6.3, "{cents}");
    }

    #[test]
    fn resonance_and_cutoff_laws() {
        assert_eq!(resonance_k(0.0), 0.0);
        assert!((resonance_k(RES_KNOB_SELF_OSC) - K_SELF_OSC).abs() < 1e-6);
        assert!((resonance_k(10.0) - 5.0).abs() < 1e-5);
        assert_eq!(resonance_k(12.0), resonance_k(10.0));
        let trim = libm::exp2f(SELF_OSC_TRIM_CENTS / 1200.0);
        assert!((cutoff_hz(CAL_CV_V) - 440.0 * trim).abs() < 1e-2);
        assert!((cutoff_hz(CAL_CV_V + 1.0) / cutoff_hz(CAL_CV_V) - 2.0).abs() < 1e-5);
    }

    /// P5.5: with the internal noise, self-oscillation starts from silence above the
    /// threshold, not below it, and the noise is seeded (reproducible).
    #[test]
    fn noise_starts_self_oscillation_from_silence() {
        let run = |knob: f32, seed: u64| {
            let mut f = NlLadder4::new();
            f.set_noise(seed, SELF_NOISE_RMS);
            f.set(1000.0, FS, resonance_k(knob));
            let mut peak = 0.0f32;
            let mut sum = 0.0f64;
            for n in 0..(FS as usize) {
                let y = f.process(0.0);
                sum += y as f64;
                if n > FS as usize / 2 {
                    peak = peak.max(y.abs());
                }
            }
            (peak, sum)
        };
        let (above, s1) = run(10.0, 7);
        let (below, _) = run(6.0, 7);
        let (_, s2) = run(10.0, 7);
        assert!(above > 0.5, "{above}");
        assert!(below < 1e-2, "{below}");
        assert_eq!(s1, s2);
        // Without noise, silence stays silence.
        let mut f = NlLadder4::new();
        f.set(1000.0, FS, resonance_k(10.0));
        assert!((0..20_000).all(|_| f.process(0.0) == 0.0));
    }

    /// P5.7: spreads scale with slop (0 = none, 2 = twice slop 1), match their sigmas over
    /// many voices, and pass the service resonance test at slop 1: thresholds between 7
    /// and 9.5, five voices within 1.5 marks of each other in about 95 % of sets [S2 4-6].
    #[test]
    fn tolerance_spread_follows_slop() {
        use crate::rng::ToleranceProfile;
        let n = 4000;
        let stats = |slop: f32| {
            let (mut o2, mut c2, mut r2) = (0.0f64, 0.0f64, 0.0f64);
            for v in 0..n {
                let t = FilterTolerance::new(&ToleranceProfile::generate(0xf17e, v), slop);
                o2 += (t.offset_cents as f64).powi(2);
                c2 += ((t.cv_scale - 1.0) as f64).powi(2);
                r2 += ((t.res_scale - 1.0) as f64).powi(2);
            }
            let r = |x: f64| (x / n as f64).sqrt() as f32;
            (r(o2), r(c2), r(r2))
        };
        assert_eq!(stats(0.0), (0.0, 0.0, 0.0));
        let (o, c, r) = stats(1.0);
        assert!((o / CUTOFF_OFFSET_SIGMA_CENTS - 1.0).abs() < 0.05, "{o}");
        assert!((c / CUTOFF_SCALE_SIGMA - 1.0).abs() < 0.05, "{c}");
        assert!((r / RES_SCALE_SIGMA - 1.0).abs() < 0.05, "{r}");
        let (o2, c2, r2) = stats(2.0);
        assert!((o2 / o - 2.0).abs() < 1e-3 && (c2 / c - 2.0).abs() < 1e-3);
        assert!((r2 / r - 2.0).abs() < 1e-3);
        assert_eq!(
            FilterTolerance::new(&ToleranceProfile::generate(1, 0), 0.0),
            FilterTolerance::IDEAL
        );
        // Service test at slop 1.
        let sets = 2000;
        let (mut in_window, mut tight) = (0, 0);
        for set in 0..sets {
            let th: [f32; 5] = core::array::from_fn(|v| {
                FilterTolerance::new(&ToleranceProfile::generate(set, v as u32), 1.0)
                    .self_osc_knob()
            });
            in_window += th.iter().filter(|&&t| (7.0..=9.5).contains(&t)).count();
            let (lo, hi) = th
                .iter()
                .fold((f32::MAX, f32::MIN), |m, &t| (m.0.min(t), m.1.max(t)));
            tight += usize::from(hi - lo <= 1.5);
        }
        let win = in_window as f32 / (5 * sets) as f32;
        let tig = tight as f32 / sets as f32;
        eprintln!("service test at slop 1: in 7-9.5 {win}, sets within 1.5 marks {tig}");
        assert!(win >= 0.99, "{win}");
        assert!((0.9..=0.99).contains(&tig), "{tig}");
    }

    /// P5.7, measured: a voice's self-oscillation pitch moves by its predicted cutoff error
    /// (offset plus scale about the trim point) through the real filter.
    #[test]
    fn tolerance_moves_self_oscillation_pitch() {
        use crate::rng::ToleranceProfile;
        let fs = 192_000.0;
        let pitch = |t: &FilterTolerance, cv: f32| {
            let mut f = NlLadder4::new();
            f.set_noise(5, SELF_NOISE_RMS);
            f.set(t.cutoff_hz(cv), fs, t.resonance_k(10.0));
            let (mut prev, mut first, mut last, mut cross) = (0.0f32, 0.0f64, 0.0f64, 0usize);
            for i in 0..(fs as usize) {
                let y = f.process(0.0);
                if i > fs as usize / 2 && prev < 0.0 && y >= 0.0 {
                    let tt = (i - 1) as f64 + (-prev / (y - prev)) as f64;
                    if cross == 0 {
                        first = tt;
                    }
                    last = tt;
                    cross += 1;
                }
                prev = y;
            }
            (cross - 1) as f64 * fs as f64 / (last - first)
        };
        for v in 0..4 {
            let t = FilterTolerance::new(&ToleranceProfile::generate(3, v), 1.0);
            let flat = FilterTolerance {
                res_scale: t.res_scale,
                ..FilterTolerance::IDEAL
            };
            for cv in [CAL_CV_V - 2.0, CAL_CV_V + 2.0] {
                let got = 1200.0 * (pitch(&t, cv) / pitch(&flat, cv)).log2();
                let want =
                    t.offset_cents as f64 + 1200.0 * ((cv - CAL_CV_V) * (t.cv_scale - 1.0)) as f64;
                assert!(
                    (got - want).abs() < 0.5,
                    "voice {v} cv {cv}: {got} vs {want}"
                );
            }
        }
    }

    /// P5.9a: the lane version agrees with four scalar ladders to the solver tolerance,
    /// with each lane at its own cutoff, resonance and drive, cutoff modulated.
    #[test]
    fn lanes_match_scalar_ladders() {
        let fs = 192_000.0;
        let mut v = NlLadder4x4::new();
        let mut sc: [NlLadder4; 4] = core::array::from_fn(|_| NlLadder4::new());
        let ks = [0.0, 2.0, 3.5, 4.9];
        let drive = [0.3, 1.0, 2.0, 6.0];
        let (mut err, mut peak) = (0.0f32, 0.0f32);
        for n in 0..96_000usize {
            let fc: [f32; 4] = core::array::from_fn(|l| {
                300.0
                    * (1.0 + l as f32)
                    * (1.0 + 0.5 * ((n as f32) * 1e-4 * (l as f32 + 1.0)).sin())
            });
            v.set(fc, fs, ks);
            let saw = ((n as f32) * 0.0031).fract() * 2.0 - 1.0;
            let x: [f32; 4] = core::array::from_fn(|l| drive[l] * saw);
            let y = v.process(x);
            for l in 0..4 {
                sc[l].set(fc[l], fs, ks[l]);
                let ys = sc[l].process(x[l]);
                err = err.max((y[l] - ys).abs());
                peak = peak.max(ys.abs());
            }
        }
        assert!(err < 2e-4 * peak, "{err} vs peak {peak}");
    }

    /// P5.9a: seeded fuzz of the lane version: finite, bounded, converged.
    #[test]
    fn lanes_are_stable_under_fuzz() {
        use crate::rng::Rng;
        let mut rng = Rng::new(0x51d4_0004);
        for case in 0..100 {
            let fs = [48_000.0, 96_000.0, 192_000.0][case % 3];
            let mut v = NlLadder4x4::new();
            let ks: [f32; 4] = core::array::from_fn(|_| 6.0 * rng.next_f32());
            let amp: [f32; 4] = core::array::from_fn(|_| 20.0 * rng.next_f32());
            let base: [f32; 4] = core::array::from_fn(|_| 20.0 + 20_000.0 * rng.next_f32());
            for n in 0..4000usize {
                let fc: [f32; 4] = core::array::from_fn(|l| {
                    base[l] * (1.0 + 0.9 * ((n as f32) * 0.07 * (l as f32 + 1.0)).sin())
                });
                v.set(fc, fs, ks);
                let x: [f32; 4] = core::array::from_fn(|l| amp[l] * (2.0 * rng.next_f32() - 1.0));
                let y = v.process(x);
                assert!(
                    y.iter().all(|t| t.is_finite() && t.abs() < 100.0),
                    "case {case}: {y:?}"
                );
                assert!(v.last_iters() < NR_MAX_ITER, "case {case} n {n}");
            }
        }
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
