//! CEM3340 oscillator core: naive (not band-limited) reference waveforms (P4.2).
//!
//! Output levels follow the chip, in volts: saw 0..+10 V, triangle 0..+5 V [S5 p2], pulse
//! 0 V low (pull-down to ground) and `PULSE_HIGH_V` high (about 1.5 V below +15 V)
//! [S5 p2; SD431]. Pulse width: 0 V at the PWM input = 0 %, +5 V = 100 % [S5 p2].
//!
//! The core is a ramp with a finite reset (D-014): each cycle is the ramp time `1/f_conv`
//! (the converter frequency, see `expconv`) plus a reset time during which the saw falls
//! linearly to 0. The reset time models the comparator delay that flattens the top octaves
//! [S5 p4], so the effective frequency is `1 / (1/f_conv + t_reset)`. At slop 0 the reset is
//! instant. The triangle is the folded saw and the pulse a comparator on the saw (D-014).
//!
//! [`NaiveOsc`] samples these shapes directly. It aliases and exists as the reference
//! for shape tests and for the band-limited candidates (P4.3-P4.5). It keeps phase in f64.

use crate::rng::ToleranceProfile;

/// Saw peak, volts [S5 p2].
pub const SAW_PEAK_V: f32 = 10.0;
/// Triangle peak, volts [S5 p2].
pub const TRI_PEAK_V: f32 = 5.0;
/// Pulse high level: about 1.5 V below the +15 V supply [S5 p2].
pub const PULSE_HIGH_V: f32 = 13.5;
/// PWM input voltage for 100 % pulse width [S5 p2].
pub const PW_FULL_V: f32 = 5.0;

/// Reset time at slop 1, seconds (D-014, provisional).
pub const RESET_TIME_S: f32 = 0.6e-6;
/// Spread of the reset time, fraction of nominal.
pub const RESET_SPREAD: f32 = 0.2;
/// Tolerance-profile slots for the reset time: [OSC A, OSC B].
pub const SLOTS: [usize; 2] = [8, 9];

/// Reset time for oscillator `osc` (0 = A, 1 = B) of a voice at the given slop.
pub fn reset_time(profile: &ToleranceProfile, osc: usize, slop: f32) -> f32 {
    slop * RESET_TIME_S * (1.0 + profile.offset(SLOTS[osc.min(1)], RESET_SPREAD)).max(0.0)
}

/// Frequency of the full cycle (ramp + reset) for a converter frequency.
#[inline]
pub fn effective_hz(f_conv: f32, reset_s: f32) -> f32 {
    if f_conv <= 0.0 {
        return 0.0;
    }
    f_conv / (1.0 + f_conv * reset_s)
}

/// One sample of the three chip outputs, volts.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct OscOut {
    pub saw: f32,
    pub tri: f32,
    pub pulse: f32,
}

/// Normalised saw (0..1) at cycle phase `p` in [0, 1), with the ramp taking `ramp` of the
/// cycle and the reset the rest.
#[inline]
fn saw_at(p: f64, ramp: f64) -> f64 {
    if p < ramp {
        p / ramp
    } else {
        (1.0 - p) / (1.0 - ramp)
    }
}

/// Chip outputs for a normalised saw value `s` (0..1) and PWM voltage.
#[inline]
pub fn shapes(s: f32, pw_v: f32) -> OscOut {
    let threshold = pw_v / PW_FULL_V;
    OscOut {
        saw: s * SAW_PEAK_V,
        tri: (2.0 * s - 1.0).abs() * TRI_PEAK_V,
        pulse: if s < threshold { PULSE_HIGH_V } else { 0.0 },
    }
}

/// Naive (aliasing) oscillator core.
#[derive(Clone, Debug)]
pub struct NaiveOsc {
    inv_fs: f64,
    reset_s: f64,
    phase: f64,
}

impl NaiveOsc {
    /// `start_phase` in [0, 1); `reset_s` from [`reset_time`] (0 = instant reset).
    pub fn new(sample_rate: f32, reset_s: f32, start_phase: f32) -> Self {
        Self {
            inv_fs: 1.0 / sample_rate as f64,
            reset_s: reset_s as f64,
            phase: start_phase as f64 - libm::floor(start_phase as f64),
        }
    }

    pub fn phase(&self) -> f64 {
        self.phase
    }

