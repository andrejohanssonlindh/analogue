//! One swarm: `N` coupled phase oscillators (the Kuramoto–Sakaguchi model with harmonic
//! coupling, inertia and phase noise; docs/instruments/curdle/PLAN.md §2, D-204).
//!
//! Each oscillator is a unit phasor (c, s) = e^{2πiθ} rotated every sample by its
//! frequency plus noise (a Taylor rotation, renormalised by a Newton step, so there is
//! no phase wrap and no branch). Its sound is a von Mises pulse e^{κ(cos 2πθ − 1)}: a
//! periodic Gaussian whose width the engine keeps at 1.3 samples or more, so the output
//! is band-limited without oversampling.
//!
//! The coupling of oscillator j, in turns per sample:
//!   pull_j = k · Im(Z_m e^{-iα} e^{-2πimθ_j})   (m = clusters, Z_m = ⟨e^{2πimθ}⟩)
//!          − k · REPEL · Im(Z_1 e^{-2πiθ_j})     (m > 1: balances the clusters)
//!          + Σ_p Im(B_p e^{-2πipθ_j})             (bonds to other voices, B from the engine)
//! and its frequency follows ω_j + pull_j through a one-pole (inertia).
//!
//! Arrays are structure-of-arrays and the loops run in lanes of 4 so the compiler can use
//! SIMD (wasm simd128); nothing allocates.

/// Oscillators per swarm.
pub const N: usize = 32;
/// Highest harmonic of the mean field (bonds use p, q ≤ `MAX_H`).
pub const MAX_H: usize = 8;
/// Repulsion at the first harmonic while clustering (m > 1), as a fraction of k.
pub const REPEL: f32 = 0.35;
/// Fastest oscillator, turns per sample (the Taylor rotation's range).
pub const MAX_INC: f32 = 0.2;
/// The largest phase step of one sample, in turns (1.3 rad: inside the rotation's Taylor range).
pub const MAX_STEP: f32 = 0.207;

const LANES: usize = 4;
const TAU: f32 = core::f32::consts::TAU;
const LOG2_E: f32 = core::f32::consts::LOG2_E;

/// A complex number as (re, im).
pub type Cx = (f32, f32);

/// What one sample of a swarm needs, set by the engine at control rate.
#[derive(Clone, Copy, Debug)]
pub struct Drive {
    /// The note's frequency, turns per sample.
    pub inc: f32,
    /// Coupling, turns per sample.
    pub k: f32,
    /// Cluster harmonic 1..=4.
    pub m: usize,
    /// e^{-iα}: the twist.
    pub twist: Cx,
    /// Phase noise per sample: the standard deviation, turns.
    pub noise: f32,
    /// Inertia: the frequency's one-pole factor (1 = none).
    pub beta: f32,
    /// Pulse sharpness κ·log2(e) (the von Mises pulse is 2^(κ' (cos − 1))).
    pub kappa2: f32,
}

impl Default for Drive {
    fn default() -> Self {
        Self {
            inc: 0.0,
            k: 0.0,
            m: 1,
            twist: (1.0, 0.0),
            noise: 0.0,
            beta: 1.0,
            kappa2: 1.0,
        }
    }
}

#[derive(Clone, Debug)]
pub struct Swarm {
    c: [f32; N],
    s: [f32; N],
    /// Frequency, turns per sample.
    vel: [f32; N],
    /// Fixed standard normal deviate of each oscillator (its place in the spread).
    dev: [f32; N],
    /// 2^(spread · dev / 1200) for the current spread.
    ratio: [f32; N],
    spread_cents: f32,
    /// Stereo gains.
    pub pan_l: [f32; N],
    pub pan_r: [f32; N],
    pan_pos: [f32; N],
    width: f32,
    noise: [u32; N],
    /// Mean fields ⟨e^{2πihθ}⟩ for h = 0..=MAX_H, from the phases before this sample's
    /// step (index 0 unused). Only harmonics up to `fields_to` are current.
    pub z: [Cx; MAX_H + 1],
    fields_to: usize,
    /// Bond fields B_p (turns per sample) from other voices, p = 1..=MAX_H.
    pub bond: [Cx; MAX_H + 1],
    /// Highest p with a bond field (0: none).
    pub bond_to: usize,
    /// Highest harmonic other voices read from `z` (bond exports).
    pub export_to: usize,
    // Per-harmonic phasors of every oscillator this sample (row h-1 = harmonic h).
    hc: [[f32; N]; MAX_H],
    hs: [[f32; N]; MAX_H],
}

