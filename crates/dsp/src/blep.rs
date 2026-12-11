//! Band-limiting correctors for discontinuities (P4.3-P4.5).
//!
//! A corrector adds, to a naively sampled signal, the residual between a band-limited
//! and an ideal step (BLEP) or slope change (BLAMP) at a fractional sample position.
//! Time is in samples. `t` = sample time minus event time.
//!
//! Protocol, once per output sample: first register the events that happened since
//! the previous sample with `add_step` / `add_corner`, where `d` in [0, 1) is how long
//! before the current sample the event happened (t of the current sample = d); then call
//! `process(naive)` with the naive value at the current sample. Output is delayed by
//! `LATENCY` samples so that residuals reaching back before the event can be applied.
//!
//! - [`PolyBlep2`]: 2-point polynomial (linear B-spline kernel), latency 1.
//! - [`PolyBlep4`]: 4-point polynomial (cubic B-spline kernel), latency 2 [L6].
//! - [`MinBlep`]: minimum-phase tables (`tools/design_minblep.py`), latency 0 (P4.4).

/// A band-limiting corrector. Fixed-size state; no allocation.
pub trait Bandlimiter {
    /// Output delay in samples.
    const LATENCY: usize;
    /// Clears all pending corrections.
    fn reset(&mut self);
    /// A step of height `h` that happened `d` samples before the current sample.
    fn add_step(&mut self, d: f32, h: f32);
    /// A slope change of `ds` (units per sample) `d` samples before the current sample.
    fn add_corner(&mut self, d: f32, ds: f32);
    /// Takes the naive value at the current sample and returns the corrected output
    /// `LATENCY` samples late.
    fn process(&mut self, naive: f32) -> f32;
}

/// 2-point polyBLEP residual, support (-1, 1).
#[inline]
pub fn blep2(t: f32) -> f32 {
    if t <= -1.0 || t >= 1.0 {
        0.0
    } else if t < 0.0 {
        0.5 * (t + 1.0) * (t + 1.0)
    } else {
        -0.5 * (1.0 - t) * (1.0 - t)
    }
}

/// 2-point polyBLAMP residual, support (-1, 1): (1 - |t|)^3 / 6.
#[inline]
pub fn blamp2(t: f32) -> f32 {
    let a = 1.0 - t.abs();
    if a <= 0.0 { 0.0 } else { a * a * a / 6.0 }
}

/// g(u) = I(-u) for u in [0, 2], where I is the integral of the cubic B-spline.
#[inline]
fn bspline_tail(u: f32) -> f32 {
    if u >= 2.0 {
        0.0
    } else if u >= 1.0 {
        let a = 2.0 - u;
        a * a * a * a / 24.0
    } else {
        0.5 + (-4.0 * u + 2.0 * u * u * u - 0.75 * u * u * u * u) / 6.0
    }
}

/// 4-point polyBLEP residual (cubic B-spline kernel), support (-2, 2); odd, r(0) = -1/2.
#[inline]
pub fn blep4(t: f32) -> f32 {
    if t < 0.0 {
        bspline_tail(-t)
    } else {
        -bspline_tail(t)
    }
}

/// 4-point polyBLAMP residual (cubic B-spline kernel), support (-2, 2); even,
/// G(0) = 7/30.
#[inline]
pub fn blamp4(t: f32) -> f32 {
    let a = t.abs();
    if a >= 2.0 {
        0.0
    } else if a >= 1.0 {
        let b = 2.0 - a;
        b * b * b * b * b / 120.0
    } else {
        // 7/30 - F(a), F(u) = u/2 + (-2u^2 + u^4/2 - 0.15 u^5) / 6.
        let a2 = a * a;
        let f = 0.5 * a + (-2.0 * a2 + 0.5 * a2 * a2 - 0.15 * a2 * a2 * a) / 6.0;
        7.0 / 30.0 - f
    }
}

/// No correction: the naive signal, for reference measurements.
#[derive(Clone, Debug, Default)]
pub struct NoBlep;

impl Bandlimiter for NoBlep {
    const LATENCY: usize = 0;
    fn reset(&mut self) {}
    #[inline]
    fn add_step(&mut self, _d: f32, _h: f32) {}
    #[inline]
    fn add_corner(&mut self, _d: f32, _ds: f32) {}
    #[inline]
    fn process(&mut self, naive: f32) -> f32 {
        naive
    }
}

const RING: usize = 8;
const MASK: usize = RING - 1;

