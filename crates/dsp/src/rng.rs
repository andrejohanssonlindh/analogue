//! Seeded randomness: every random value in the synth comes from here and is fully
//! determined by a seed, so renders are reproducible.
//!
//! - [`Rng`]: xoshiro128++ (32-bit output, period 2^128 - 1), seeded through
//!   SplitMix64 so that nearby seeds give unrelated streams.
//! - [`WhiteNoise`]: uniform or Gaussian white noise.
//! - [`RandomWalk`]: a mean-reverting (Ornstein-Uhlenbeck) random walk for slow drift,
//!   with a set RMS and correlation time.
//! - [`ToleranceProfile`]: per-voice component tolerances, a fixed set of standard
//!   normal values per (seed, voice) that callers scale by their own sigma. A voice's
//!   profile depends only on the seed and its index, not on the voice count.

/// SplitMix64 step: used to expand seeds.
#[inline]
fn splitmix64(state: &mut u64) -> u64 {
    *state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let mut z = *state;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

/// xoshiro128++ generator.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Rng {
    s: [u32; 4],
}

impl Rng {
    pub fn new(seed: u64) -> Self {
        let mut sm = seed;
        let a = splitmix64(&mut sm);
        let b = splitmix64(&mut sm);
        let mut s = [a as u32, (a >> 32) as u32, b as u32, (b >> 32) as u32];
        if s == [0; 4] {
            s[0] = 1; // the all-zero state is the one fixed point
        }
        Self { s }
    }

    /// An independent stream derived from this seed and a stream index (e.g. a voice).
    pub fn stream(seed: u64, index: u64) -> Self {
        let mut sm = seed ^ index.wrapping_mul(0xD1B5_4A32_D192_ED03);
        Self::new(splitmix64(&mut sm))
    }

    #[inline]
    pub fn next_u32(&mut self) -> u32 {
        let s = &mut self.s;
        let result = s[0].wrapping_add(s[3]).rotate_left(7).wrapping_add(s[0]);
        let t = s[1] << 9;
        s[2] ^= s[0];
        s[3] ^= s[1];
        s[1] ^= s[2];
        s[0] ^= s[3];
        s[2] ^= t;
        s[3] = s[3].rotate_left(11);
        result
    }

    /// Uniform in [0, 1), 24-bit resolution.
    #[inline]
    pub fn next_f32(&mut self) -> f32 {
        (self.next_u32() >> 8) as f32 * (1.0 / 16_777_216.0)
    }

    /// Uniform in [-1, 1).
    #[inline]
    pub fn next_bipolar(&mut self) -> f32 {
        2.0 * self.next_f32() - 1.0
    }

    /// Standard normal (Box-Muller; one value per call, two uniforms consumed).
    #[inline]
    pub fn next_gaussian(&mut self) -> f32 {
        // u1 in (0, 1] so ln(u1) is finite.
        let u1 = 1.0 - self.next_f32();
        let u2 = self.next_f32();
        libm::sqrtf(-2.0 * libm::logf(u1)) * libm::cosf(core::f32::consts::TAU * u2)
    }
}

/// White noise source.
#[derive(Clone, Debug)]
pub struct WhiteNoise {
    rng: Rng,
}

impl WhiteNoise {
    pub fn new(seed: u64) -> Self {
        Self {
            rng: Rng::new(seed),
        }
    }

    /// Uniform in [-1, 1) (RMS 1/sqrt(3)).
    #[inline]
    pub fn uniform(&mut self) -> f32 {
        self.rng.next_bipolar()
    }

    /// Gaussian with unit RMS.
    #[inline]
    pub fn gaussian(&mut self) -> f32 {
        self.rng.next_gaussian()
    }

    pub fn fill_uniform(&mut self, out: &mut [f32]) {
        for o in out {
            *o = self.uniform();
        }
    }
}

/// Ornstein-Uhlenbeck random walk: mean-reverting, stationary RMS `rms`, correlation
/// time `tau_s` (the autocorrelation falls to 1/e after `tau_s`). Exact discrete
/// update per step of length dt: x = a x + rms sqrt(1 - a^2) N(0,1), a = exp(-dt/tau).
#[derive(Clone, Debug)]
pub struct RandomWalk {
    rng: Rng,
    x: f32,
    a: f32,
    b: f32,
}

