//! Transistor-ladder filter, four poles, low-pass or high-pass (D-062).
//!
//! The classic bipolar ladder: each stage integrates the difference of two tanh
//! saturators, dy_i/dt = wc (tanh(in_i / V) - tanh(y_i / V)) V, with in_1 the input minus
//! the resonance feedback k y_4 and in_i = y_(i-1) after that. `V` (`SCALE_V`) sets how
//! hard volts drive the transistors. Small signals reduce to the linear ladder
//! H(s) = 1 / ((1 + s/wc)^4 + k): DC gain 1 / (1 + k) (the "bass-lightening" of high
//! resonance) and self-oscillation at k = 4, a sine at the cutoff. In LP the input is
//! driven harder as k rises (`LadderConfig::lp_comp`, D-199), so the bass drops by
//! (1 + lp_comp k) / (1 + k) only, −4.4 dB at the onset by default.
//!
//! Discretisation: trapezoidal integrators with the cutoff prewarped, zero-delay
//! feedback. Each tanh is replaced by its secant gain at the previous sample's operating
//! point (Mystran's linearisation), which makes every sample one linear solve in closed
//! form: no iteration, cost independent of the signal. Run it oversampled (4x at 48 kHz).
//!
//! High-pass (D-062, UNVERIFIED): the four-pole HP is the binomial mix of the ladder
//! taps, u - 4 y1 + 6 y2 - 4 y3 + y4 (24 dB/oct). The modelled original's resonance
//! "scales differently" in HP and self-oscillates only with the cutoff around 1 kHz at
//! maximum resonance and is weak elsewhere (D-062). Modelled as a
//! feedback gain that peaks at `HP_RES_CENTRE_HZ` and falls off by octaves around it.

/// Drive scale, volts: tanh(v / SCALE_V) per transistor pair (D-062).
pub const SCALE_V: f32 = 10.0;
/// Resonance at which the LP self-oscillates, as a fraction of the travel: past about
/// 3 o'clock on the modelled original (D-058).
pub const LP_OSC_POINT: f32 = 0.8;
/// LP feedback gain at full resonance (D-062): k rises linearly to 4 at
/// `LP_OSC_POINT`, then more gently to this, so full resonance stays a clean sine near the
/// cutoff.
pub const LP_K_MAX: f32 = 4.4;
/// HP feedback at full resonance and cutoff `HP_RES_CENTRE_HZ`: just past the onset (D-062).
pub const HP_K_MAX: f32 = 4.2;
/// Cutoff at which the HP resonance is strongest (D-062).
pub const HP_RES_CENTRE_HZ: f32 = 1000.0;
/// Width of the HP resonance window, octaves (D-062).
pub const HP_RES_WIDTH_OCT: f32 = 1.0;
/// LP bass compensation at the default (D-199): at the onset (k = 4) the pass band is
/// 3 / 5 of the input (−4.4 dB) instead of 1 / 5 (−14 dB), so the resonant peak is heard
/// over the note rather than under it.
pub const LP_COMP: f32 = 0.5;
/// Highest cutoff as a fraction of the sample rate.
pub const MAX_FC_RATIO: f32 = 0.45;

/// How the HP mode resonates (J10).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum HpResonance {
    /// The ladder's feedback, strongest with the cutoff at `centre_hz` and falling off
    /// over `width_oct` octaves around it, `k_max` at full resonance (D-062).
    Window {
        k_max: f32,
        centre_hz: f32,
        width_oct: f32,
    },
    /// The binomial taps taken against the input before the feedback subtraction,
    /// x - 4 y1 + 6 y2 - 4 y3 + y4, with the LP feedback law (S2.1, D-083 row 12). At
    /// k = 0 a true 24 dB/oct high-pass; with k > 0 the pass band below the cutoff comes
    /// back as k / (1 + k) and a peak forms at the cutoff, up to self-oscillation.
    InputTaps,
    /// No feedback in HP (no peak at the cutoff); resonance blends the LP output back
    /// in, `lp_mix` of it at full resonance ("resonance brings back the bass").
    Flat { lp_mix: f32 },
}

/// The ladder's laws (J10, planned in D-062). The default is D-062's.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LadderConfig {
    /// Drive scale, volts: tanh(v / scale_v) per transistor pair.
    pub scale_v: f32,
    /// LP resonance at which k reaches 4 (self-oscillation), fraction of the travel.
    pub lp_osc_point: f32,
    /// LP feedback gain at full resonance.
    pub lp_k_max: f32,
    pub hp: HpResonance,
    /// LP bass compensation (D-199): the input is driven by 1 + `lp_comp` k, so the LP's
    /// pass band (DC gain 1 / (1 + k) uncompensated) falls only to
    /// (1 + lp_comp k) / (1 + k). 0 is the bare ladder; 1 holds the bass flat. Past the
    /// onset (k > 4) it fades out, none at `lp_k_max`.
    pub lp_comp: f32,
}

