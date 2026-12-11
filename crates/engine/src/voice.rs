//! One voice (P9.1): OSC A and B, poly-mod, mixer, 4x nonlinear ladder, coupling, final
//! VCA and the two envelopes [SPEC §2-§6]. Per-voice tolerances come from the seeded
//! profile (slop); tuning biases are calibrated at construction and at Retune, never in
//! `process`.

use dsp::blosc::VoiceOsc;
use dsp::drift::{OscDrift, start_phase};
use dsp::env::{Adsr, effective_release_knob};
use dsp::expconv::{BiasTable, ExpConverter};
use dsp::filter::{FilterTolerance, NlLadder4, SELF_NOISE_RMS};
use dsp::filter_cv::{CutoffSmoother, FilterCvIn, filter_cv};
use dsp::mixer::{self, Waves};
use dsp::osc::{self, PW_FULL_V};
use dsp::oversample::{Factor, Oversampler};
use dsp::pitch::{OscBMode, osc_a_cv, osc_b_cv_knobs};
use dsp::pmod::{self, OscBWaves};
use dsp::rng::{ToleranceProfile, WhiteNoise};
use dsp::vca::FinalVca;
use dsp::wmod;

use crate::params::{Patch, code};

/// Filter oversampling by default: 4x (D-021, D-029); 2x is the low-CPU setting (D-028).
pub const FILTER_FACTOR: Factor = Factor::X4;
/// Filter output coupling into the final VCA: OUT D through C4164 2.2 µF (tantalum) into
/// R4460 68 kΩ to ground at the TL082 + input [SD431], Hz.
pub const VCA_COUPLING_HZ: f64 = 1.0 / (2.0 * core::f64::consts::PI * 68.0e3 * 2.2e-6);

/// Largest oversampling ratio (4x).
pub const MAX_RATIO: usize = 4;

/// The voice's filter input for one output sample: `ratio` sub-samples (upsampled mixer
/// output plus the ladder's input noise), the smoothed cutoff for each, the loop gain,
/// and the amp envelope for the back half.
#[derive(Clone, Copy, Debug, Default)]
pub struct FilterIn {
    /// Filter input per sub-sample (from [`Voice::filter_in`]; the engine's lanes fill it
    /// from `base` and `noise` otherwise).
    pub x: [f32; MAX_RATIO],
    /// Mixer output at the base rate, before upsampling (P13.3).
    pub base: f32,
    /// The ladder's input noise per sub-sample, added after upsampling.
    pub noise: [f32; MAX_RATIO],
    pub fc_hz: [f32; MAX_RATIO],
    pub k: f32,
    pub amp: f32,
}

/// Per-sample inputs shared by all voices.
#[derive(Clone, Copy, Debug, Default)]
pub struct Shared {
    /// Pitch offset for every oscillator, volts (master tune + pitch bend).
    pub pitch_v: f32,
    /// Wheel-mod at its destinations.
    pub wmod: wmod::Routed,
    /// Audio noise sample (`dsp::noise::AudioNoise`).
    pub noise: f32,
    /// UNISON: the glided unison keyboard CV, volts, which replaces the per-voice keyboard
    /// CV (it enters the master summers, so it gets no tuning bias; SPEC §2.6).
    pub unison_v: Option<f32>,
}

/// PW knob (0..10) to PWM volts: 1..99 % duty (controls.json).
#[inline]
pub fn pw_knob_v(knob: f32) -> f32 {
    (0.01 + 0.98 * knob.clamp(0.0, 10.0) / 10.0) * PW_FULL_V
}

struct Osc {
    osc: VoiceOsc,
    conv: ExpConverter,
    reset_s: f32,
    bias: BiasTable,
    drift: OscDrift,
}

impl Osc {
    fn new(
        fs: f32,
        seed: u64,
        voice: u32,
        idx: usize,
        slop: f32,
        profile: &ToleranceProfile,
    ) -> Self {
        let conv = ExpConverter::new(profile, idx, slop);
        let reset_s = osc::reset_time(profile, idx, slop);
        let mut o = Self {
            osc: VoiceOsc::new(fs, start_phase(seed, voice, idx, slop), 2.5),
            conv,
            reset_s,
            bias: BiasTable::default(),
            drift: OscDrift::new(seed, voice, idx, slop, fs / crate::BLOCK_FRAMES as f32),
        };
        o.tune();
        o
    }