/// Polynomial corrector over a small ring buffer, `TAPS` samples of support of which
/// `LAT` lie before the event.
macro_rules! poly_corrector {
    ($name:ident, $lat:expr, $blep:ident, $blamp:ident, $doc:expr) => {
        #[doc = $doc]
        #[derive(Clone, Debug, Default)]
        pub struct $name {
            buf: [f32; RING],
            pos: usize,
        }

        impl $name {
            pub fn new() -> Self {
                Self::default()
            }

            #[inline]
            fn add(&mut self, d: f32, scale: f32, r: fn(f32) -> f32) {
                // Samples j = -LAT ..= LAT-1 relative to the current one, t = d + j.
                let lat = $lat as isize;
                for j in -lat..lat {
                    let idx = (self.pos as isize + j) as usize & MASK;
                    self.buf[idx] += scale * r(d + j as f32);
                }
            }
        }

        impl Bandlimiter for $name {
            const LATENCY: usize = $lat;

            fn reset(&mut self) {
                *self = Self::default();
            }

            #[inline]
            fn add_step(&mut self, d: f32, h: f32) {
                self.add(d, h, $blep);
            }

            #[inline]
            fn add_corner(&mut self, d: f32, ds: f32) {
                self.add(d, ds, $blamp);
            }

            #[inline]
            fn process(&mut self, naive: f32) -> f32 {
                self.buf[self.pos] += naive;
                let out_idx = self.pos.wrapping_sub($lat) & MASK;
                let out = self.buf[out_idx];
                self.buf[out_idx] = 0.0;
                self.pos = (self.pos + 1) & MASK;
                out
            }
        }
    };
}

poly_corrector!(
    PolyBlep2,
    1,
    blep2,
    blamp2,
    "2-point polyBLEP/BLAMP corrector (linear B-spline kernel), latency 1."
);
poly_corrector!(
    PolyBlep4,
    2,
    blep4,
    blamp4,
    "4-point polyBLEP/BLAMP corrector (cubic B-spline kernel), latency 2 [L6]."
);

use crate::minblep_table as mt;

/// Cubic Hermite interpolation of a table sampled at `1/OS`, with derivative table `der`.
#[inline]
fn hermite(val: &[f32], der: &[f32], t: f32) -> f32 {
    let x = t * mt::OS as f32;
    let k = x as usize;
    if k + 1 >= val.len() {
        return 0.0;
    }
    let u = x - k as f32;
    let h = 1.0 / mt::OS as f32;
    let (u2, u3) = (u * u, u * u * u);
    let h00 = 2.0 * u3 - 3.0 * u2 + 1.0;
    let h10 = u3 - 2.0 * u2 + u;
    let h01 = -2.0 * u3 + 3.0 * u2;
    let h11 = u3 - u2;
    h00 * val[k] + h10 * h * der[k] + h01 * val[k + 1] + h11 * h * der[k + 1]
}

/// Minimum-phase BLEP step residual at `t` >= 0 samples after the event.
#[inline]
pub fn minblep(t: f32) -> f32 {
    hermite(&mt::BLEP_R, &mt::BLEP_D, t)
}

/// Minimum-phase BLAMP residual plus `TAU` at `t` >= 0 (tends to 0).
#[inline]
pub fn minblamp_q(t: f32) -> f32 {
    hermite(&mt::BLAMP_Q, &mt::BLEP_R, t)
}

const MB_RING: usize = 64;
const MB_MASK: usize = MB_RING - 1;

/// Minimum-phase BLEP/BLAMP corrector, latency 0 (P4.4). A corner leaves a lasting
/// offset of `-TAU * ds` (the kernel delays the ramp by its DC group delay), kept in a
/// running sum that stays bounded: it is `-TAU` times the net slope change so far.
#[derive(Clone, Debug)]
pub struct MinBlep {
    buf: [f32; MB_RING],
    pos: usize,
    offset: f32,
}

impl Default for MinBlep {
    fn default() -> Self {
        Self {
            buf: [0.0; MB_RING],
            pos: 0,
            offset: 0.0,
        }
    }
}

impl MinBlep {
    pub fn new() -> Self {
        Self::default()
    }

    #[inline]
    fn add(&mut self, d: f32, scale: f32, r: fn(f32) -> f32) {
        for j in 0..mt::LEN {
            let idx = (self.pos + j) & MB_MASK;
            self.buf[idx] += scale * r(d + j as f32);
        }
    }
}

impl Bandlimiter for MinBlep {
    const LATENCY: usize = 0;

    fn reset(&mut self) {
        *self = Self::default();
    }

    #[inline]
    fn add_step(&mut self, d: f32, h: f32) {
        self.add(d, h, minblep);
    }

    #[inline]
    fn add_corner(&mut self, d: f32, ds: f32) {
        self.add(d, ds, minblamp_q);
        self.offset -= mt::TAU * ds;
    }