/// Standard normal quantile (Acklam's rational approximation, |error| < 1.2e-9).
fn normal_quantile(p: f64) -> f64 {
    const A: [f64; 6] = [
        -3.969_683_028_665_376e1,
        2.209_460_984_245_205e2,
        -2.759_285_104_469_687e2,
        1.383_577_518_672_69e2,
        -3.066_479_806_614_716e1,
        2.506_628_277_459_239,
    ];
    const B: [f64; 5] = [
        -5.447_609_879_822_406e1,
        1.615_858_368_580_409e2,
        -1.556_989_798_598_866e2,
        6.680_131_188_771_972e1,
        -1.328_068_155_288_572e1,
    ];
    const C: [f64; 6] = [
        -7.784_894_002_430_293e-3,
        -3.223_964_580_411_365e-1,
        -2.400_758_277_161_838,
        -2.549_732_539_343_734,
        4.374_664_141_464_968,
        2.938_163_982_698_783,
    ];
    const D: [f64; 4] = [
        7.784_695_709_041_462e-3,
        3.224_671_290_700_398e-1,
        2.445_134_137_142_996,
        3.754_408_661_907_416,
    ];
    let tail = |q: f64| {
        (((((C[0] * q + C[1]) * q + C[2]) * q + C[3]) * q + C[4]) * q + C[5])
            / ((((D[0] * q + D[1]) * q + D[2]) * q + D[3]) * q + 1.0)
    };
    if p < 0.02425 {
        tail(libm::sqrt(-2.0 * libm::log(p)))
    } else if p > 1.0 - 0.02425 {
        -tail(libm::sqrt(-2.0 * libm::log(1.0 - p)))
    } else {
        let q = p - 0.5;
        let r = q * q;
        (((((A[0] * r + A[1]) * r + A[2]) * r + A[3]) * r + A[4]) * r + A[5]) * q
            / (((((B[0] * r + B[1]) * r + B[2]) * r + B[3]) * r + B[4]) * r + 1.0)
    }
}

/// e^{-κ} I0(κ): the mean of a von Mises pulse e^{κ(cos θ − 1)} over a period.
pub fn vm_mean(kappa: f64) -> f64 {
    if kappa < 12.0 {
        // Power series of I0.
        let (mut term, mut sum) = (1.0, 1.0);
        let q = 0.25 * kappa * kappa;
        for n in 1..60 {
            term *= q / (n * n) as f64;
            sum += term;
            if term < 1e-17 * sum {
                break;
            }
        }
        libm::exp(-kappa) * sum
    } else {
        // Asymptotic series.
        let r = 1.0 / kappa;
        (1.0 + r * (0.125 + r * (9.0 / 128.0 + r * (225.0 / 3072.0))))
            / libm::sqrt(core::f64::consts::TAU * kappa)
    }
}