    /// TUNE: measure the converter at the octave points and drift back to zero.
    fn tune(&mut self) {
        let (conv, reset) = (self.conv, self.reset_s);
        self.bias = BiasTable::calibrate(|cv| osc::effective_hz(conv.hz(cv), reset));
        self.drift.retune();
    }

    /// Frequency for a computer-side CV (keyboard + knobs, gets the bias) plus an analog
    /// offset (wheels, modulation, drift; no bias).
    #[inline]
    fn hz(&self, cv: f32, analog_v: f32) -> f32 {
        let v = cv + self.bias.bias_v(cv) + analog_v + self.drift.value_v();
        osc::effective_hz(self.conv.hz(v), self.reset_s)
    }
}

pub struct Voice {
    a: Osc,
    b: Osc,
    fenv: Adsr,
    aenv: Adsr,
    /// Scalar ladder for [`Voice::process`]; the engine runs the voices' ladders in
    /// SIMD lanes instead (same model, D-042).
    filt: NlLadder4,
    /// Ladder input noise (SELF_NOISE_RMS, per-voice seed), added in `filter_in` so the
    /// scalar and lane ladders get the same input.
    fnoise: WhiteNoise,
    ftol: FilterTolerance,
    smooth: CutoffSmoother,
    up: Oversampler,
    down: Oversampler,
    factor: Factor,
    prev_cv: f32,
    prev_hz: f32,
    /// Cutoff last given to the ladder, Hz (after the smoother).
    fc_hz: f32,
    hp_g: f64,
    hp_s: f64,
    vca: FinalVca,
    fs: f32,
    /// Keyboard CV of the note this voice plays, volts (C0 = 0 V).
    pub key_v: f32,
    /// Amp envelope scale from key velocity (1 with velocity off, D-041).
    pub vel_gain: f32,
}

impl Voice {
    pub fn new(fs: f32, seed: u64, voice: u32, slop: f32) -> Self {
        let profile = ToleranceProfile::generate(seed, voice);
        let filt = NlLadder4::new();
        let rate = fs * FILTER_FACTOR.ratio() as f32;
        let g = libm::tan(core::f64::consts::PI * VCA_COUPLING_HZ / f64::from(fs));
        Self {
            a: Osc::new(fs, seed, voice, 0, slop, &profile),
            b: Osc::new(fs, seed, voice, 1, slop, &profile),
            fenv: Adsr::new(fs),
            aenv: Adsr::new(fs),
            filt,
            fnoise: WhiteNoise::new(seed ^ 0xf11e_0000 ^ u64::from(voice)),
            ftol: FilterTolerance::new(&profile, slop),
            smooth: CutoffSmoother::new(rate, 1000.0),
            up: Oversampler::new(FILTER_FACTOR),
            down: Oversampler::new(FILTER_FACTOR),
            factor: FILTER_FACTOR,
            prev_cv: f32::NAN,
            prev_hz: f32::NAN,
            fc_hz: 0.0,
            hp_g: g / (1.0 + g),
            hp_s: 0.0,
            vca: FinalVca::new(),
            fs,
            key_v: 0.0,
            vel_gain: 1.0,
        }
    }

    /// Filter oversampling factor (quality setting). A change resets the resampling
    /// filters; the ladder state and cutoff carry over. Does not allocate.
    pub fn set_factor(&mut self, f: Factor) {
        if f == self.factor || f == Factor::X1 {
            return;
        }
        self.factor = f;
        self.up = Oversampler::new(f);
        self.down = Oversampler::new(f);
        let start = if self.fc_hz > 0.0 { self.fc_hz } else { 1000.0 };
        self.smooth = CutoffSmoother::new(self.fs * f.ratio() as f32, start);
    }

    pub fn factor(&self) -> Factor {
        self.factor
    }

    /// TUNE / Retune for both oscillators.
    pub fn tune(&mut self) {
        self.a.tune();
        self.b.tune();
    }

    /// Gate both envelopes (new gate edge on `true`; retrigger from the current level).
    pub fn gate(&mut self, on: bool) {
        self.fenv.gate(on);
        self.aenv.gate(on);
    }

    /// Once per block: envelope knobs (with the RELEASE switch and pedal) and drift.
    pub fn control(&mut self, p: &Patch, pedal: bool) {
        let rf = effective_release_knob(p.release, pedal, p.filter_release);
        let ra = effective_release_knob(p.release, pedal, p.amp_release);
        self.fenv
            .set_knobs(p.filter_attack, p.filter_decay, p.filter_sustain, rf);
        self.aenv
            .set_knobs(p.amp_attack, p.amp_decay, p.amp_sustain, ra);
        self.a.drift.next_v();
        self.b.drift.next_v();
    }