    #[inline]
    fn process(&mut self, naive: f32) -> f32 {
        let out = self.buf[self.pos] + naive + self.offset;
        self.buf[self.pos] = 0.0;
        self.pos = (self.pos + 1) & MB_MASK;
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Midpoint rule, split at 0 where the BLEP residuals jump.
    fn integral(f: fn(f32) -> f32, a: f32, b: f32) -> f64 {
        if a < 0.0 && b > 0.0 {
            return integral(f, a, 0.0) + integral(f, 0.0, b);
        }
        let n = 20_000;
        let h = (b - a) as f64 / n as f64;
        (0..n)
            .map(|i| f((a as f64 + (i as f64 + 0.5) * h) as f32) as f64 * h)
            .sum()
    }

    #[test]
    fn residuals_are_continuous_and_vanish_at_the_edges() {
        for (f, w) in [(blep2 as fn(f32) -> f32, 1.0), (blep4, 2.0)] {
            assert!(f(-w + 1e-6).abs() < 1e-5 && f(w - 1e-6).abs() < 1e-5);
            assert!(
                (f(-1e-7) - f(1e-7) - 1.0).abs() < 1e-5,
                "jump of +1 cancels the step"
            );
            assert!((f(0.0) + 0.5).abs() < 1e-6);
        }
        for (f, w, at0) in [
            (blamp2 as fn(f32) -> f32, 1.0, 1.0 / 6.0),
            (blamp4, 2.0, 7.0 / 30.0),
        ] {
            assert!(f(-w + 1e-6).abs() < 1e-6 && f(w - 1e-6).abs() < 1e-6);
            assert!((f(0.0) - at0).abs() < 1e-6);
            // Inner knot continuity for the 4-point version.
            assert!((f(1.0 - 1e-6) - f(1.0 + 1e-6)).abs() < 1e-5);
        }
        assert!((blep4(1.0 - 1e-6) - blep4(1.0 + 1e-6)).abs() < 1e-5);
    }

    #[test]
    fn blamp_is_the_integral_of_blep() {
        for (blep, blamp, w) in [
            (blep2 as fn(f32) -> f32, blamp2 as fn(f32) -> f32, 1.0f32),
            (blep4, blamp4, 2.0),
        ] {
            for t in [-1.5f32, -0.7, -0.2, 0.0, 0.3, 0.9, 1.4] {
                if t.abs() >= w {
                    continue;
                }
                let i = integral(blep, -w, t);
                assert!(
                    (i - blamp(t) as f64).abs() < 1e-5,
                    "t {t}: {i} vs {}",
                    blamp(t)
                );
            }
            // Linear-phase kernels: the residuals integrate to zero.
            assert!(integral(blep, -w, w).abs() < 1e-6);
        }
    }

    #[test]
    fn corrector_applies_step_around_the_event() {
        // A unit step at d = 0.25 before sample 10: output = sampled band-limited step.
        let mut c = PolyBlep4::new();
        let mut out = [0.0f32; 16];
        for (n, o) in out.iter_mut().enumerate() {
            if n == 10 {
                c.add_step(0.25, 1.0);
            }
            *o = c.process(if n >= 10 { 1.0 } else { 0.0 });
        }
        // out[n] is sample n - 2. Band-limited step sampled at t = n - 2 - (10 - 0.25).
        for (n, &o) in out.iter().enumerate().skip(2) {
            let t = (n as f32 - 2.0) - 9.75;
            let ideal = if t >= 0.0 { 1.0 } else { 0.0 } + blep4(t);
            assert!((o - ideal).abs() < 1e-6, "n {n}: {o} vs {ideal}");
        }
    }

    #[test]
    fn minblep_tables_are_consistent() {
        assert!((minblep(0.0) + 1.0).abs() < 1e-6);
        assert_eq!(minblep(mt::LEN as f32), 0.0);
        assert!((minblamp_q(0.0) - mt::TAU).abs() < 1e-5);
        // q' = r: finite difference of the interpolated q.
        for t in [0.3f32, 1.7, 5.2, 12.9] {
            let dq = (minblamp_q(t + 1e-3) - minblamp_q(t - 1e-3)) / 2e-3;
            assert!(
                (dq - minblep(t)).abs() < 2e-3,
                "t {t}: {dq} vs {}",
                minblep(t)
            );
        }
    }

    #[test]
    fn minblep_ramp_settles_to_delayed_ramp() {
        // A unit slope change at d = 0.4: after the table the output equals the naive
        // ramp minus TAU (the ramp delayed by the kernel's group delay).
        let mut c = MinBlep::new();
        let mut last = 0.0;
        for n in 0..64 {
            if n == 5 {
                c.add_corner(0.4, 1.0);
            }
            let t = n as f32 - (5.0 - 0.4);
            last = c.process(t.max(0.0));
        }
        let t_end = 63.0 - 4.6;
        assert!((last - (t_end - mt::TAU)).abs() < 1e-4, "{last}");
    }
}
