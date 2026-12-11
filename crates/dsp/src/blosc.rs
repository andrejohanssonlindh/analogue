//! Band-limited CEM3340 core (P4.3-P4.5): the naive shapes of `osc` plus BLEP/BLAMP
//! corrections at the exact fractional time of every discontinuity.
//!
//! Events per sample interval (phase p from 0 to 1, increment dp = f/fs):
//! - saw reset at p = 1: step of -`SAW_PEAK_V`; triangle corner (slope +10 -> -10 V per
//!   unit phase); pulse rising edge when the threshold is above 0;
//! - triangle corner at p = 1/2 (slope -10 -> +10 V per unit phase);
//! - pulse falling edge where p crosses the PW threshold w (both may move within the
//!   sample: linear in time).
//!
//! Hard sync (P4.7, D-011): `step_sync` resets the phase at a fractional time given by
//! the master's `last_reset`; the saw, triangle (value and slope) and pulse jumps get
//! BLEP/BLAMP corrections at that time.
//!
//! The finite reset of D-014 (well under a microsecond) is treated as an instant step
//! here: its spectral effect is far above the audio band. Its effect on pitch is kept,
//! because callers pass the effective frequency (`osc::effective_hz`).

use crate::blep::{Bandlimiter, MinBlep, PolyBlep2};
use crate::osc::{OscOut, PULSE_HIGH_V, PW_FULL_V, SAW_PEAK_V, TRI_PEAK_V};
use crate::oversample::{Factor, Oversampler};

/// The voice oscillator's band-limiting method, chosen in D-015 (P4.6): minimum-phase
/// BLEP/BLAMP tables. The other candidates stay for comparison reports.
pub type VoiceOsc = BlOsc<MinBlep>;

/// Highest phase increment per sample (keeps every interval to at most one reset).
pub const MAX_DP: f32 = 0.45;

/// Band-limited oscillator using corrector `B` for each of the three outputs.
#[derive(Clone, Debug)]
pub struct BlOsc<B: Bandlimiter> {
    inv_fs: f32,
    phase: f32,
    w: f32,
    high: bool,
    reset_at: Option<f32>,
    /// Phase increment at the previous sample (NaN before the first step).
    dp_prev: f32,
    /// Rounding error of the phase accumulator, carried into the next advance (TwoSum):
    /// keeps LFO-rate pitch exact in f32 (P4.9).
    comp: f32,
    saw: B,
    tri: B,
    pulse: B,
}

impl<B: Bandlimiter + Default> BlOsc<B> {
    /// `start_phase` in [0, 1); `pw_v` the initial PWM voltage.
    pub fn new(sample_rate: f32, start_phase: f32, pw_v: f32) -> Self {
        let phase = start_phase - libm::floorf(start_phase);
        let w = pw_v / PW_FULL_V;
        Self {
            inv_fs: 1.0 / sample_rate,
            phase,
            w,
            high: phase < w,
            reset_at: None,
            dp_prev: f32::NAN,
            comp: 0.0,
            saw: B::default(),
            tri: B::default(),
            pulse: B::default(),
        }
    }
}

impl<B: Bandlimiter> BlOsc<B> {
    pub const LATENCY: usize = B::LATENCY;

    pub fn phase(&self) -> f32 {
        self.phase
    }

    /// Fraction (0, 1] of the last sample interval at which the saw reset, if it did:
    /// the sync source for another oscillator (D-011).
    pub fn last_reset(&self) -> Option<f32> {
        self.reset_at
    }

    /// Advances one sample at frequency `f_hz` (effective, Hz) and PWM voltage `pw_v`,
    /// and returns the band-limited outputs `LATENCY` samples late.
    #[inline]
    pub fn step(&mut self, f_hz: f32, pw_v: f32) -> OscOut {
        self.step_sync(f_hz, pw_v, None)
    }