impl RandomWalk {
    /// `step_rate` is how often `next_value` is called per second (e.g. the control
    /// rate). The walk starts at a random draw from its stationary distribution.
    pub fn new(seed: u64, rms: f32, tau_s: f32, step_rate: f32) -> Self {
        let mut rng = Rng::new(seed);
        let a = if tau_s > 0.0 && step_rate > 0.0 {
            libm::expf(-1.0 / (tau_s * step_rate))
        } else {
            0.0
        };
        let x = rms * rng.next_gaussian();
        Self {
            rng,
            x,
            a,
            b: rms * libm::sqrtf(1.0 - a * a),
        }
    }

    #[inline]
    pub fn next_value(&mut self) -> f32 {
        self.x = self.a * self.x + self.b * self.rng.next_gaussian();
        self.x
    }

    pub fn value(&self) -> f32 {
        self.x
    }

    /// Sets the current value (e.g. 0 on retune); the walk continues from there.
    pub fn set(&mut self, x: f32) {
        self.x = x;
    }
}

/// Number of independent tolerance values per voice.
pub const TOLERANCE_SLOTS: usize = 32;

/// Per-voice component tolerances: `TOLERANCE_SLOTS` standard normal values, clipped
/// to +/-3 sigma, fixed by (seed, voice). Which slot means what is decided by the
/// models that use them; each scales `get(slot)` by its own sigma.
///
/// Slot registry: 0..8 `expconv` (OSC A, OSC B: offset, scale, r_bulk, leak);
/// 8..10 `osc` reset time (OSC A, OSC B); 10..13 `filter` (cutoff offset, cutoff
/// scale, resonance scale). Drift and start phase use their own streams
/// (`drift`), not profile slots.
#[derive(Clone, Debug, PartialEq)]
pub struct ToleranceProfile {
    values: [f32; TOLERANCE_SLOTS],
}

impl ToleranceProfile {
    pub fn generate(seed: u64, voice: u32) -> Self {
        let mut rng = Rng::stream(seed, voice as u64);
        let mut values = [0.0; TOLERANCE_SLOTS];
        for v in values.iter_mut() {
            *v = rng.next_gaussian().clamp(-3.0, 3.0);
        }
        Self { values }
    }

    /// Standard normal value for `slot` (0 for an out-of-range slot).
    pub fn get(&self, slot: usize) -> f32 {
        self.values.get(slot).copied().unwrap_or(0.0)
    }