impl Swarm {
    /// A swarm with its spread deviates and pans shuffled by `rng`'s draws.
    pub fn new(rng: &mut dsp::rng::Rng) -> Self {
        let mut dev = [0.0f32; N];
        let mut sq = 0.0f64;
        let q: [f64; N] = core::array::from_fn(|j| normal_quantile((j as f64 + 0.5) / N as f64));
        for x in q {
            sq += x * x;
        }
        // Exactly unit variance over the set.
        let norm = libm::sqrt(sq / N as f64);
        let order = shuffled(rng);
        for (j, &o) in order.iter().enumerate() {
            dev[j] = (q[o] / norm) as f32;
        }
        let pans = shuffled(rng);
        let pan_pos = core::array::from_fn(|j| (2.0 * pans[j] as f32 + 1.0) / N as f32 - 1.0);
        let noise = core::array::from_fn(|_| rng.next_u32() | 1);
        let mut sw = Self {
            c: [1.0; N],
            s: [0.0; N],
            vel: [0.0; N],
            dev,
            ratio: [1.0; N],
            spread_cents: 0.0,
            pan_l: [0.0; N],
            pan_r: [0.0; N],
            pan_pos,
            width: -1.0,
            noise,
            z: [(0.0, 0.0); MAX_H + 1],
            fields_to: 0,
            bond: [(0.0, 0.0); MAX_H + 1],
            bond_to: 0,
            export_to: 0,
            hc: [[0.0; N]; MAX_H],
            hs: [[0.0; N]; MAX_H],
        };
        sw.set_width(1.0);
        sw
    }

    /// The natural spread, cents (standard deviation); recomputes the ratios on a change.
    pub fn set_spread(&mut self, cents: f32) {
        if cents == self.spread_cents {
            return;
        }
        self.spread_cents = cents;
        for j in 0..N {
            self.ratio[j] = dsp::fastmath::exp2(cents * self.dev[j] / 1200.0);
        }
        // The mean natural frequency is the note's (an exponential spread would sit sharp).
        let mean = self.ratio.iter().sum::<f32>() / N as f32;
        for r in &mut self.ratio {
            *r /= mean;
        }
    }

    /// Stereo width 0..1 (equal-power pans of the fixed positions).
    pub fn set_width(&mut self, width: f32) {
        if width == self.width {
            return;
        }
        self.width = width;
        for j in 0..N {
            let a = (self.pan_pos[j] * width + 1.0) * core::f32::consts::FRAC_PI_4;
            self.pan_l[j] = libm::cosf(a);
            self.pan_r[j] = libm::sinf(a);
        }
    }

    /// Start a note: phases scattered by `order` (0 uniform at random, 1 all at 0), and
    /// every frequency at its natural value for `inc`.
    pub fn strike(&mut self, rng: &mut dsp::rng::Rng, order: f32, inc: f32) {
        let order = order.clamp(0.0, 1.0);
        for j in 0..N {
            let th = TAU * (1.0 - order) * rng.next_f32();
            self.c[j] = libm::cosf(th);
            self.s[j] = libm::sinf(th);
            self.vel[j] = (inc * self.ratio[j]).min(MAX_INC);
        }
    }

    /// Move every frequency to its natural value for `inc` (a new note on a sounding
    /// swarm keeps the phases: the crowd is already flying).
    pub fn retune(&mut self, inc: f32) {
        for j in 0..N {
            self.vel[j] = (inc * self.ratio[j]).min(MAX_INC);
        }
    }

    /// Phase (turns, −0.5..0.5) of oscillator `j` relative to `turns`.
    pub fn rel_phase(&self, j: usize, turns: f32) -> f32 {
        let a = libm::atan2f(self.s[j], self.c[j]) / TAU - turns;
        a - libm::roundf(a)
    }

    /// The mean fields of the current phases up to harmonic `to` (and the per-oscillator
    /// harmonic phasors the step uses). Call before `step` each sample.
    pub fn fields(&mut self, to: usize) {
        let to = to.clamp(1, MAX_H);
        self.fields_to = to;
        self.hc[0] = self.c;
        self.hs[0] = self.s;
        for h in 1..to {
            let (prev_c, prev_s) = (self.hc[h - 1], self.hs[h - 1]);
            for j in 0..N {
                self.hc[h][j] = prev_c[j] * self.c[j] - prev_s[j] * self.s[j];
                self.hs[h][j] = prev_c[j] * self.s[j] + prev_s[j] * self.c[j];
            }
        }
        for h in 0..to {
            self.z[h + 1] = (mean(&self.hc[h]), mean(&self.hs[h]));
        }
    }