    /// As [`step`](Self::step), with hard sync: `Some(x)` forces the phase to 0 at
    /// fraction `x` of this sample interval (P4.7, D-011), with BLEP/BLAMP corrections
    /// for the jumps it causes.
    #[inline]
    pub fn step_sync(&mut self, f_hz: f32, pw_v: f32, sync: Option<f32>) -> OscOut {
        self.step_full(f_hz, pw_v, sync, &[])
    }

    /// The general step (P4.8). The frequency is piecewise linear in time: from the
    /// previous sample's value, through the breakpoints in `breaks` (sorted by time; each
    /// gives the frequency just before and just after it), to `f_hz` at this sample. A
    /// breakpoint with a jump (an FM source with a discontinuity: OSC B saw reset or
    /// pulse edge through poly-mod) puts a slope corner into the waveforms, corrected
    /// with BLAMP at its exact time; one without a jump (an FM source's own corner) only
    /// places the change of slope exactly. `sync` as in `step_sync`.
    #[inline]
    pub fn step_full(
        &mut self,
        f_hz: f32,
        pw_v: f32,
        sync: Option<f32>,
        breaks: &[FmBreak],
    ) -> OscOut {
        let inv_fs = self.inv_fs;
        let rate = |f: f32| (f * inv_fs).clamp(0.0, MAX_DP);
        let dp = rate(f_hz);
        let mut r = if self.dp_prev.is_nan() {
            dp
        } else {
            self.dp_prev
        };
        let w0 = self.w;
        let w1 = pw_v / PW_FULL_V;
        let dw = w1 - w0;
        self.dp_prev = dp;
        self.reset_at = None;

        let mut x = 0.0f32;
        let mut sync = sync.map(|s| s.clamp(0.0, 1.0));
        for k in 0..=breaks.len() {
            let (xe, re, next) = match breaks.get(k) {
                Some(b) => (b.x.clamp(x, 1.0), rate(b.before_hz), rate(b.after_hz)),
                None => (1.0, dp, dp),
            };
            let iv = Interval::linear(x, r, xe, re, w0, dw);
            match sync {
                Some(xs) if xs <= xe => {
                    let xs = xs.max(x);
                    self.advance(&iv, x, xs);
                    self.hard_reset(&iv, xs);
                    self.advance(&iv, xs, xe);
                    sync = None;
                }
                _ => self.advance(&iv, x, xe),
            }
            let jd = next - re;
            if k < breaks.len() && jd != 0.0 {
                let d = 1.0 - xe;
                self.saw.add_corner(d, SAW_PEAK_V * jd);
                let dir = if self.phase < 0.5 { -1.0 } else { 1.0 };
                self.tri.add_corner(d, dir * 2.0 * TRI_PEAK_V * jd);
            }
            x = xe;
            r = next;
        }

        self.w = w1;
        let s = self.phase;
        OscOut {
            saw: self.saw.process(s * SAW_PEAK_V),
            tri: self.tri.process((2.0 * s - 1.0).abs() * TRI_PEAK_V),
            pulse: self
                .pulse
                .process(if self.high { PULSE_HIGH_V } else { 0.0 }),
        }
    }