    /// Current drift of OSC A and OSC B, volts (1 V/octave).
    pub fn drift_v(&self) -> (f32, f32) {
        (self.a.drift.value_v(), self.b.drift.value_v())
    }

    /// Cutoff last given to the ladder, Hz.
    pub fn cutoff_hz(&self) -> f32 {
        self.fc_hz
    }

    /// Whether the voice is silent and idle (amp envelope at rest, gate off).
    pub fn idle(&self) -> bool {
        self.aenv.stage() == dsp::env::Stage::Idle
    }

    /// One output sample of this voice, voice units after the final VCA (scalar ladder).
    #[inline]
    pub fn process(&mut self, p: &Patch, s: &Shared) -> f32 {
        let mut f = self.filter_in(p, s);
        let r = self.factor.ratio();
        let rate = self.fs * r as f32;
        for j in 0..r {
            self.filt.set(f.fc_hz[j], rate, f.k);
            f.x[j] = self.filt.process(f.x[j]);
        }
        self.filter_out(&f.x[..r], f.amp)
    }

    /// Front half of one output sample: oscillators, poly-mod, mixer, upsampling and the
    /// cutoff CV (interpolated across the sub-samples, then smoothed, D-038).
    #[inline]
    pub fn filter_in(&mut self, p: &Patch, s: &Shared) -> FilterIn {
        let mut f = self.filter_cv_in(p, s);
        let r = self.factor.ratio();
        self.up.upsample(&[f.base], &mut f.x[..r]);
        for j in 0..r {
            f.x[j] += f.noise[j];
        }
        f
    }

    /// As [`Self::filter_in`] without the upsampling: `base` and `noise` instead of `x`,
    /// for the engine's lane-wise resamplers (P13.3).
    #[inline]
    pub fn filter_cv_in(&mut self, p: &Patch, s: &Shared) -> FilterIn {
        let fe = self.fenv.process();
        let ae = self.aenv.process();
        // Keyboard CV: per voice through the S/Hs (biased), or the unison CV in the master
        // summers (OSC B and filter only with their KBD switches).
        let (key, uni) = match s.unison_v {
            Some(u) => (0.0, u),
            None => (self.key_v, 0.0),
        };
        let uni_b = if p.osc_b_kbd { uni } else { 0.0 };
        // OSC B.
        let b_mode = OscBMode {
            keyboard: p.osc_b_kbd,
            lo_freq: p.osc_b_lo_freq,
        };
        let b_cv = osc_b_cv_knobs(key, p.osc_b_freq, p.osc_b_fine, b_mode);
        let b_hz = self.b.hz(b_cv, s.pitch_v + uni_b + s.wmod.freq_b_oct);
        let b_pw = (pw_knob_v(p.osc_b_pw) + s.wmod.pw_b_v).clamp(0.0, PW_FULL_V);
        let ob = self.b.osc.step(b_hz, b_pw);
        // Poly-mod.
        let bw = OscBWaves {
            saw: p.osc_b_saw,
            pulse: p.osc_b_pulse,
            tri: p.osc_b_tri,
        };
        let pv = pmod::bus_v(
            ob.saw,
            ob.pulse,
            ob.tri,
            bw,
            p.pmod_osc_b,
            fe,
            p.pmod_filt_env,
        );
        let pr = pmod::route(
            pv,
            pmod::Dest {
                freq_a: p.pmod_freq_a,
                pw_a: p.pmod_pw_a,
                filter: p.pmod_filter,
            },
        );
        // OSC A, hard sync to OSC B's reset.
        let a_cv = osc_a_cv(key, code(p.osc_a_freq));
        let a_hz = self
            .a
            .hz(a_cv, s.pitch_v + uni + s.wmod.freq_a_oct + pr.freq_a_oct);
        let a_pw = (pw_knob_v(p.osc_a_pw) + s.wmod.pw_a_v + pr.pw_a_v).clamp(0.0, PW_FULL_V);
        let sync = if p.osc_a_sync {
            self.b.osc.last_reset()
        } else {
            None
        };
        let oa = self.a.osc.step_sync(a_hz, a_pw, sync);
        // Mixer.
        let x = mixer::osc_a(
            oa.saw,
            oa.pulse,
            Waves {
                saw: p.osc_a_saw,
                pulse: p.osc_a_pulse,
                tri: false,
            },
            p.mix_osc_a,
        ) + mixer::osc_b(
            ob.saw,
            ob.pulse,
            ob.tri,
            Waves {
                saw: p.osc_b_saw,
                pulse: p.osc_b_pulse,
                tri: p.osc_b_tri,
            },
            p.mix_osc_b,
        ) + mixer::noise(s.noise, p.mix_noise);
        // Filter at 4x; CV interpolated linearly across the sub-samples, then smoothed.
        let cv = filter_cv(&FilterCvIn {
            cutoff_knob: p.filter_cutoff,
            kbd: p.filter_kbd,
            key_v: key + uni,
            env_amount: p.filter_env_amount,
            env: fe,
            pmod: pr.filter_bus,
            wmod: s.wmod.filter_bus,
        });
        if self.prev_cv.is_nan() {
            self.prev_cv = cv;
        }
        let r = self.factor.ratio();
        let mut f = FilterIn {
            base: x,
            k: self.ftol.resonance_k(p.filter_resonance),
            amp: ae,
            ..FilterIn::default()
        };
        // The CV is linear across the sub-samples, so the cutoff in Hz is geometric: one
        // exp per output sample, then a constant ratio per sub-sample.
        let hz_end = self.ftol.cutoff_hz(cv);
        if self.prev_hz.is_nan() {
            self.prev_hz = hz_end;
        }
        let ratio = hz_end / self.prev_hz;
        let q = match r {
            4 => libm::sqrtf(libm::sqrtf(ratio)),
            2 => libm::sqrtf(ratio),
            _ => ratio,
        };
        let mut hz = self.prev_hz;
        for j in 0..r {
            hz = if j + 1 == r { hz_end } else { hz * q };
            self.fc_hz = self.smooth.process(hz);
            f.fc_hz[j] = self.fc_hz;
            // Uniform noise scaled to the RMS (uniform [-1, 1) has RMS 1/sqrt(3)).
            f.noise[j] = SELF_NOISE_RMS * 1.732_050_8 * self.fnoise.uniform();
        }
        self.prev_cv = cv;
        self.prev_hz = hz_end;
        f
    }