    /// Outputs at the current phase, then advances by one sample at converter frequency
    /// `f_conv` (Hz) with PWM voltage `pw_v`.
    #[inline]
    pub fn step(&mut self, f_conv: f32, pw_v: f32) -> OscOut {
        let f = f_conv.max(0.0) as f64;
        let ramp = 1.0 / (1.0 + f * self.reset_s);
        let out = shapes(saw_at(self.phase, ramp) as f32, pw_v);
        self.phase += f * ramp * self.inv_fs;
        self.phase -= libm::floor(self.phase);
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FS: f32 = 48_000.0;

    fn render(osc: &mut NaiveOsc, f: f32, pw: f32, n: usize) -> Vec<OscOut> {
        (0..n).map(|_| osc.step(f, pw)).collect()
    }

    #[test]
    fn levels_and_means() {
        // 100 Hz divides 48 kHz: 480 samples per cycle, exact means.
        let mut o = NaiveOsc::new(FS, 0.0, 0.0);
        let v = render(&mut o, 100.0, 2.5, 4800);
        let max = |g: fn(&OscOut) -> f32| v.iter().map(g).fold(f32::MIN, f32::max);
        let min = |g: fn(&OscOut) -> f32| v.iter().map(g).fold(f32::MAX, f32::min);
        let mean = |g: fn(&OscOut) -> f32| v.iter().map(g).sum::<f32>() / v.len() as f32;
        assert!(min(|o| o.saw) >= 0.0 && max(|o| o.saw) <= 10.0 && max(|o| o.saw) > 9.97);
        assert!(min(|o| o.tri) >= 0.0 && max(|o| o.tri) <= 5.0 && min(|o| o.tri) < 0.02);
        assert!((mean(|o| o.saw) - 4.99).abs() < 0.02, "{}", mean(|o| o.saw));
        assert!((mean(|o| o.tri) - 2.5).abs() < 0.02);
        assert_eq!(min(|o| o.pulse), 0.0);
        assert_eq!(max(|o| o.pulse), PULSE_HIGH_V);
    }

    #[test]
    fn saw_ramps_linearly_and_resets() {
        let mut o = NaiveOsc::new(FS, 0.0, 0.0);
        let v = render(&mut o, 100.0, 0.0, 481);
        for w in v[..480].windows(2) {
            assert!((w[1].saw - w[0].saw - 10.0 / 480.0).abs() < 1e-4);
        }
        // Accumulated phase may land just below 1.0: the wrap is at 480 or 481.
        let v2 = render(&mut o, 100.0, 0.0, 1);
        assert!(
            v[480].saw < 0.01 || v2[0].saw < 0.03,
            "reset after one cycle"
        );
    }

    #[test]
    fn triangle_is_symmetric_folded_saw() {
        let mut o = NaiveOsc::new(FS, 0.0, 0.0);
        let v = render(&mut o, 100.0, 0.0, 480);
        for i in 1..240 {
            assert!((v[i].tri - v[480 - i].tri).abs() < 1e-3, "{i}");
        }
        assert!(v[240].tri < 1e-3 && (v[0].tri - 5.0).abs() < 1e-6);
    }

    #[test]
    fn pulse_width_follows_pwm_voltage() {
        for (pw_v, duty) in [(0.0, 0.0), (1.25, 0.25), (2.5, 0.5), (4.0, 0.8), (5.0, 1.0)] {
            let mut o = NaiveOsc::new(FS, 0.0, 0.0);
            let v = render(&mut o, 100.0, pw_v, 4800);
            let high = v.iter().filter(|o| o.pulse > 0.0).count() as f32 / v.len() as f32;
            assert!((high - duty).abs() < 0.005, "pw {pw_v}: {high}");
        }
        // Beyond 5 V the pulse stays high: DC, no output [S3 2-4].
        let mut o = NaiveOsc::new(FS, 0.0, 0.0);
        assert!(
            render(&mut o, 100.0, 5.3, 960)
                .iter()
                .all(|o| o.pulse > 0.0)
        );
    }

    fn cycles(osc: &mut NaiveOsc, f: f32, n: usize) -> usize {
        let mut prev = osc.phase();
        let mut count = 0;
        for _ in 0..n {
            osc.step(f, 2.5);
            if osc.phase() < prev {
                count += 1;
            }
            prev = osc.phase();
        }
        count
    }

    #[test]
    fn frequency_is_exact_with_instant_reset() {
        let mut o = NaiveOsc::new(FS, 0.0, 0.0);
        assert_eq!(cycles(&mut o, 1000.0, 48_000), 1000);
    }

    #[test]
    fn finite_reset_lowers_frequency_and_slopes_the_edge() {
        let t = 2.0e-6;
        let f_eff = effective_hz(5000.0, t);
        assert!((f_eff - 5000.0 / 1.01).abs() < 1e-3);
        let mut o = NaiveOsc::new(FS, t, 0.0);
        let n = cycles(&mut o, 5000.0, 480_000) as f32;
        assert!((n - 10.0 * f_eff).abs() <= 1.0, "{n} vs {}", 10.0 * f_eff);
        // During the reset the saw falls through intermediate values.
        let s = saw_at(0.995, 0.99);
        assert!((s - 0.5).abs() < 1e-9);
    }

    #[test]
    fn reset_time_scales_with_slop() {
        let p = ToleranceProfile::generate(1, 0);
        assert_eq!(reset_time(&p, 0, 0.0), 0.0);
        let r = reset_time(&p, 1, 1.0);
        assert!(r > 0.3e-6 && r < 1.0e-6, "{r}");
    }

    #[test]
    fn start_phase_is_honoured() {
        let mut o = NaiveOsc::new(FS, 0.0, 0.25);
        assert!((o.step(100.0, 0.0).saw - 2.5).abs() < 1e-5);
    }
}