    /// Runs the phase from interval fraction `x0` to `x1`, registering every event.
    #[inline]
    fn advance(&mut self, iv: &Interval, x0: f32, x1: f32) {
        let ps = self.phase;
        let base = iv.phi(x0);
        let delta = iv.phi(x1) - base + self.comp;
        let sum = ps + delta;
        // TwoSum: the part of `delta` the f32 sum dropped.
        let bb = sum - ps;
        self.comp = (ps - (sum - bb)) + (delta - bb);
        let pe = sum.max(0.0);
        // Time in [lo, hi] at which the phase (counted from `p_ref` at x0) reaches w(x).
        let pulse_x =
            |p_ref: f32, lo: f32, hi: f32| iv.root(iv.a - iv.dw, iv.w0 - p_ref + base, lo, hi);

        // Triangle corner at p = 1/2 (cannot share a segment with a reset: dp < 1/2).
        if ps < 0.5 && pe >= 0.5 {
            let x = iv.root(iv.a, 0.5 - ps + base, x0, x1);
            self.tri.add_corner(1.0 - x, 4.0 * TRI_PEAK_V * iv.rate(x));
        }
        if pe >= 1.0 {
            let xw = iv.root(iv.a, 1.0 - ps + base, x0, x1);
            let w_at = iv.w0 + xw * iv.dw;
            // Before the reset, then the reset, then after it.
            let x = pulse_x(ps, x0, xw);
            edge(&mut self.pulse, &mut self.high, x, w_at > 1.0);
            self.saw.add_step(1.0 - xw, -SAW_PEAK_V);
            self.tri
                .add_corner(1.0 - xw, -4.0 * TRI_PEAK_V * iv.rate(xw));
            edge(&mut self.pulse, &mut self.high, xw, w_at > 0.0);
            self.reset_at = Some(xw);
            let p_end = pe - 1.0;
            let x = pulse_x(ps - 1.0, xw, x1);
            edge(
                &mut self.pulse,
                &mut self.high,
                x,
                p_end < iv.w0 + x1 * iv.dw,
            );
            self.phase = p_end;
        } else {
            let x = pulse_x(ps, x0, x1);
            edge(&mut self.pulse, &mut self.high, x, pe < iv.w0 + x1 * iv.dw);
            self.phase = pe;
        }
    }

    /// Hard sync at interval fraction `xs`: phase to 0 with the jumps it causes.
    #[inline]
    fn hard_reset(&mut self, iv: &Interval, xs: f32) {
        let p = self.phase;
        let d = 1.0 - xs;
        self.saw.add_step(d, -SAW_PEAK_V * p);
        // Triangle: value jumps to its peak and the slope turns downward.
        let tri_now = (2.0 * p - 1.0).abs() * TRI_PEAK_V;
        self.tri.add_step(d, TRI_PEAK_V - tri_now);
        let slope = 2.0 * TRI_PEAK_V * iv.rate(xs);
        let before = if p < 0.5 { -slope } else { slope };
        self.tri.add_corner(d, -slope - before);
        edge(
            &mut self.pulse,
            &mut self.high,
            xs,
            iv.w0 + xs * iv.dw > 0.0,
        );
        self.phase = 0.0;
        self.comp = 0.0;
    }
}

/// A breakpoint of the frequency trajectory at interval fraction `x` (P4.8): frequency
/// just before and just after it, Hz (equal for a corner, different for a jump).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FmBreak {
    pub x: f32,
    pub before_hz: f32,
    pub after_hz: f32,
}

/// A piece of a sample interval: phase increment linear in the interval fraction x
/// (rate(x) = a + 2 b x, first-order hold between samples and breakpoints), so the phase
/// is quadratic in x and its slope continuous across samples under FM (P4.8, D-016).
struct Interval {
    a: f32,
    b: f32,
    w0: f32,
    dw: f32,
}

impl Interval {
    /// The interval piece from `x0` to `x1` with phase increment moving linearly from
    /// `r0` to `r1` (absolute coordinates: rate(x) = a + 2 b x).
    #[inline]
    fn linear(x0: f32, r0: f32, x1: f32, r1: f32, w0: f32, dw: f32) -> Self {
        let span = x1 - x0;
        let b = if span > 1e-6 {
            0.5 * (r1 - r0) / span
        } else {
            0.0
        };
        Self {
            a: r0 - 2.0 * b * x0,
            b,
            w0,
            dw,
        }
    }

    /// Phase advance from the start of the interval to fraction `x`.
    #[inline]
    fn phi(&self, x: f32) -> f32 {
        (self.a + self.b * x) * x
    }

    /// Phase increment per sample at fraction `x`.
    #[inline]
    fn rate(&self, x: f32) -> f32 {
        self.a + 2.0 * self.b * x
    }