    /// `get(slot) * sigma`.
    pub fn offset(&self, slot: usize, sigma: f32) -> f32 {
        self.get(slot) * sigma
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn same_seed_gives_identical_output() {
        let mut a = Rng::new(42);
        let mut b = Rng::new(42);
        for _ in 0..10_000 {
            assert_eq!(a.next_u32(), b.next_u32());
        }
        let (mut na, mut nb) = (WhiteNoise::new(7), WhiteNoise::new(7));
        let (mut ba, mut bb) = ([0.0f32; 512], [0.0f32; 512]);
        na.fill_uniform(&mut ba);
        nb.fill_uniform(&mut bb);
        assert_eq!(ba, bb);
        for _ in 0..1000 {
            assert_eq!(na.gaussian().to_bits(), nb.gaussian().to_bits());
        }
        let (mut wa, mut wb) = (
            RandomWalk::new(3, 0.1, 2.0, 1000.0),
            RandomWalk::new(3, 0.1, 2.0, 1000.0),
        );
        for _ in 0..10_000 {
            assert_eq!(wa.next_value().to_bits(), wb.next_value().to_bits());
        }
        assert_eq!(
            ToleranceProfile::generate(9, 3),
            ToleranceProfile::generate(9, 3)
        );
    }

    #[test]
    fn known_first_values_are_stable() {
        // Pins the exact stream so a change to the generator (which would change every
        // render) fails loudly.
        let mut r = Rng::new(0);
        let first: [u32; 4] = core::array::from_fn(|_| r.next_u32());
        let mut r2 = Rng::new(0);
        assert_eq!(first, core::array::from_fn::<u32, 4, _>(|_| r2.next_u32()));
        assert_eq!(first, KNOWN_SEED0);
    }

    // Cross-checked against an independent Python implementation of SplitMix64 +
    // xoshiro128++ (reference algorithm by Blackman and Vigna).
    const KNOWN_SEED0: [u32; 4] = [1179900579, 1938959192, 3089844957, 3657088315];

    #[test]
    fn different_seeds_and_streams_differ() {
        let mut a = Rng::new(1);
        let mut b = Rng::new(2);
        let same = (0..1000).filter(|_| a.next_u32() == b.next_u32()).count();
        assert!(same < 3);
        assert_ne!(
            ToleranceProfile::generate(9, 0),
            ToleranceProfile::generate(9, 1)
        );
        assert_ne!(
            ToleranceProfile::generate(9, 0),
            ToleranceProfile::generate(10, 0)
        );
    }

    #[test]
    fn uniform_and_gaussian_statistics() {
        let mut r = Rng::new(123);
        let n = 200_000;
        let (mut sum, mut sq, mut lag, mut prev) = (0.0f64, 0.0f64, 0.0f64, 0.0f64);
        let (mut lo, mut hi) = (f32::MAX, f32::MIN);
        for _ in 0..n {
            let v = r.next_bipolar();
            lo = lo.min(v);
            hi = hi.max(v);
            sum += v as f64;
            sq += (v as f64) * (v as f64);
            lag += prev * v as f64;
            prev = v as f64;
        }
        let n_f = n as f64;
        assert!((sum / n_f).abs() < 0.01);
        assert!((sq / n_f - 1.0 / 3.0).abs() < 0.005);
        assert!((lag / n_f).abs() < 0.005, "lag-1 correlation");
        assert!(lo >= -1.0 && hi < 1.0);
        let (mut gs, mut gq) = (0.0f64, 0.0f64);
        for _ in 0..n {
            let g = r.next_gaussian() as f64;
            assert!(g.is_finite());
            gs += g;
            gq += g * g;
        }
        assert!((gs / n_f).abs() < 0.01);
        assert!((gq / n_f - 1.0).abs() < 0.02);
    }

    #[test]
    fn random_walk_has_set_rms_and_correlation_time() {
        // 1 kHz steps, tau 0.05 s (50 steps), rms 0.2, 400 s.
        let mut w = RandomWalk::new(5, 0.2, 0.05, 1000.0);
        let n = 400_000;
        let xs: Vec<f32> = (0..n).map(|_| w.next_value()).collect();
        let var = xs.iter().map(|&x| (x as f64).powi(2)).sum::<f64>() / n as f64;
        assert!((var.sqrt() - 0.2).abs() < 0.01, "rms {}", var.sqrt());
        let c50 = xs
            .windows(51)
            .map(|p| p[0] as f64 * p[50] as f64)
            .sum::<f64>()
            / (n - 50) as f64;
        let rho = c50 / var;
        assert!((rho - (-1.0f64).exp()).abs() < 0.05, "rho {rho}");
    }

    #[test]
    fn tolerance_profile_is_independent_of_voice_count_and_clipped() {
        let five: Vec<_> = (0..5).map(|v| ToleranceProfile::generate(77, v)).collect();
        let eight: Vec<_> = (0..8).map(|v| ToleranceProfile::generate(77, v)).collect();
        assert_eq!(five[..], eight[..5]);
        let mut sum = 0.0f64;
        let mut sq = 0.0f64;
        let mut n = 0;
        for v in 0..256 {
            let p = ToleranceProfile::generate(1, v);
            for s in 0..TOLERANCE_SLOTS {
                let x = p.get(s);
                assert!((-3.0..=3.0).contains(&x));
                sum += x as f64;
                sq += (x as f64).powi(2);
                n += 1;
            }
        }
        assert!((sum / n as f64).abs() < 0.05);
        assert!((sq / n as f64 - 1.0).abs() < 0.06);
        assert_eq!(ToleranceProfile::generate(1, 0).get(TOLERANCE_SLOTS), 0.0);
        assert_eq!(
            ToleranceProfile::generate(1, 0).offset(0, 2.0),
            2.0 * ToleranceProfile::generate(1, 0).get(0)
        );
    }
}
