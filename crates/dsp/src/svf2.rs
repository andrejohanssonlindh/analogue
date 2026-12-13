//! A 2-pole state-variable filter with low-pass, band-pass and a morph between them.
//!
//! Linear core: the topology-preserving transform of the analog SVF (trapezoidal
//! integrators, the zero-delay feedback solved in closed form), g = tan(pi fc / fs),
//! k = 1/Q. Low-pass DC gain is 1 at every Q; its peak near the cutoff is about Q. The
//! band-pass output is k times the band state, so its peak is 1 at every Q.
//!
//! Nonlinearity: each integrator's input passes `SAT_V * tanh(u / SAT_V)` in the state
//! update (the outputs are the linear zero-delay solution of the sample). A small signal
//! is linear; large, fast inputs and a ringing band state are softened, which bounds the
//! filter under any modulation. DC through the low-pass is never saturated (both
//! integrator inputs are 0 at rest).
//!
//! Fixed-size state only: no allocation.

/// The integrators' input saturation, volts.
pub const SAT_V: f32 = 5.0;
/// Lowest Q (k = 2: two real poles at the cutoff).
pub const Q_MIN: f32 = 0.5;

/// One sample's outputs.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SvfOut {
    /// Low-pass.
    pub lp: f32,
    /// Band-pass, unity gain at its peak.
    pub bp: f32,
}

impl SvfOut {
    /// The crossfade low-pass (0) to band-pass (1).
    #[inline]
    pub fn morph(self, m: f32) -> f32 {
        let m = m.clamp(0.0, 1.0);
        self.lp * (1.0 - m) + self.bp * m
    }
}

#[inline]
fn sat(u: f32) -> f32 {
    SAT_V * libm::tanhf(u / SAT_V)
}

#[derive(Clone, Copy, Debug)]
pub struct Svf2 {
    fs: f32,
    s1: f32,
    s2: f32,
}

impl Svf2 {
    pub fn new(sample_rate: f32) -> Self {
        Self {
            fs: sample_rate,
            s1: 0.0,
            s2: 0.0,
        }
    }

    pub fn reset(&mut self) {
        self.s1 = 0.0;
        self.s2 = 0.0;
    }

    /// One sample at cutoff `fc_hz` (clamped to 1 Hz .. 0.49 fs) and resonance `q`
    /// (at least `Q_MIN`).
    #[inline]
    pub fn process(&mut self, x: f32, fc_hz: f32, q: f32) -> SvfOut {
        let fc = if fc_hz.is_finite() {
            fc_hz.clamp(1.0, 0.49 * self.fs)
        } else {
            1.0
        };
        let q = if q.is_finite() { q.max(Q_MIN) } else { Q_MIN };
        let g = libm::tanf(core::f32::consts::PI * fc / self.fs);
        let k = 1.0 / q;
        let a1 = 1.0 / (1.0 + g * (g + k));
        let a2 = g * a1;
        let a3 = g * a2;
        let v3 = x - self.s2;
        let v1 = a1 * self.s1 + a2 * v3;
        let v2 = self.s2 + a2 * self.s1 + a3 * v3;
        let hp = x - k * v1 - v2;
        self.s1 += 2.0 * g * sat(hp);
        self.s2 += 2.0 * g * sat(v1);
        SvfOut { lp: v2, bp: k * v1 }
    }
}