impl Default for LadderConfig {
    fn default() -> Self {
        Self {
            scale_v: SCALE_V,
            lp_osc_point: LP_OSC_POINT,
            lp_k_max: LP_K_MAX,
            lp_comp: LP_COMP,
            hp: HpResonance::Window {
                k_max: HP_K_MAX,
                centre_hz: HP_RES_CENTRE_HZ,
                width_oct: HP_RES_WIDTH_OCT,
            },
        }
    }
}

impl LadderConfig {
    /// Feedback gain for resonance `r` (0..1) in `mode` at cutoff `fc_hz`.
    #[inline]
    pub fn feedback_k(&self, mode: Mode, r: f32, fc_hz: f32) -> f32 {
        let r = r.clamp(0.0, 1.0);
        match (mode, self.hp) {
            (Mode::LowPass, _) | (Mode::HighPass, HpResonance::InputTaps) => {
                if r <= self.lp_osc_point {
                    4.0 * r / self.lp_osc_point
                } else {
                    4.0 + (self.lp_k_max - 4.0) * (r - self.lp_osc_point)
                        / (1.0 - self.lp_osc_point)
                }
            }
            (
                Mode::HighPass,
                HpResonance::Window {
                    k_max,
                    centre_hz,
                    width_oct,
                },
            ) => {
                let oct = libm::log2f(fc_hz.max(1.0) / centre_hz) / width_oct;
                k_max * r / (1.0 + oct * oct)
            }
            (Mode::HighPass, HpResonance::Flat { .. }) => 0.0,
        }
    }

    /// The share of the LP output in the HP output at resonance `r`.
    #[inline]
    fn hp_lp_mix(&self, r: f32) -> f32 {
        match self.hp {
            HpResonance::Flat { lp_mix } => lp_mix * r.clamp(0.0, 1.0),
            HpResonance::Window { .. } | HpResonance::InputTaps => 0.0,
        }
    }
}

/// Filter mode.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    LowPass,
    HighPass,
}

/// Feedback gain with the default laws (D-062).
#[inline]
pub fn feedback_k(mode: Mode, r: f32, fc_hz: f32) -> f32 {
    LadderConfig::default().feedback_k(mode, r, fc_hz)
}

/// The feedback the LP compensation answers (D-199): k up to the onset (k = 4), then
/// falling to 0 at `k_max`, so full resonance is the bare ladder's clean sine, pitched as
/// before, with no input pushing its stages harder.
#[inline]
fn comp_k(k: f32, k_max: f32) -> f32 {
    if k <= 4.0 {
        k
    } else if k_max > 4.0 {
        4.0 * ((k_max - k) / (k_max - 4.0)).max(0.0)
    } else {
        4.0
    }
}

/// tanh(z) / z, 1 at 0.
#[inline]
fn secant(z: f32) -> f32 {
    if z.abs() < 1.0e-4 {
        1.0 - z * z / 3.0
    } else {
        libm::tanhf(z) / z
    }
}

/// One transistor ladder.
#[derive(Clone, Debug)]
pub struct LadderBjt {
    cfg: LadderConfig,
    g: f32,
    k: f32,
    /// Input gain, 1 + lp_comp k in LP, 1 in HP (D-199).
    drive: f32,
    lp_mix: f32,
    mode: Mode,
    /// Trapezoidal states.
    s: [f32; 4],
    /// Stage inputs and outputs at the previous sample (normalised by `SCALE_V`).
    inp: [f32; 4],
    y: [f32; 4],
}

impl Default for LadderBjt {
    fn default() -> Self {
        Self {
            cfg: LadderConfig::default(),
            g: 0.0,
            k: 0.0,
            drive: 1.0,
            lp_mix: 0.0,
            mode: Mode::LowPass,
            s: [0.0; 4],
            inp: [0.0; 4],
            y: [0.0; 4],
        }
    }
}

impl LadderBjt {
    pub fn new() -> Self {
        Self::default()
    }

    /// A ladder with other laws (J10).
    pub fn with_config(cfg: LadderConfig) -> Self {
        Self {
            cfg,
            ..Self::default()
        }
    }

