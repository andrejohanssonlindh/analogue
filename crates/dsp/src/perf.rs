//! Performance controls (P8.4): glide and pitch bend [SPEC §6.7, §2.5; D-010; D-008].
//!
//! Glide is an OTA slew limiter (3280 + 0.1 µF) on the UNISON CV: the OTA output current
//! is Iabc·tanh(error / clamp), so large steps slew at a constant rate (constant octaves per
//! second, since the CV is 1 V/oct) and the last part of the approach is exponential.
//! D-010: rate r(k) = 1 oct/s · 10^(0.44·(10 − k)), clamp E = 0.05 oct, τ = E / r.

/// Rate at GLIDE 10, octaves per second (D-010).
pub const GLIDE_SLOWEST_OCT_S: f32 = 1.0;
/// Decades of rate per knob unit (4.4 decades over 0..10, SD354 / D-010).
pub const GLIDE_DECADES_PER_KNOB: f32 = 0.44;
/// Input clamp of the slew limiter, octaves (D-010).
pub const GLIDE_CLAMP_OCT: f32 = 0.05;

/// Slew rate for the GLIDE knob (0..10), octaves per second.
#[inline]
pub fn glide_rate(knob: f32) -> f32 {
    GLIDE_SLOWEST_OCT_S
        * libm::powf(
            10.0,
            GLIDE_DECADES_PER_KNOB * (10.0 - knob.clamp(0.0, 10.0)),
        )
}

/// Glide on a pitch CV in octaves.
#[derive(Clone, Debug)]
pub struct Glide {
    dt: f32,
    v: f32,
}

impl Glide {
    pub fn new(sample_rate: f32, initial_oct: f32) -> Self {
        Self {
            dt: 1.0 / sample_rate,
            v: initial_oct,
        }
    }

    pub fn value(&self) -> f32 {
        self.v
    }

    /// One sample toward `target` (octaves) at GLIDE `knob`.
    #[inline]
    pub fn process(&mut self, target: f32, knob: f32) -> f32 {
        let e = target - self.v;
        let r = glide_rate(knob);
        // dv/dt = r·tanh(e/E). Per sample, the smaller of the clamped slew and the exact
        // step of the linear region (stable at any rate, so GLIDE 0 lands in one sample).
        let slew = r * self.dt * libm::fabsf(libm::tanhf(e / GLIDE_CLAMP_OCT));
        let lin = libm::fabsf(e) * (1.0 - libm::expf(-r * self.dt / GLIDE_CLAMP_OCT));
        self.v += libm::copysignf(slew.min(lin), e);
        self.v
    }
}

/// Pitch wheel range at the ends, semitones (D-008: "about a fifth" [S3 1-3]).
pub const BEND_RANGE_SEMIS: f32 = 7.0;
/// Diode dead zone (PW DEADBAND, two antiparallel 1N914), fraction of half travel (D-008).
pub const BEND_DEAD: f32 = 0.2;
/// Knee half-width of the dead zone (diode curvature), fraction of half travel (D-036).
pub const BEND_KNEE: f32 = 0.05;

#[inline]
fn soft_relu(u: f32) -> f32 {
    0.5 * (u + libm::sqrtf(u * u + BEND_KNEE * BEND_KNEE))
}

/// Pitch wheel position (−1..1) to semitones: soft dead zone, ±7 at the ends.
#[inline]
pub fn pitch_bend_semis(wheel: f32) -> f32 {
    let x = wheel.clamp(-1.0, 1.0);
    let f0 = soft_relu(-BEND_DEAD);
    let f1 = soft_relu(1.0 - BEND_DEAD);
    let y = (soft_relu(libm::fabsf(x) - BEND_DEAD) - f0) / (f1 - f0);
    libm::copysignf(BEND_RANGE_SEMIS * y, x)
}

#[cfg(test)]
mod tests {
    use super::*;

    const FS: f32 = 48_000.0;