    /// Back half: downsampling, the coupling high-pass and the final VCA.
    #[inline]
    pub fn filter_out(&mut self, filtered: &[f32], amp: f32) -> f32 {
        let mut y = [0.0f32; 1];
        self.down.downsample(filtered, &mut y);
        self.post(y[0], amp)
    }

    /// After downsampling: the coupling high-pass and the final VCA.
    #[inline]
    pub fn post(&mut self, y: f32, amp: f32) -> f32 {
        // Coupling into the final VCA (one-pole high-pass, f64 state as in output.rs).
        let x = f64::from(y);
        let v = (x - self.hp_s) * self.hp_g;
        let lp = v + self.hp_s;
        self.hp_s = lp + v;
        self.vca.process((x - lp) as f32, amp) * self.vel_gain
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use dsp::filter_cv::CUTOFF_SMOOTH_HZ;

    /// D-038: a cutoff step reaches the ladder through the two-pole smoother.
    #[test]
    fn cutoff_goes_through_the_smoother() {
        let fs = 48_000.0;
        let mut v = Voice::new(fs, 1, 0, 0.0);
        let mut p = Patch {
            filter_cutoff: 0.0,
            ..Patch::default()
        };
        let s = Shared::default();
        for _ in 0..2_000 {
            v.process(&p, &s);
        }
        let lo = v.cutoff_hz();
        p.filter_cutoff = 10.0;
        v.process(&p, &s);
        let first = v.cutoff_hz();
        for _ in 0..47 {
            v.process(&p, &s);
        }
        let hi = v.cutoff_hz();
        let target = v.ftol.cutoff_hz(filter_cv(&FilterCvIn {
            cutoff_knob: 10.0,
            kbd: false,
            key_v: 0.0,
            env_amount: 0.0,
            env: 0.0,
            pmod: 0.0,
            wmod: 0.0,
        }));
        // One output sample (4 smoother steps at 10 kHz, from a ramped CV) covers well
        // under half the step; 1 ms later it has settled.
        const { assert!(CUTOFF_SMOOTH_HZ == 10_000.0) };
        assert!(
            first - lo < 0.5 * (target - lo),
            "lo {lo} first {first} target {target}"
        );
        assert!((hi / target - 1.0).abs() < 1e-3, "hi {hi} target {target}");
    }
}
