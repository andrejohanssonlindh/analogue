//! Butterworth low-pass of order 2·S as a cascade of S biquads (bilinear transform,
//! transposed direct form II): band-limits an engine's output when its voice runs at 1x
//! on a high host rate, where there is no decimation filter.
//!
//! Fixed-size state only: no allocation.

#[derive(Clone, Copy, Debug)]
pub struct ButterLp<const S: usize> {
    /// Per section: b0, b1, b2, a1, a2 (a0 = 1).
    c: [[f32; 5]; S],
    z: [[f32; 2]; S],
}

impl<const S: usize> ButterLp<S> {
    /// −3 dB at `fc_hz` (clamped below 0.49 `sample_rate`).
    pub fn new(sample_rate: f32, fc_hz: f32) -> Self {
        let fs = f64::from(sample_rate);
        let fc = f64::from(fc_hz).clamp(1.0, 0.49 * fs);
        let w0 = 2.0 * core::f64::consts::PI * fc / fs;
        let (sn, cs) = (libm::sin(w0), libm::cos(w0));
        let mut c = [[0.0f32; 5]; S];
        for (k, ck) in c.iter_mut().enumerate() {
            // Pole pair k of the order-2S prototype.
            let q = 1.0
                / (2.0 * libm::sin((2 * k + 1) as f64 * core::f64::consts::PI / (4 * S) as f64));
            let alpha = sn / (2.0 * q);
            let a0 = 1.0 + alpha;
            let b0 = (1.0 - cs) / 2.0 / a0;
            *ck = [
                b0 as f32,
                (2.0 * b0) as f32,
                b0 as f32,
                (-2.0 * cs / a0) as f32,
                ((1.0 - alpha) / a0) as f32,
            ];
        }
        Self {
            c,
            z: [[0.0; 2]; S],
        }
    }

    pub fn reset(&mut self) {
        self.z = [[0.0; 2]; S];
    }

    #[inline]
    pub fn process(&mut self, x: f32) -> f32 {
        let mut y = x;
        for (c, z) in self.c.iter().zip(self.z.iter_mut()) {
            let x = y;
            y = c[0] * x + z[0];
            z[0] = c[1] * x - c[3] * y + z[1];
            z[1] = c[2] * x - c[4] * y;
        }
        y
    }
}