    /// One sample: coupling, noise, inertia, rotation; returns the pulse sum (left, right)
    /// before the DC offset and gain (the engine removes N × the pulse mean × pan sums).
    #[inline]
    pub fn step(&mut self, d: &Drive) -> (f32, f32) {
        let m = d.m.clamp(1, self.fields_to.max(1));
        let zm = self.z[m];
        // W = Z_m e^{-iα}, times k.
        let wx = d.k * (zm.0 * d.twist.0 - zm.1 * d.twist.1);
        let wy = d.k * (zm.0 * d.twist.1 + zm.1 * d.twist.0);
        // Repulsion at harmonic 1 while clustering.
        let rep = if m > 1 { d.k * REPEL } else { 0.0 };
        let (rx, ry) = (rep * self.z[1].0, rep * self.z[1].1);
        let mut pull = [0.0f32; N];
        {
            let (hc, hs) = (&self.hc[m - 1], &self.hs[m - 1]);
            for j in 0..N {
                pull[j] = wy * hc[j] - wx * hs[j] - (ry * self.c[j] - rx * self.s[j]);
            }
        }
        for p in 1..=self.bond_to.min(self.fields_to) {
            let (bx, by) = self.bond[p];
            if bx == 0.0 && by == 0.0 {
                continue;
            }
            let (hc, hs) = (&self.hc[p - 1], &self.hs[p - 1]);
            for j in 0..N {
                pull[j] += by * hc[j] - bx * hs[j];
            }
        }
        // Noise: one LCG per oscillator, uniform with the asked standard deviation.
        let namp = d.noise * 3.464_101_6 * (1.0 / 16_777_216.0);
        let mut out_l = [0.0f32; LANES];
        let mut out_r = [0.0f32; LANES];
        for b in 0..N / LANES {
            for l in 0..LANES {
                let j = b * LANES + l;
                let st = self.noise[j]
                    .wrapping_mul(1_664_525)
                    .wrapping_add(1_013_904_223);
                self.noise[j] = st;
                let u = (st >> 8) as f32 - 8_388_608.0;
                let target = d.inc * self.ratio[j] + pull[j];
                let v = self.vel[j] + d.beta * (target - self.vel[j]);
                let v = v.clamp(-MAX_INC, MAX_INC);
                self.vel[j] = v;
                // Velocity and heat together stay within the Taylor range (a hot, hard-driven
                // swarm at the top of the keyboard would otherwise leave it and diverge).
                let phi = TAU * (v + namp * u).clamp(-MAX_STEP, MAX_STEP);
                // e^{iφ} by Taylor to φ^7 (|φ| ≤ 1.3 rad: error < 2e-4).
                let p2 = phi * phi;
                let cp = 1.0 - p2 * (0.5 - p2 * (1.0 / 24.0 - p2 * (1.0 / 720.0)));
                let sp = phi * (1.0 - p2 * (1.0 / 6.0 - p2 * (1.0 / 120.0 - p2 * (1.0 / 5040.0))));
                let (c0, s0) = (self.c[j], self.s[j]);
                let c1 = c0 * cp - s0 * sp;
                let s1 = c0 * sp + s0 * cp;
                // Back onto the unit circle (one Newton step of 1/|z|).
                let g = 1.5 - 0.5 * (c1 * c1 + s1 * s1);
                let (c1, s1) = (c1 * g, s1 * g);
                self.c[j] = c1;
                self.s[j] = s1;
                let pulse = exp2_fast(d.kappa2 * (c1 - 1.0));
                out_l[l] += pulse * self.pan_l[j];
                out_r[l] += pulse * self.pan_r[j];
            }
        }
        (
            (out_l[0] + out_l[1]) + (out_l[2] + out_l[3]),
            (out_r[0] + out_r[1]) + (out_r[2] + out_r[3]),
        )
    }

    /// Σ pan_l and Σ pan_r (for the DC offset of the pulse sum).
    pub fn pan_sums(&self) -> (f32, f32) {
        (self.pan_l.iter().sum(), self.pan_r.iter().sum())
    }

    /// The order R_h = |Z_h| of the last `fields` call.
    pub fn order(&self, h: usize) -> f32 {
        let (x, y) = self.z[h.clamp(1, MAX_H)];
        libm::sqrtf(x * x + y * y)
    }