    /// Cutoff, sample rate, resonance 0..1 and mode.
    #[inline]
    pub fn set(&mut self, fc_hz: f32, fs: f32, resonance: f32, mode: Mode) {
        let r = (fc_hz / fs).clamp(1.0e-7, MAX_FC_RATIO);
        self.g = libm::tanf(core::f32::consts::PI * r);
        self.k = self.cfg.feedback_k(mode, resonance, fc_hz);
        self.drive = match mode {
            Mode::LowPass => 1.0 + self.cfg.lp_comp * comp_k(self.k, self.cfg.lp_k_max),
            Mode::HighPass => 1.0,
        };
        self.lp_mix = self.cfg.hp_lp_mix(resonance);
        self.mode = mode;
    }

    pub fn reset(&mut self) {
        let (cfg, g, k, drive, lp_mix, mode) =
            (self.cfg, self.g, self.k, self.drive, self.lp_mix, self.mode);
        *self = Self::default();
        self.cfg = cfg;
        self.g = g;
        self.k = k;
        self.drive = drive;
        self.lp_mix = lp_mix;
        self.mode = mode;
    }

    /// One sample, volts in and out.
    #[inline]
    pub fn process(&mut self, x_v: f32) -> f32 {
        let (g, k) = (self.g, self.k);
        let x = x_v / self.cfg.scale_v;
        // Stage i, linearised: y_i = (s_i + g a_i in_i) / (1 + g b_i) = p_i + q_i in_i.
        let mut p = [0.0f32; 4];
        let mut q = [0.0f32; 4];
        for i in 0..4 {
            let a = secant(self.inp[i]);
            let b = secant(self.y[i]);
            let inv = 1.0 / (1.0 + g * b);
            p[i] = self.s[i] * inv;
            q[i] = g * a * inv;
        }
        // y4 = P + Q u through the chain, then u = x - k y4.
        let (mut pp, mut qq) = (p[0], q[0]);
        for i in 1..4 {
            pp = p[i] + q[i] * pp;
            qq *= q[i];
        }
        let u = (self.drive * x - k * pp) / (1.0 + k * qq);
        let mut inp = u;
        let mut y = [0.0f32; 4];
        for i in 0..4 {
            y[i] = p[i] + q[i] * inp;
            self.inp[i] = inp;
            inp = y[i];
        }
        for i in 0..4 {
            self.s[i] = 2.0 * y[i] - self.s[i];
        }
        self.y = y;
        let out = match self.mode {
            Mode::LowPass => y[3],
            Mode::HighPass if self.cfg.hp == HpResonance::InputTaps => {
                x - 4.0 * y[0] + 6.0 * y[1] - 4.0 * y[2] + y[3]
            }
            Mode::HighPass if self.lp_mix == 0.0 => u - 4.0 * y[0] + 6.0 * y[1] - 4.0 * y[2] + y[3],
            Mode::HighPass => u - 4.0 * y[0] + 6.0 * y[1] - 4.0 * y[2] + y[3] + self.lp_mix * y[3],
        };
        out * self.cfg.scale_v
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::oversample::{Factor, Oversampler};

    const FS: f32 = 192_000.0;

    /// Gain at `hz` for a small sine, dB.
    fn gain_db(mode: Mode, fc: f32, hz: f32) -> f64 {
        let mut f = LadderBjt::new();
        f.set(fc, FS, 0.0, mode);
        let n = (FS as usize).max((40.0 * FS / hz) as usize);
        let (mut num, mut den) = (0.0f64, 0.0f64);
        for i in 0..2 * n {
            let ph = (f64::from(hz) * i as f64 / f64::from(FS)).fract();
            let x = 0.01 * (2.0 * std::f64::consts::PI * ph).sin() as f32;
            let y = f.process(x);
            if i >= n {
                num += f64::from(y * y);
                den += f64::from(x * x);
            }
        }
        10.0 * (num / den).log10()
    }

    /// Gain at `hz` for a small sine through a configured ladder, dB.
    fn gain_cfg_db(cfg: LadderConfig, mode: Mode, fc: f32, r: f32, hz: f32) -> f64 {
        let mut f = LadderBjt::with_config(cfg);
        f.set(fc, FS, r, mode);
        let n = (FS as usize).max((40.0 * FS / hz) as usize);
        let (mut num, mut den) = (0.0f64, 0.0f64);
        for i in 0..2 * n {
            let ph = (f64::from(hz) * i as f64 / f64::from(FS)).fract();
            let x = 0.01 * (2.0 * std::f64::consts::PI * ph).sin() as f32;
            let y = f.process(x);
            if i >= n {
                num += f64::from(y * y);
                den += f64::from(x * x);
            }
        }
        10.0 * (num / den).log10()
    }

    #[test]
    fn default_config_is_d062() {
        let c = LadderConfig::default();
        for r in [0.0, 0.3, 0.8, 0.9, 1.0] {
            for fc in [100.0, 1000.0, 5000.0] {
                for m in [Mode::LowPass, Mode::HighPass] {
                    assert_eq!(c.feedback_k(m, r, fc), feedback_k(m, r, fc));
                }
            }
        }
        // A configured onset moves self-oscillation: k reaches 4 at 0.7.
        let early = LadderConfig {
            lp_osc_point: 0.7,
            ..c
        };
        assert!((early.feedback_k(Mode::LowPass, 0.7, 1000.0) - 4.0).abs() < 1e-6);
        assert!(early.feedback_k(Mode::LowPass, 0.67, 1000.0) < 4.0);
    }

    /// J12: a configured onset of 0.7 moves self-oscillation itself, not only k: after a
    /// kick, the tail decays at r 0.69 and sustains at r 0.72.
    #[test]
    fn configured_onset_moves_self_oscillation() {
        let tail = |r: f32| {
            let mut f = LadderBjt::with_config(LadderConfig {
                lp_osc_point: 0.7,
                ..LadderConfig::default()
            });
            f.set(1000.0, 48_000.0, r, Mode::LowPass);
            f.process(1.0);
            let mut peak = 0.0_f32;
            for n in 0..96_000 {
                let y = f.process(0.0);
                if n >= 72_000 {
                    peak = peak.max(y.abs());
                }
            }
            peak
        };
        assert!(tail(0.69) < 1e-6, "{}", tail(0.69));
        assert!(tail(0.72) > 0.1, "{}", tail(0.72));
    }

    #[test]
    fn flat_hp_has_no_peak_and_resonance_brings_back_the_bass() {
        let cfg = LadderConfig {
            hp: HpResonance::Flat { lp_mix: 0.5 },
            ..LadderConfig::default()
        };
        let fc = 1000.0;
        // No peak at the cutoff at full resonance: never above the pass band.
        for hz in [700.0, 1000.0, 1400.0, 2000.0] {
            let g = gain_cfg_db(cfg, Mode::HighPass, fc, 1.0, hz);
            assert!(g < 0.6, "{hz} Hz: {g:.2} dB");
        }
        // Lows: −48 dB two octaves down at zero resonance, about −6 dB (the LP share) at full.
        let low0 = gain_cfg_db(cfg, Mode::HighPass, fc, 0.0, 250.0);
        let low1 = gain_cfg_db(cfg, Mode::HighPass, fc, 1.0, 100.0);
        eprintln!("flat HP: 250 Hz at r 0 {low0:.1} dB, 100 Hz at r 1 {low1:.1} dB");
        assert!(low0 < -20.0);
        assert!((low1 - 20.0 * 0.5f64.log10()).abs() < 1.0);
        // LP unchanged by the HP choice.
        assert_eq!(
            gain_cfg_db(cfg, Mode::LowPass, fc, 0.5, 300.0),
            gain_db_r(Mode::LowPass, fc, 0.5, 300.0)
        );
    }

    fn gain_db_r(mode: Mode, fc: f32, r: f32, hz: f32) -> f64 {
        gain_cfg_db(LadderConfig::default(), mode, fc, r, hz)
    }

    /// The level of `hz` in the output for a sine at `hz` (in-phase and quadrature
    /// correlation), dB: the filter's response at that frequency even while it also
    /// self-oscillates at another.
    fn narrow_gain_db(cfg: LadderConfig, mode: Mode, fc: f32, r: f32, hz: f32) -> f64 {
        let mut f = LadderBjt::with_config(cfg);
        f.set(fc, FS, r, mode);
        let n = (FS as usize).max((40.0 * FS / hz) as usize);
        let (mut i_sum, mut q_sum) = (0.0f64, 0.0f64);
        let w = 2.0 * std::f64::consts::PI * f64::from(hz) / f64::from(FS);
        let mut m = 0usize;
        for i in 0..2 * n {
            let x = 0.01 * (w * i as f64).sin();
            let y = f64::from(f.process(x as f32));
            if i >= n {
                i_sum += y * (w * i as f64).sin();
                q_sum += y * (w * i as f64).cos();
                m += 1;
            }
        }
        let amp = 2.0 * (i_sum * i_sum + q_sum * q_sum).sqrt() / m as f64;
        20.0 * (amp / 0.01).log10()
    }

    const TAPS: LadderConfig = LadderConfig {
        scale_v: SCALE_V,
        lp_osc_point: LP_OSC_POINT,
        lp_k_max: LP_K_MAX,
        lp_comp: LP_COMP,
        hp: HpResonance::InputTaps,
    };

    /// S2.1 (D-083 row 12): the input-tapped HP.
    #[test]
    fn input_taps_hp_is_24_db_without_resonance_and_brings_back_the_bass_with_it() {
        let fc = 1000.0;
        // r 0: 24 dB/oct below the cutoff, no peak above the pass band.
        let slope = (gain_cfg_db(TAPS, Mode::HighPass, fc, 0.0, 250.0)
            - gain_cfg_db(TAPS, Mode::HighPass, fc, 0.0, 62.5))
            / 2.0;
        let peak0 = [700.0, 1000.0, 1400.0, 2000.0, 4000.0, 10_000.0]
            .map(|hz| gain_cfg_db(TAPS, Mode::HighPass, fc, 0.0, hz))
            .into_iter()
            .fold(f64::MIN, f64::max);
        // fc/4 rises with resonance; a peak at the cutoff.
        let low = |r: f32| narrow_gain_db(TAPS, Mode::HighPass, fc, r, fc / 4.0);
        let (low0, low_half, low1) = (low(0.0), low(0.5), low(1.0));
        let at_fc = narrow_gain_db(TAPS, Mode::HighPass, fc, 0.6, fc);
        let above = narrow_gain_db(TAPS, Mode::HighPass, fc, 0.6, 4.0 * fc);
        eprintln!(
            "input-taps HP: slope {slope:.2} dB/oct, peak at r 0 {peak0:.2} dB; fc/4 at r 0/0.5/1: {low0:.1}/{low_half:.1}/{low1:.1} dB; r 0.6 at fc {at_fc:.1} dB, at 4 fc {above:.1} dB"
        );
        assert!((slope - 24.0).abs() <= 1.5, "{slope}");
        assert!(peak0 <= 1.0, "{peak0}");
        assert!(
            low_half > low0 && low1 - low0 >= 6.0,
            "{low0} {low_half} {low1}"
        );
        assert!(
            at_fc > above + 3.0,
            "no peak at the cutoff: {at_fc} vs {above}"
        );
        // At the lowest cutoff the HP passes the mixer straight through: ±1 dB from
        // 100 Hz (a 4-pole HP at 20 Hz is itself −2.6 dB at 50 Hz, D-088).
        for hz in [100.0, 200.0, 1000.0, 5000.0, 10_000.0] {
            let g = gain_cfg_db(TAPS, Mode::HighPass, 20.0, 0.0, hz);
            assert!(g.abs() <= 1.0, "{hz} Hz at 20 Hz cutoff: {g:.2} dB");
        }
        // LP is the default's.
        assert_eq!(
            gain_cfg_db(TAPS, Mode::LowPass, fc, 0.5, 300.0),
            gain_db_r(Mode::LowPass, fc, 0.5, 300.0)
        );
    }

    #[test]
    fn input_taps_hp_is_stable_for_any_setting_and_input() {
        let mut rng = crate::rng::Rng::new(7);
        let mut f = LadderBjt::with_config(TAPS);
        for _ in 0..400 {
            let fc = 20.0 * libm::powf(1000.0, rng.next_f32());
            let r = rng.next_f32() * 1.2 - 0.1;
            let amp = 30.0 * rng.next_f32();
            f.set(fc, FS, r, Mode::HighPass);
            for _ in 0..480 {
                let y = f.process(amp * rng.next_bipolar());
                assert!(
                    y.is_finite() && y.abs() < 200.0,
                    "fc {fc} r {r} amp {amp}: {y}"
                );
            }
        }
    }

    #[test]
    fn slopes_are_24_db_per_octave() {
        let fc = 1000.0;
        // LP: two and four octaves above; HP: two and four octaves below.
        let lp = gain_db(Mode::LowPass, fc, 4000.0) - gain_db(Mode::LowPass, fc, 16_000.0);
        let hp = gain_db(Mode::HighPass, fc, 250.0) - gain_db(Mode::HighPass, fc, 62.5);
        eprintln!("slopes: LP {:.2}, HP {:.2} dB/oct", lp / 2.0, hp / 2.0);
        assert!((lp / 2.0 - 24.0).abs() <= 1.5, "LP {} dB/oct", lp / 2.0);
        assert!((hp / 2.0 - 24.0).abs() <= 1.5, "HP {} dB/oct", hp / 2.0);
        // Pass bands at unity with no resonance.
        assert!(gain_db(Mode::LowPass, fc, 50.0).abs() < 0.1);
        assert!(gain_db(Mode::HighPass, fc, 15_000.0).abs() < 0.5);
    }

    /// Runs the filter self-oscillating (kicked by an impulse) and returns the output
    /// decimated to 48 kHz after `settle` seconds, `n` samples.
    fn oscillate(mode: Mode, fc: f32, r: f32, settle: f32, n: usize) -> Vec<f32> {
        let mut f = LadderBjt::new();
        f.set(fc, FS, r, mode);
        let mut down = Oversampler::new(Factor::X4);
        let skip = (settle * 48_000.0) as usize;
        let mut out = Vec::with_capacity(n);
        let mut buf = [0.0f32; 4];
        let mut o = [0.0f32; 1];
        let mut t = 0usize;
        while out.len() < n {
            for b in buf.iter_mut() {
                *b = f.process(if t == 0 { 1.0 } else { 0.0 });
                t += 1;
            }
            down.downsample(&buf, &mut o);
            if t / 4 > skip {
                out.push(o[0]);
            }
        }
        out
    }

    fn rms(x: &[f32]) -> f64 {
        (x.iter().map(|v| f64::from(*v) * f64::from(*v)).sum::<f64>() / x.len() as f64).sqrt()
    }

    /// Frequency from upward zero crossings with linear interpolation, Hz at 48 kHz.
    fn zc_hz(x: &[f32]) -> f64 {
        let mut c = Vec::new();
        for i in 1..x.len() {
            if x[i - 1] < 0.0 && x[i] >= 0.0 {
                c.push(i as f64 - 1.0 + f64::from(-x[i - 1] / (x[i] - x[i - 1])));
            }
        }
        (c.len() - 1) as f64 * 48_000.0 / (c[c.len() - 1] - c[0])
    }

    /// In-place radix-2 FFT of (re, im).
    fn fft(re: &mut [f64], im: &mut [f64]) {
        let n = re.len();
        let mut j = 0;
        for i in 1..n {
            let mut bit = n >> 1;
            while j & bit != 0 {
                j ^= bit;
                bit >>= 1;
            }
            j |= bit;
            if i < j {
                re.swap(i, j);
                im.swap(i, j);
            }
        }
        let mut len = 2;
        while len <= n {
            let w = -2.0 * std::f64::consts::PI / len as f64;
            for start in (0..n).step_by(len) {
                for k in 0..len / 2 {
                    let (c, s) = ((w * k as f64).cos(), (w * k as f64).sin());
                    let (a, b) = (start + k, start + k + len / 2);
                    let (tr, ti) = (re[b] * c - im[b] * s, re[b] * s + im[b] * c);
                    re[b] = re[a] - tr;
                    im[b] = im[a] - ti;
                    re[a] += tr;
                    im[a] += ti;
                }
            }
            len <<= 1;
        }
    }

    /// Power spectrum (Blackman-Harris window), bins of 48 kHz / n.
    fn spectrum(x: &[f32]) -> Vec<f64> {
        let n = x.len();
        let (mut re, mut im) = (vec![0.0; n], vec![0.0; n]);
        for i in 0..n {
            let t = 2.0 * std::f64::consts::PI * i as f64 / n as f64;
            let w =
                0.35875 - 0.48829 * t.cos() + 0.14128 * (2.0 * t).cos() - 0.01168 * (3.0 * t).cos();
            re[i] = f64::from(x[i]) * w;
        }
        fft(&mut re, &mut im);
        (0..n / 2).map(|i| re[i] * re[i] + im[i] * im[i]).collect()
    }

    #[test]
    fn lp_self_oscillation_is_a_sine_at_the_cutoff_from_the_spec_point() {
        // Below the point: rings down. Just past it and at full: a steady sine.
        let below = oscillate(Mode::LowPass, 2000.0, LP_OSC_POINT - 0.03, 1.0, 4800);
        assert!(
            rms(&below) < 1e-4,
            "rings on below the point: {}",
            rms(&below)
        );
        for r in [LP_OSC_POINT + 0.02, 1.0] {
            let x = oscillate(Mode::LowPass, 2000.0, r, 1.0, 16_384);
            assert!(rms(&x) > 0.1, "r {r}: rms {}", rms(&x));
            let hz = zc_hz(&x);
            assert!((hz / 2000.0 - 1.0).abs() < 0.03, "r {r}: {hz} Hz");
            // THD from the spectrum: harmonics 2..6 against the fundamental.
            let s = spectrum(&x);
            let bin = |f: f64| (f * 16_384.0 / 48_000.0).round() as usize;
            let band = |f: f64| -> f64 {
                let b = bin(f);
                s[b.saturating_sub(4)..(b + 5).min(s.len())].iter().sum()
            };
            let fund = band(hz);
            let harm: f64 = (2..=6)
                .filter(|h| hz * f64::from(*h) < 23_500.0)
                .map(|h| band(hz * f64::from(h)))
                .sum();
            let thd = (harm / fund).sqrt();
            eprintln!(
                "LP r {r}: {hz:.1} Hz, rms {:.2} V, THD {:.2} %",
                rms(&x),
                100.0 * thd
            );
            assert!(thd < 0.03, "r {r}: THD {:.2} %", 100.0 * thd);
        }
    }

    #[test]
    fn hp_oscillates_only_near_one_kilohertz_at_full_resonance() {
        let at = oscillate(Mode::HighPass, HP_RES_CENTRE_HZ, 1.0, 1.0, 9600);
        assert!(rms(&at) > 0.1, "no HP oscillation at 1 kHz: {}", rms(&at));
        let hz = zc_hz(&at);
        eprintln!("HP at 1 kHz: {hz:.1} Hz, rms {:.2} V", rms(&at));
        assert!((hz / 1000.0 - 1.0).abs() < 0.05, "HP oscillates at {hz} Hz");
        for fc in [250.0, 4000.0] {
            let x = oscillate(Mode::HighPass, fc, 1.0, 1.0, 4800);
            assert!(rms(&x) < 1e-4, "HP oscillates at cutoff {fc}: {}", rms(&x));
        }
        let x = oscillate(Mode::HighPass, HP_RES_CENTRE_HZ, 0.9, 1.0, 4800);
        assert!(
            rms(&x) < 1e-4,
            "HP oscillates below full resonance: {}",
            rms(&x)
        );
    }

    #[test]
    fn aliasing_below_minus_60_db_for_a_5k_self_oscillation_at_4x() {
        let x = oscillate(Mode::LowPass, 5000.0, 1.0, 1.0, 16_384);
        let s = spectrum(&x);
        let peak_bin = (1..s.len()).max_by(|a, b| s[*a].total_cmp(&s[*b])).unwrap();
        let f0 = peak_bin as f64 * 48_000.0 / 16_384.0;
        let near_harmonic = |b: usize| {
            let f = b as f64 * 48_000.0 / 16_384.0;
            let h = (f / f0).round();
            h >= 1.0 && (f - h * f0).abs() < 6.0 * 48_000.0 / 16_384.0
        };
        let worst = (8..s.len())
            .filter(|b| !near_harmonic(*b))
            .map(|b| s[b])
            .fold(0.0, f64::max);
        let db = 10.0 * (worst / s[peak_bin]).log10();
        eprintln!("aliasing: {db:.1} dB at f0 {f0:.0} Hz");
        assert!(db < -60.0, "largest non-harmonic component {db:.1} dB");
    }

    #[test]
    fn stable_for_any_setting_and_input() {
        let mut rng = crate::rng::Rng::new(42);
        let mut f = LadderBjt::new();
        for _ in 0..400 {
            let fc = 20.0 * libm::powf(1000.0, rng.next_f32());
            let r = rng.next_f32() * 1.2 - 0.1;
            let mode = if rng.next_f32() < 0.5 {
                Mode::LowPass
            } else {
                Mode::HighPass
            };
            let amp = 30.0 * rng.next_f32();
            f.set(fc, FS, r, mode);
            for _ in 0..480 {
                let y = f.process(amp * rng.next_bipolar());
                assert!(
                    y.is_finite() && y.abs() < 200.0,
                    "fc {fc} r {r} {mode:?} amp {amp}: {y}"
                );
            }
        }
        // Extreme cutoffs at other rates.
        for fs in [44_100.0, 48_000.0, 96_000.0] {
            let mut f = LadderBjt::new();
            f.set(30_000.0, fs, 1.0, Mode::LowPass);
            for i in 0..48_000 {
                let y = f.process(if i % 100 == 0 { 10.0 } else { 0.0 });
                assert!(y.is_finite() && y.abs() < 200.0, "{fs}: {y}");
            }
        }
    }
    /// D-199: the LP pass band at resonance is (1 + lp_comp k) / (1 + k) for a small
    /// signal; lp_comp 0 is the bare ladder's 1 / (1 + k).
    #[test]
    fn lp_pass_band_follows_the_compensation() {
        for comp in [0.0f32, LP_COMP, 1.0] {
            let cfg = LadderConfig {
                lp_comp: comp,
                ..LadderConfig::default()
            };
            for r in [0.0f32, 0.4, 0.7] {
                let k = cfg.feedback_k(Mode::LowPass, r, 2000.0);
                let want = 20.0 * f64::from((1.0 + comp * k) / (1.0 + k)).log10();
                let got = gain_cfg_db(cfg, Mode::LowPass, 2000.0, r, 20.0);
                assert!(
                    (got - want).abs() < 0.1,
                    "comp {comp} r {r}: {got:.2} dB, want {want:.2}"
                );
            }
        }
    }

    /// D-199: a 10 Vpp saw an octave and more below the cutoff loses at most 4 dB RMS
    /// on the resonance travel up to the onset (the bare ladder lost up to 11.4 dB), while its
    /// fundamental still drops (the stated bass loss), and the harmonic at the cutoff
    /// grows past it towards full resonance.
    #[test]
    fn resonance_keeps_the_level_and_the_peak_stands_out() {
        const F0: f32 = 110.0;
        // RMS, fundamental and the harmonic nearest the cutoff, volts.
        let measure = |fc: f32, r: f32| {
            let mut f = LadderBjt::new();
            f.set(fc, FS, r, Mode::LowPass);
            let n = FS as usize;
            let h = f64::from((fc / F0).round());
            let (mut s2, mut c1, mut s1, mut ch, mut sh) = (0.0f64, 0.0, 0.0, 0.0, 0.0);
            for i in 0..2 * n {
                let ph = (f64::from(F0) * i as f64 / f64::from(FS)).fract();
                let y = f64::from(f.process((5.0 * (2.0 * ph - 1.0)) as f32));
                if i >= n {
                    let w = 2.0 * std::f64::consts::PI * ph;
                    s2 += y * y;
                    c1 += y * w.cos();
                    s1 += y * w.sin();
                    ch += y * (h * w).cos();
                    sh += y * (h * w).sin();
                }
            }
            let a = |c: f64, s: f64| 2.0 * (c * c + s * s).sqrt() / n as f64;
            ((s2 / n as f64).sqrt(), a(c1, s1), a(ch, sh))
        };
        for fc in [440.0f32, 1000.0, 2500.0] {
            let (rms0, fund0, _) = measure(fc, 0.0);
            for r in [0.25f32, 0.5, 0.7, 0.8] {
                let (rms, fund, _) = measure(fc, r);
                let db = 20.0 * (rms / rms0).log10();
                assert!(db > -4.0 && db < 1.0, "fc {fc} r {r}: {db:.1} dB");
                assert!(
                    fund < 0.95 * fund0,
                    "fc {fc} r {r}: fundamental {fund:.2} of {fund0:.2}"
                );
            }
        }
        let (_, fund, peak) = measure(440.0, 0.79);
        assert!(peak > 0.6 * fund, "{peak:.2} against {fund:.2}");
    }

    /// D-199: past the onset the compensation fades out; at full resonance the ladder is
    /// the bare one, sample for sample.
    #[test]
    fn full_resonance_is_the_bare_ladder() {
        let bare = LadderConfig {
            lp_comp: 0.0,
            ..LadderConfig::default()
        };
        let mut a = LadderBjt::new();
        let mut b = LadderBjt::with_config(bare);
        a.set(500.0, FS, 1.0, Mode::LowPass);
        b.set(500.0, FS, 1.0, Mode::LowPass);
        for i in 0..48_000 {
            let x = 5.0 * (2.0 * ((i as f32 * 40.0 / FS).fract()) - 1.0);
            assert_eq!(a.process(x), b.process(x), "{i}");
        }
        assert!((comp_k(4.2, LP_K_MAX) - 2.0).abs() < 1e-4);
        assert_eq!(comp_k(3.0, LP_K_MAX), 3.0);
        assert_eq!(comp_k(5.0, 4.0), 4.0);
    }

    /// D-199: the compensation is LP only; the HP pass band stays at unity.
    #[test]
    fn hp_pass_band_is_not_compensated() {
        for comp in [0.0f32, LP_COMP] {
            for hp in [HpResonance::InputTaps, LadderConfig::default().hp] {
                let cfg = LadderConfig {
                    lp_comp: comp,
                    hp,
                    ..LadderConfig::default()
                };
                let got = gain_cfg_db(cfg, Mode::HighPass, 1000.0, 0.7, 20_000.0);
                assert!(got.abs() < 0.5, "comp {comp} {hp:?}: {got:.2} dB");
            }
        }
    }
}
