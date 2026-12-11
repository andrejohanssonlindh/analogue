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

    /// Advances one sample at frequency `f_hz` (effective, Hz) and PWM voltage `pw_v`,
    /// and returns the band-limited outputs `LATENCY` samples late.
    #[inline]
    pub fn step(&mut self, f_hz: f32, pw_v: f32) -> OscOut {
        let dp = (f_hz * self.inv_fs).clamp(0.0, MAX_DP);
        let p0 = self.phase;
        let w0 = self.w;
        let w1 = pw_v / PW_FULL_V;
        let dw = w1 - w0;
        let mut p1 = p0 + dp;
        let tri_ds = 2.0 * 2.0 * TRI_PEAK_V * dp; // slope change, volts per sample

        // Triangle corner at p = 1/2 (cannot coincide with a reset when dp < 1/2).
        if p0 < 0.5 && p1 >= 0.5 {
            let x = (0.5 - p0) / dp;
            self.tri.add_corner(1.0 - x, tri_ds);
        }

        // Pulse: state s(x) = p(x) < w(x) on each side of a possible reset.
        let cross = |p_start: f32| {
            let den = dp - dw;
            if den.abs() > 1e-12 {
                (w0 - p_start) / den
            } else {
                1.0
            }
        };
        let mut high = self.high;

        if p1 >= 1.0 {
            let xw = (1.0 - p0) / dp;
            let w_at = w0 + xw * dw;
            // Before the reset.
            let pre_end = w_at > 1.0;
            edge(
                &mut self.pulse,
                &mut high,
                cross(p0).clamp(0.0, xw),
                pre_end,
            );
            // The reset itself.
            self.saw.add_step(1.0 - xw, -SAW_PEAK_V);
            self.tri.add_corner(1.0 - xw, -tri_ds);
            edge(&mut self.pulse, &mut high, xw, w_at > 0.0);
            // After the reset.
            p1 -= 1.0;
            let end = p1 < w1;
            edge(
                &mut self.pulse,
                &mut high,
                cross(p0 - 1.0).clamp(xw, 1.0),
                end,
            );
        } else {
            let end = p1 < w1;
            edge(&mut self.pulse, &mut high, cross(p0), end);
        }

        self.phase = p1;
        self.w = w1;
        self.high = high;
        let s = p1;
        OscOut {
            saw: self.saw.process(s * SAW_PEAK_V),
            tri: self.tri.process((2.0 * s - 1.0).abs() * TRI_PEAK_V),
            pulse: self.pulse.process(if high { PULSE_HIGH_V } else { 0.0 }),
        }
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
}
