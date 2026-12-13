//! A smooth wavefolder: y = A·sin(g·(x + bias)/A). Linear (slope g) around 0 V and folding
//! back smoothly past ±A·π/2: no breakpoints, every fold continuous in value and slope.
//! With bias 0 the curve is odd, so a symmetric input gives odd harmonics only; a bias
//! folds asymmetrically and adds even ones.
//!
//! Anti-aliasing: first-order antiderivative (ADAA). For f(v) = A sin(v/A) the mean of f
//! over the segment from the previous v to this one is f(midpoint)·sinc(Δv/2A), which is
//! exact and well conditioned for any step, so no fallback branch is needed. It delays
//! the signal by half a sample. Run it oversampled for high gains.
//!
//! Fixed-size state only: no allocation.

#[derive(Clone, Copy, Debug)]
pub struct Wavefold {
    /// The fold amplitude A, volts.
    a: f32,
    prev: f32,
}

/// sin(x)/x with its series near 0.
#[inline]
fn sinc(x: f32) -> f32 {
    if x.abs() < 1e-3 {
        1.0 - x * x / 6.0
    } else {
        libm::sinf(x) / x
    }
}

impl Wavefold {
    /// A folder with amplitude `a_v` (> 0).
    pub fn new(a_v: f32) -> Self {
        Self {
            a: a_v.max(1e-3),
            prev: 0.0,
        }
    }

    pub fn reset(&mut self) {
        self.prev = 0.0;
    }

    /// The static curve.
    #[inline]
    pub fn curve(&self, x: f32, gain: f32, bias: f32) -> f32 {
        self.a * libm::sinf(gain * (x + bias) / self.a)
    }

    /// One sample, anti-aliased.
    #[inline]
    pub fn process(&mut self, x: f32, gain: f32, bias: f32) -> f32 {
        let v = gain * (x + bias);
        let v = if v.is_finite() { v } else { 0.0 };
        let (m, d) = (0.5 * (v + self.prev), v - self.prev);
        self.prev = v;
        self.a * libm::sinf(m / self.a) * sinc(d / (2.0 * self.a))
    }
}