    /// Smallest root in [lo, hi] of b x^2 + c x - k = 0 (clamped into the range).
    #[inline]
    fn root(&self, c: f32, k: f32, lo: f32, hi: f32) -> f32 {
        let b = self.b;
        let x = if b.abs() < 1e-9 {
            if c.abs() > 1e-12 { k / c } else { hi }
        } else {
            let disc = c * c + 4.0 * b * k;
            if disc < 0.0 {
                hi
            } else {
                // Stable pair: q = -(c + sign(c) sqrt) / 2, roots q / b and -k / q.
                let sq = libm::sqrtf(disc);
                let q = -0.5 * (c + if c >= 0.0 { sq } else { -sq });
                let r1 = q / b;
                let r2 = if q != 0.0 { -k / q } else { r1 };
                let (r_lo, r_hi) = if r1 < r2 { (r1, r2) } else { (r2, r1) };
                if r_lo >= lo - 1e-6 { r_lo } else { r_hi }
            }
        };
        x.clamp(lo, hi)
    }
}

/// Candidate C (P4.5): the oscillator at twice the sample rate with 2-point polyBLEP
/// corrections, decimated by the halfband stage of `oversample` (stopband >= 100 dB from
/// 30 kHz). Latency: 0.5 sample (polyBLEP at 2x) plus the decimator's group delay.
pub struct Os2Osc {
    osc: BlOsc<PolyBlep2>,
    down: [Oversampler; 3],
}

impl Os2Osc {
    pub fn new(sample_rate: f32, start_phase: f32, pw_v: f32) -> Self {
        Self {
            osc: BlOsc::new(2.0 * sample_rate, start_phase, pw_v),
            down: [
                Oversampler::new(Factor::X2),
                Oversampler::new(Factor::X2),
                Oversampler::new(Factor::X2),
            ],
        }
    }

    /// Output delay in base-rate samples.
    pub fn latency(&self) -> f32 {
        0.5 * PolyBlep2::LATENCY as f32 + self.down[0].down_latency()
    }

    /// One base-rate sample: two oscillator steps at 2x, then decimation.
    #[inline]
    pub fn step(&mut self, f_hz: f32, pw_v: f32) -> OscOut {
        let a = self.osc.step(f_hz, pw_v);
        let b = self.osc.step(f_hz, pw_v);
        let mut out = [0.0f32; 3];
        for (i, (x, y)) in [(a.saw, b.saw), (a.tri, b.tri), (a.pulse, b.pulse)]
            .into_iter()
            .enumerate()
        {
            self.down[i].downsample(&[x, y], &mut out[i..i + 1]);
        }
        OscOut {
            saw: out[0],
            tri: out[1],
            pulse: out[2],
        }
    }
}