    /// Seconds for a glide from 0 to `oct` to come within `tol` octaves of the target.
    fn glide_time(knob: f32, oct: f32, tol: f32) -> f32 {
        let mut g = Glide::new(FS, 0.0);
        for n in 1..(60.0 * FS) as usize {
            if (oct - g.process(oct, knob)).abs() <= tol {
                return n as f32 / FS;
            }
        }
        f32::INFINITY
    }

    /// Glide time test: GLIDE 10 = 5 octaves in about 5 s (D-010, S2 4-5 service test);
    /// constant rate for large steps; knob law 4.4 decades.
    #[test]
    fn glide_times() {
        // Large-step part: within the clamp (0.05 oct) after (5 - 0.05)/1 s plus the
        // tanh's slower approach to the clamp edge.
        let t = glide_time(10.0, 5.0, 0.05);
        assert!((t - 4.95).abs() < 0.05, "{t}");
        // Constant rate: twice the interval, about twice the time.
        let t1 = glide_time(10.0, 1.0, 0.05);
        let t2 = glide_time(10.0, 2.0, 0.05);
        assert!(((t2 - t1) - 1.0).abs() < 0.01, "{t1} {t2}");
        // Knob law: each knob unit is 10^0.44 = 2.75x faster.
        let t6 = glide_time(6.0, 2.0, 0.05);
        let t5 = glide_time(5.0, 2.0, 0.05);
        assert!((t6 / t5 - libm::powf(10.0, 0.44)).abs() < 0.02, "{t6} {t5}");
        assert!((glide_rate(0.0) / glide_rate(10.0) - 25_118.9).abs() < 1.0);
    }

    /// Small steps approach exponentially with τ = E / r.
    #[test]
    fn small_steps_are_exponential() {
        let knob = 8.0;
        let tau = GLIDE_CLAMP_OCT / glide_rate(knob);
        let mut g = Glide::new(FS, 0.0);
        let step = 0.002; // well inside the clamp
        let n = (tau * FS) as usize;
        for _ in 0..n {
            g.process(step, knob);
        }
        let frac = g.value() / step;
        assert!((frac - (1.0 - (-1.0f32).exp())).abs() < 0.01, "{frac}");
    }

    /// GLIDE 0 steps: 25 119 oct/s, so a 3-octave step lands in 0.12 ms (inaudible as a
    /// glide); no overshoot at any rate.
    #[test]
    fn glide_zero_is_instant_and_never_overshoots() {
        let t = glide_time(0.0, 3.0, 1e-3);
        assert!(t < 0.25e-3, "{t}");
        for k in [0.0f32, 0.5, 2.0, 5.0, 10.0] {
            let mut g = Glide::new(FS, 0.0);
            for _ in 0..(FS as usize) {
                assert!(g.process(1.0, k) <= 1.0);
            }
            let mut g = Glide::new(FS, 1.0);
            for _ in 0..(FS as usize) {
                assert!(g.process(-1.0, k) >= -1.0);
            }
        }
    }

    /// Pitch wheel: ±7 semitones at the ends, odd, monotonic, soft dead zone near centre.
    #[test]
    fn pitch_bend_law() {
        assert!((pitch_bend_semis(1.0) - 7.0).abs() < 1e-4);
        assert!((pitch_bend_semis(-1.0) + 7.0).abs() < 1e-4);
        assert_eq!(pitch_bend_semis(0.0), 0.0);
        assert!(
            pitch_bend_semis(0.1).abs() < 0.05,
            "{}",
            pitch_bend_semis(0.1)
        );
        // Past the dead zone it is close to linear: half travel beyond it is about half range.
        let mid = pitch_bend_semis(0.6);
        assert!((mid - 3.5).abs() < 0.1, "{mid}");
        let mut prev = -8.0;
        for i in -100..=100 {
            let x = i as f32 / 100.0;
            let y = pitch_bend_semis(x);
            assert!(y >= prev && (y + pitch_bend_semis(-x)).abs() < 1e-5);
            prev = y;
        }
    }
}