    /// The mean phase of harmonic h divided by h, turns (the swarm view's reference).
    pub fn mean_phase(&self, h: usize) -> f32 {
        let h = h.clamp(1, MAX_H);
        let (x, y) = self.z[h];
        libm::atan2f(y, x) / TAU / h as f32
    }

    /// Mean frequency of the oscillators, turns per sample.
    pub fn mean_freq(&self) -> f32 {
        self.vel.iter().sum::<f32>() / N as f32
    }
}

/// 2^x for x ≤ 0 down to −126 (a pulse's tail): `dsp::fastmath::exp2` without the
/// upper clamp's branch cost.
#[inline]
fn exp2_fast(x: f32) -> f32 {
    dsp::fastmath::exp2(x.max(-126.0))
}

#[inline]
fn mean(a: &[f32; N]) -> f32 {
    let mut acc = [0.0f32; LANES];
    for b in 0..N / LANES {
        for l in 0..LANES {
            acc[l] += a[b * LANES + l];
        }
    }
    ((acc[0] + acc[1]) + (acc[2] + acc[3])) / N as f32
}

/// 0..N in an order shuffled by `rng` (Fisher–Yates).
fn shuffled(rng: &mut dsp::rng::Rng) -> [usize; N] {
    let mut o: [usize; N] = core::array::from_fn(|j| j);
    for i in (1..N).rev() {
        let k = (rng.next_u32() as usize) % (i + 1);
        o.swap(i, k);
    }
    o
}

/// κ (pulse sharpness) for a pulse width of `w` turns (the Gaussian's standard
/// deviation near its peak: 1/√κ radians).
pub fn kappa_for_width(w_turns: f32) -> f32 {
    let w = (TAU * w_turns).max(1e-6);
    1.0 / (w * w)
}

/// The von Mises pulse's κ·log2(e) for `Drive::kappa2`.
pub fn kappa2(kappa: f32) -> f32 {
    kappa * LOG2_E
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quantiles_are_symmetric_with_unit_variance() {
        let mut rng = dsp::rng::Rng::new(3);
        let s = Swarm::new(&mut rng);
        let mean: f32 = s.dev.iter().sum::<f32>() / N as f32;
        let var: f32 = s.dev.iter().map(|d| d * d).sum::<f32>() / N as f32;
        assert!(mean.abs() < 1e-5, "{mean}");
        assert!((var - 1.0).abs() < 1e-4, "{var}");
        assert!((normal_quantile(0.975) - 1.959_964).abs() < 1e-5);
    }

    #[test]
    fn vm_mean_matches_the_integral() {
        for &k in &[0.5f64, 3.0, 11.9, 12.1, 80.0, 3000.0] {
            let n = 200_000;
            let num: f64 = (0..n)
                .map(|i| {
                    libm::exp(k * (libm::cos(core::f64::consts::TAU * i as f64 / n as f64) - 1.0))
                })
                .sum::<f64>()
                / n as f64;
            let rel = (vm_mean(k) - num).abs() / num;
            assert!(rel < 1e-4, "κ {k}: {} vs {num}", vm_mean(k));
        }
    }

    /// Identical oscillators scattered at random fall into step under any coupling.
    #[test]
    fn identical_oscillators_lock() {
        let mut rng = dsp::rng::Rng::new(9);
        let mut s = Swarm::new(&mut rng);
        s.set_spread(0.0);
        s.strike(&mut rng, 0.0, 0.01);
        s.fields(1);
        assert!(s.order(1) < 0.5);
        let d = Drive {
            inc: 0.01,
            k: 0.001,
            ..Drive::default()
        };
        for _ in 0..48_000 {
            s.fields(1);
            s.step(&d);
        }
        assert!(s.order(1) > 0.99, "{}", s.order(1));
        // Unit phasors stay unit.
        for j in 0..N {
            let r = s.c[j] * s.c[j] + s.s[j] * s.s[j];
            assert!((r - 1.0).abs() < 1e-4, "{r}");
        }
    }
}