/// Registers a pulse edge at interval fraction `x` if the state changes to `now_high`.
#[inline]
fn edge<B: Bandlimiter>(pulse: &mut B, high: &mut bool, x: f32, now_high: bool) {
    if now_high != *high {
        let h = if now_high {
            PULSE_HIGH_V
        } else {
            -PULSE_HIGH_V
        };
        pulse.add_step(1.0 - x.clamp(0.0, 1.0), h);
        *high = now_high;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::blep::PolyBlep4;
    use crate::osc::NaiveOsc;

    const FS: f32 = 48_000.0;

    #[test]
    fn low_frequency_matches_naive_away_from_edges() {
        let mut bl: BlOsc<PolyBlep4> = BlOsc::new(FS, 0.1, 2.5);
        let mut nv = NaiveOsc::new(FS, 0.0, 0.1);
        let lat = BlOsc::<PolyBlep4>::LATENCY;
        let naive: Vec<OscOut> = (0..2000).map(|_| nv.step(50.0, 2.5)).collect();
        let blv: Vec<OscOut> = (0..2000).map(|_| bl.step(50.0, 2.5)).collect();
        // bl's output n is the naive phase after n - lat + 1 steps; naive's output n is
        // the phase after n steps. Compare where no edge is within 3 samples.
        let mut compared = 0;
        for n in 10..1990 {
            let a = blv[n];
            let b = naive[n - lat + 1];
            let near = |m: usize| {
                (m - 3..=m + 3).any(|k| (naive[k].saw - naive[k + 1].saw).abs() > 1.0)
                    || (m - 3..=m + 3).any(|k| naive[k].pulse != naive[k + 1].pulse)
                    || (m - 3..=m + 3).any(|k| {
                        let s0 = naive[k].tri - naive[k - 1].tri;
                        let s1 = naive[k + 1].tri - naive[k].tri;
                        s0.signum() != s1.signum()
                    })
            };
            if near(n - lat + 1) {
                continue;
            }
            assert!((a.saw - b.saw).abs() < 1e-3, "{n}: {} {}", a.saw, b.saw);
            assert!((a.tri - b.tri).abs() < 1e-3, "{n}");
            assert!((a.pulse - b.pulse).abs() < 1e-3, "{n}");
            compared += 1;
        }
        assert!(compared > 1800);
    }

    #[test]
    fn means_and_bounds() {
        let mut bl: BlOsc<PolyBlep4> = BlOsc::new(FS, 0.0, 1.0);
        let n = 48_000;
        let (mut saw, mut tri, mut pulse) = (0.0f64, 0.0f64, 0.0f64);
        for _ in 0..n {
            let o = bl.step(441.0, 1.0);
            assert!(o.saw.is_finite() && o.saw > -1.0 && o.saw < 11.0);
            saw += o.saw as f64;
            tri += o.tri as f64;
            pulse += o.pulse as f64;
        }
        let n = n as f64;
        assert!((saw / n - 5.0).abs() < 0.02, "{}", saw / n);
        assert!((tri / n - 2.5).abs() < 0.02);
        assert!((pulse / n - 0.2 * PULSE_HIGH_V as f64).abs() < 0.05);
    }

    #[test]
    fn pulse_width_modulation_keeps_duty() {
        // Slowly swept PW still gives the expected average duty.
        let mut bl: BlOsc<PolyBlep4> = BlOsc::new(FS, 0.0, 2.5);
        let n = 96_000;
        let mut acc = 0.0f64;
        for i in 0..n {
            let pw = 2.5 + 1.5 * libm::sinf(i as f32 * 0.0007);
            acc += bl.step(523.0, pw).pulse as f64;
        }
        let duty = acc / n as f64 / PULSE_HIGH_V as f64;
        assert!((duty - 0.5).abs() < 0.03, "{duty}");
    }

    #[test]
    fn dc_pulse_has_no_edges() {
        for pw in [0.0f32, 6.0] {
            let mut bl: BlOsc<PolyBlep4> = BlOsc::new(FS, 0.3, pw);
            for _ in 0..4 {
                bl.step(1000.0, pw);
            }
            let first = bl.step(1000.0, pw).pulse;
            for _ in 0..1000 {
                assert!((bl.step(1000.0, pw).pulse - first).abs() < 1e-6);
            }
        }
    }

    #[test]
    fn os2_matches_mean_and_latency() {
        let mut o = Os2Osc::new(FS, 0.0, 2.5);
        assert!((o.latency() - 14.0).abs() < 1e-6, "{}", o.latency());
        let n = 48_000;
        let mut saw = 0.0f64;
        for _ in 0..n {
            saw += o.step(441.0, 2.5).saw as f64;
        }
        assert!((saw / n as f64 - 5.0).abs() < 0.02);
    }

    fn synced(ratio: f32, f: f32, n: usize) -> Vec<OscOut> {
        let mut m: VoiceOsc = BlOsc::new(FS, 0.0, 2.5);
        let mut s: VoiceOsc = BlOsc::new(FS, 0.0, 2.5);
        (0..n)
            .map(|_| {
                m.step(f, 2.5);
                s.step_sync(ratio * f, 2.5, m.last_reset())
            })
            .collect()
    }

    #[test]
    fn sync_at_integer_ratio_equals_free_running() {
        let a = synced(2.0, 441.0, 600);
        let mut free: VoiceOsc = BlOsc::new(FS, 0.0, 2.5);
        for (n, o) in a.iter().enumerate() {
            let b = free.step(882.0, 2.5);
            // The free-running reference drifts against the master by f32 rounding.
            assert!((o.saw - b.saw).abs() < 1e-2, "{n}: {} {}", o.saw, b.saw);
            assert!((o.tri - b.tri).abs() < 1e-2, "{n}");
            assert!((o.pulse - b.pulse).abs() < 2e-2, "{n}");
        }
    }

    #[test]
    fn synced_output_repeats_with_the_master_period() {
        // Master 480 Hz = 100 samples; slave 1.7x. After settling, x[n] = x[n + 100].
        let v = synced(1.7, 480.0, 2000);
        for n in 1000..1800 {
            assert!((v[n].saw - v[n + 100].saw).abs() < 1e-3, "{n}");
            assert!((v[n].tri - v[n + 100].tri).abs() < 1e-3, "{n}");
            assert!((v[n].pulse - v[n + 100].pulse).abs() < 1e-3, "{n}");
        }
    }

    /// No runaway. Wide bounds: the minimum-phase kernel overshoots each jump by about
    /// 18 % (D-015), and at high slave rates the ringing of successive jumps overlaps
    /// (spectrally clean: reports/osc-sync.json).
    #[test]
    fn synced_levels_stay_in_range() {
        for ratio in [1.5f32, 3.7, 7.9] {
            for o in synced(ratio, 1000.0, 20_000).iter().skip(100) {
                assert!(o.saw > -5.0 && o.saw < 15.0, "{ratio}: {}", o.saw);
                assert!(o.tri > -5.0 && o.tri < 10.0, "{ratio}: {}", o.tri);
                assert!(o.pulse > -7.0 && o.pulse < 20.0, "{ratio}: {}", o.pulse);
            }
        }
    }

    #[test]
    fn exponential_fm_sets_the_average_frequency() {
        // Carrier 2^(d * m) with m a +-1 square at 100 Hz: half the time f*2^d, half f/2^d.
        let (f, d) = (1000.0f32, 0.5f32);
        let mut c: VoiceOsc = BlOsc::new(FS, 0.0, 2.5);
        let mut resets = 0usize;
        for n in 0..48_000 {
            let m = if (n / 240) % 2 == 0 { 1.0 } else { -1.0 };
            c.step(f * libm::exp2f(d * m), 2.5);
            resets += c.last_reset().is_some() as usize;
        }
        let expect = 0.5 * f * (libm::exp2f(d) + libm::exp2f(-d));
        assert!(
            (resets as f32 - expect).abs() <= 1.0,
            "{resets} vs {expect}"
        );
    }

    #[test]
    fn frequency_ramp_counts_the_integral() {
        // dp ramps linearly; resets = integral of the frequency.
        let mut c: VoiceOsc = BlOsc::new(FS, 0.0, 2.5);
        let mut resets = 0usize;
        let n = 48_000;
        for i in 0..n {
            let f = 200.0 + 1800.0 * i as f32 / n as f32;
            c.step(f, 2.5);
            resets += c.last_reset().is_some() as usize;
        }
        assert!((resets as f32 - 1100.0).abs() <= 1.0, "{resets}");
    }

    #[test]
    fn breakpoint_jump_advances_the_exact_phase() {
        // Previous rate 1000 Hz; in this sample a jump at x = 0.3 to 3000 Hz.
        let mut c: BlOsc<crate::blep::NoBlep> = BlOsc::new(FS, 0.0, 2.5);
        c.step(1000.0, 2.5);
        let p0 = c.phase();
        let brk = [FmBreak {
            x: 0.3,
            before_hz: 1000.0,
            after_hz: 3000.0,
        }];
        c.step_full(3000.0, 2.5, None, &brk);
        let expect = (0.3 * 1000.0 + 0.7 * 3000.0) / FS;
        assert!((c.phase() - p0 - expect).abs() < 1e-6, "{}", c.phase() - p0);
    }
}
