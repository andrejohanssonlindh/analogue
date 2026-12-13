//! The Whisk engine (W2.6): the voice wired as SPEC §1 draws it, at the values of D-116,
//! triggered from the TRIGGER button and from MIDI notes while the sequencers are
//! stopped [WM p.47].
//!
//! The voice runs at 4x up to 50 kHz, 2x up to 100 kHz and 1x above, and is decimated by
//! `dsp::oversample` (D-116: both oscillators at 4x at 48 kHz). The sequencers, the
//! clock and MIDI (W3) and the patch bay's signals (W4) follow; until then the SEQ CVs
//! are 0 V, the M VCO SYNC is low, and cables are stored (saved with a patch) while every
//! input reads its normal.
//!
//! Per oversampled sample:
//! - EG1 and EG2 (`dsp::decay_env`, zero attack, 0..`EG_PEAK_V`);
//! - the MOD VCO triangle (`dsp::tzfm::HoldTri`) and the VCO sine with thru-zero FM from
//!   it (`dsp::tzfm::TzSine`), each pitch the knob moved 1 V/oct by EG1 × EG1 AMT;
//! - the ring modulator, the tilted noise and the saturating mixer (VCO, RING, MOD VCO,
//!   NOISE);
//! - the wavefolder (VCW) at FOLD + EG1 × EG1/CV AMT and BIAS, its output bent into the
//!   VCA jack's ±5 V (D-127), the state-variable filter
//!   (VCF) at CUTOFF moved by EG1 × EG1/CV AMT, morphed LP → BP by FILTER MODE, in the
//!   order the ORDER switch picks;
//! - a linear VCA per path from EG2, BLEND, VOLUME. The output is `OUT_PER_V` full scale
//!   per volt at the VCA jack, AC-coupled at `OUT_COUPLING_HZ` and soft-limited above
//!   `OUT_KNEE` (D-116 row 21).

use crate::jacks::{self, Bay};
use crate::map;
use crate::params::{self, Live, Patch, SetResult};
use dsp::blend::{crossfade, vca_linear};
use dsp::decay_env::{DecayEnv, DecayOptions};
use dsp::oversample::{Factor, Oversampler};
use dsp::ringmod::RingMod;
use dsp::rng::Rng;
use dsp::softmix::SoftMix;
use dsp::softsat::soft_limit;
use dsp::svf2::Svf2;
use dsp::tilt::TiltNoise;
use dsp::tzfm::{HoldTri, PEAK_V, TzSine};
use dsp::wavefold::Wavefold;

/// Block size of `settle` and the render tools.
pub const BLOCK_FRAMES: usize = 128;
/// Full-scale output per volt at the VCA jack (D-116 row 21).
pub const OUT_PER_V: f32 = 0.1;
/// Output stage: linear to `OUT_KNEE` full scale, then a soft bend below full scale.
pub const OUT_KNEE: f32 = 0.9;
/// Output coupling high-pass, Hz.
pub const OUT_COUPLING_HZ: f32 = 5.0;
/// Control smoothing time constant, seconds.
pub const SMOOTH_S: f32 = 0.002;
/// Envelope peak, volts (EG1 / EG2 outputs 0..+8 V [WM pp.41–42]).
pub const EG_PEAK_V: f32 = 8.0;
/// VCA control at unity gain, volts (D-116 row 16).
pub const VCA_UNITY_V: f32 = 8.0;
/// The folder's amplitude A, volts (D-116 row 10).
pub const FOLD_A_V: f32 = 12.0;
/// The VCW stage's output: identity to `VCW_KNEE_V`, then bent toward `VCW_LIMIT_V`, so
/// the folded path stays inside the VCA jack's ±5 V [WM p.40] (D-127).
pub const VCW_KNEE_V: f32 = 4.8;
pub const VCW_LIMIT_V: f32 = 5.0;
/// Noise level, volts RMS (D-116 row 8).
pub const NOISE_RMS_V: f32 = 2.5;
/// The model's pitch ceiling for both oscillators, Hz: an implementation bound (D-126),
/// far above the knobs' ends, where EG1 can push the pitch 8 octaves up.
pub const PITCH_CEILING_HZ: f32 = 20_000.0;
/// Mixer: channel gains 0..4, each channel soft-limited at 5 V towards 6 V, the sum at
/// 4.8 V towards 5 V (D-116 row 9).
pub const MIX: SoftMix = SoftMix::new(4.0, 5.0, 6.0, 4.8, 5.0);
/// Ring modulator: a·b/5 V, soft-limited at 4.8 V towards 5 V (D-116 row 7).
pub const RING: RingMod = RingMod::new(5.0, 4.8, 5.0);
/// TRIGGER button, MIDI notes and the jacks trigger at velocity 1 (D-116 row 20).
const TRIGGER_VELOCITY: f32 = 1.0;

/// ORDER: which path takes the other's output (SPEC §1).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Order {
    /// VCW→VCF: the VCF takes the VCW output.
    VcwVcf,
    /// Both paths take the MIXER.
    Parallel,
    /// VCF→VCW: the VCW takes the VCF output.
    VcfVcw,
}

impl Order {
    pub fn from_value(v: f32) -> Self {
        match libm::roundf(v) as i32 {
            i32::MIN..=0 => Order::VcwVcf,
            1 => Order::Parallel,
            _ => Order::VcfVcw,
        }
    }
}

// Smoothed continuous controls, in physical units (pitches and cutoff as log2 Hz, Q as
// log2): indices into `Engine::smooth`.
const VCO_LOG2: usize = 0;
const MOD_LOG2: usize = 1;
const VCO_EG1: usize = 2;
const MOD_EG1: usize = 3;
const FM: usize = 4;
/// Mixer gains: VCO, RING, MOD VCO, NOISE.
const GAIN: usize = 5;
const FOLD_KNOB: usize = 9;
const FOLD_EG1: usize = 10;
const BIAS: usize = 11;
const CUTOFF_LOG2: usize = 12;
const CUTOFF_EG1: usize = 13;
const Q_LOG2: usize = 14;
const MODE: usize = 15;
const BLEND: usize = 16;
const VOLUME: usize = 17;
const N_SMOOTH: usize = 18;

fn targets(p: &Patch) -> [f32; N_SMOOTH] {
    let mut t = [0.0f32; N_SMOOTH];
    t[VCO_LOG2] = libm::log2f(map::VCO_HZ.at(p.vco_freq));
    t[MOD_LOG2] = libm::log2f(map::MOD_HZ.at(p.mod_vco_freq));
    t[VCO_EG1] = map::EG_AMT.at(p.vco_eg1_amt);
    t[MOD_EG1] = map::EG_AMT.at(p.mod_vco_eg1_amt);
    t[FM] = map::FM_INDEX.at(p.fm_amt);
    for (i, k) in [p.vco_level, p.ring_level, p.mod_vco_level, p.noise_level]
        .into_iter()
        .enumerate()
    {
        t[GAIN + i] = map::LEVEL.at(k);
    }
    t[FOLD_KNOB] = p.fold.clamp(0.0, 10.0);
    t[FOLD_EG1] = map::EG_AMT.at(p.fold_eg1_amt);
    t[BIAS] = map::BIAS_V.at(p.bias);
    t[CUTOFF_LOG2] = libm::log2f(map::CUTOFF_HZ.at(p.cutoff));
    t[CUTOFF_EG1] = map::EG_AMT.at(p.cutoff_eg1_amt);
    t[Q_LOG2] = libm::log2f(map::Q.at(p.resonance));
    t[MODE] = map::FRACTION.at(p.filter_mode);
    t[BLEND] = map::FRACTION.at(p.blend);
    t[VOLUME] = map::FRACTION.at(p.volume);
    t
}

pub struct Engine {
    fs: f32,
    os: usize,
    patch: Patch,
    live: Live,
    midi_channel: f32,
    goal: [f32; N_SMOOTH],
    smooth: [f32; N_SMOOTH],
    smooth_a: f32,
    order: Order,
    vco: TzSine,
    modvco: HoldTri,
    noise: TiltNoise,
    fold: Wavefold,
    vcf: Svf2,
    eg: [DecayEnv; 2],
    eg_v: (f32, f32),
    button: bool,
    pending: bool,
    down: Oversampler,
    dc: f32,
    dc_a: f32,
    bay: Bay,
}

impl Engine {
    /// Engine at `sample_rate` (8 kHz to 384 kHz), start phases and noise from `seed`.
    pub fn new(sample_rate: f32, seed: u64) -> Self {
        let (os, factor) = if sample_rate <= 50_000.0 {
            (4, Factor::X4)
        } else if sample_rate <= 100_000.0 {
            (2, Factor::X2)
        } else {
            (1, Factor::X1)
        };
        let fs_os = sample_rate * os as f32;
        let mut rng = Rng::stream(seed, 1);
        let patch = Patch::default();
        let goal = targets(&patch);
        let eg = || {
            let mut e = DecayEnv::new(fs_os);
            e.set_options(DecayOptions {
                velocity_decay: false,
                jump_to_peak: true,
            });
            e.set_attack(0.0);
            e
        };
        let mut e = Self {
            fs: sample_rate,
            os,
            patch,
            live: Live::default(),
            midi_channel: 0.0,
            goal,
            smooth: goal,
            smooth_a: 1.0 - libm::expf(-1.0 / (SMOOTH_S * fs_os)),
            order: Order::Parallel,
            vco: TzSine::new(fs_os, rng.next_f32()),
            modvco: HoldTri::new(fs_os, rng.next_f32()),
            noise: TiltNoise::new(
                u64::from(rng.next_u32()) << 32 | u64::from(rng.next_u32()),
                fs_os,
                NOISE_RMS_V,
            ),
            fold: Wavefold::new(FOLD_A_V),
            vcf: Svf2::new(fs_os),
            eg: [eg(), eg()],
            eg_v: (0.0, 0.0),
            button: false,
            pending: false,
            down: Oversampler::new(factor),
            dc: 0.0,
            dc_a: 1.0 - libm::expf(-2.0 * core::f32::consts::PI * OUT_COUPLING_HZ / sample_rate),
            bay: Bay::new(),
        };
        e.apply_patch();
        e
    }

    pub fn patch(&self) -> &Patch {
        &self.patch
    }

    /// (EG1, EG2), volts, at the last oversampled sample.
    pub fn eg_volts(&self) -> (f32, f32) {
        self.eg_v
    }

    /// Everything that follows the patch: targets, ORDER, noise tilt, decay times.
    fn apply_patch(&mut self) {
        let p = self.patch;
        self.goal = targets(&p);
        self.order = Order::from_value(p.order);
        self.noise
            .set_tilt(map::tilt_db_per_oct(map::NOISE_TILT.at(p.noise_tone)));
        self.eg[0].set_decay(map::DECAY_S.at(p.eg1_decay));
        self.eg[1].set_decay(map::DECAY_S.at(p.eg2_decay));
    }

    /// Sets a control by id.
    pub fn set(&mut self, id: &str, v: f32) -> SetResult {
        let r = params::set(&mut self.patch, &mut self.live, id, v);
        if r == SetResult::Patch {
            self.apply_patch();
        }
        r
    }

    /// Program change: every control at once, without smoothing.
    pub fn set_patch(&mut self, p: &Patch) {
        self.patch = *p;
        self.apply_patch();
        self.smooth = self.goal;
    }

    /// A note triggers both envelopes while the sequencers are stopped [WM p.47]; while
    /// they run it transposes (W3).
    pub fn note_on(&mut self, _note: u8, velocity: u8) {
        if velocity > 0 && !self.live.run {
            self.pending = true;
        }
    }

    pub fn settle(&mut self, seconds: f64) {
        let mut buf = [0.0f32; BLOCK_FRAMES];
        let mut left = (seconds.max(0.0) * f64::from(self.fs)) as usize;
        while left > 0 {
            let n = left.min(BLOCK_FRAMES);
            self.process(&mut buf[..n]);
            left -= n;
        }
    }

    /// The TRIGGER line: a rising edge of the button, or a note (velocity 1).
    #[inline]
    fn triggers(&mut self) {
        let button = self.live.trigger >= 0.5;
        let hit = (button && !self.button) || self.pending;
        self.button = button;
        self.pending = false;
        if hit {
            for e in &mut self.eg {
                e.trigger(TRIGGER_VELOCITY);
            }
        }
    }

    /// One sample of the voice at the oversampled rate, volts at the VCA jack.
    #[inline]
    fn voice(&mut self) -> f32 {
        for (s, g) in self.smooth.iter_mut().zip(self.goal) {
            *s += (g - *s) * self.smooth_a;
        }
        let t = self.smooth;
        let eg1 = self.eg[0].process() * EG_PEAK_V;
        let eg2 = self.eg[1].process() * EG_PEAK_V;
        self.eg_v = (eg1, eg2);
        let pitch = |log2: f32, amt: f32| libm::exp2f(log2 + amt * eg1).min(PITCH_CEILING_HZ);
        let tri = self.modvco.step(pitch(t[MOD_LOG2], t[MOD_EG1]), false);
        let sine = self
            .vco
            .step(pitch(t[VCO_LOG2], t[VCO_EG1]), t[FM], tri / PEAK_V);
        let ring = RING.process(sine, tri);
        let noise = self.noise.process();
        let mixer = MIX.mix(
            [sine, ring, tri, noise],
            [t[GAIN], t[GAIN + 1], t[GAIN + 2], t[GAIN + 3]],
        );
        let gain = map::FOLD_GAIN.at((t[FOLD_KNOB] + t[FOLD_EG1] * eg1).clamp(0.0, 10.0));
        let bias = t[BIAS];
        let fc = libm::exp2f(t[CUTOFF_LOG2] + t[CUTOFF_EG1] * eg1);
        let q = libm::exp2f(t[Q_LOG2]);
        let mode = t[MODE];
        let fold = &mut self.fold;
        let mut vcw = |x: f32| soft_limit(fold.process(x, gain, bias), VCW_KNEE_V, VCW_LIMIT_V);
        let (vcw, vcf) = match self.order {
            Order::VcwVcf => {
                let w = vcw(mixer);
                (w, self.vcf.process(w, fc, q).morph(mode))
            }
            Order::Parallel => (vcw(mixer), self.vcf.process(mixer, fc, q).morph(mode)),
            Order::VcfVcw => {
                let f = self.vcf.process(mixer, fc, q).morph(mode);
                (vcw(f), f)
            }
        };
        let blended = crossfade(
            vca_linear(vcw, eg2, VCA_UNITY_V),
            vca_linear(vcf, eg2, VCA_UNITY_V),
            t[BLEND],
        );
        blended * t[VOLUME]
    }

    /// Renders `out.len()` mono frames (full scale 1.0).
    pub fn process(&mut self, out: &mut [f32]) {
        let mut buf = [0.0f32; 4];
        let mut o = [0.0f32; 1];
        let os = self.os;
        for x in out.iter_mut() {
            self.triggers();
            for b in buf[..os].iter_mut() {
                *b = self.voice();
            }
            self.down.downsample(&buf[..os], &mut o);
            self.dc += (o[0] - self.dc) * self.dc_a;
            *x = soft_limit((o[0] - self.dc) * OUT_PER_V, OUT_KNEE, 1.0);
        }
    }
}

impl kit::Instrument for Engine {
    const ID: &'static str = "whisk";
    const PATCH: &'static [kit::params::ControlInfo] = &params::PATCH_CONTROLS;
    const PATCH_VERSION: u32 = params::PATCH_VERSION;
    /// MIDI channel (0 omni, the default [WM p.47], or 1..16). The sequencer and clock
    /// settings follow with W3.
    const SETTINGS: &'static [&'static str] = &["midi_channel"];
    /// Both EGs' volts.
    const INDICATORS: &'static [&'static str] = &["eg1_v", "eg2_v"];
    const JACKS_IN: &'static [&'static str] = &jacks::INPUT_IDS;
    const JACKS_OUT: &'static [&'static str] = &jacks::OUTPUT_IDS;

    fn new(sample_rate: f32, seed: u64) -> Option<Self> {
        (8_000.0..=384_000.0)
            .contains(&sample_rate)
            .then(|| Engine::new(sample_rate, seed))
    }

    fn param_count() -> usize {
        params::PATCH_CONTROLS.len() + params::LIVE_CONTROLS.len() + params::ACTION_IDS.len()
    }

    fn param_id(i: usize) -> Option<&'static str> {
        let (np, nl) = (params::PATCH_CONTROLS.len(), params::LIVE_CONTROLS.len());
        if i < np {
            Some(params::PATCH_CONTROLS[i].id)
        } else if i < np + nl {
            Some(params::LIVE_CONTROLS[i - np].id)
        } else {
            params::ACTION_IDS.get(i - np - nl).copied()
        }
    }

    fn is_action(i: usize) -> bool {
        let n = params::PATCH_CONTROLS.len() + params::LIVE_CONTROLS.len();
        (n..n + params::ACTION_IDS.len()).contains(&i)
    }

    fn settle(&mut self, seconds: f64) {
        Engine::settle(self, seconds);
    }

    fn set(&mut self, i: usize, value: f32) -> bool {
        <Self as kit::Instrument>::param_id(i)
            .is_some_and(|id| Engine::set(self, id, value) != SetResult::Unknown)
    }

    fn get(&self, i: usize) -> f32 {
        <Self as kit::Instrument>::param_id(i)
            .and_then(|id| params::get(&self.patch, &self.live, id))
            .unwrap_or(f32::NAN)
    }

    fn load_patch(&mut self, values: &[f32]) {
        let mut patch = self.patch;
        let mut live = self.live;
        for (c, &v) in params::PATCH_CONTROLS.iter().zip(values) {
            params::set(&mut patch, &mut live, c.id, params::quantise(c, v));
        }
        self.set_patch(&patch);
    }

    fn note_on(&mut self, note: u8, velocity: u8) {
        Engine::note_on(self, note, velocity);
    }

    fn note_off(&mut self, _note: u8) {}

    fn set_settings(&mut self, values: &[f32]) {
        if let Some(c) = values.first().copied().filter(|c| c.is_finite()) {
            self.midi_channel = libm::roundf(c.clamp(0.0, 16.0));
        }
    }

    fn setting(&self, k: usize) -> f32 {
        match k {
            0 => self.midi_channel,
            _ => f32::NAN,
        }
    }

    fn setting_range(k: usize) -> Option<(f32, f32)> {
        (k == 0).then_some((0.0, 16.0))
    }

    fn setting_step(k: usize) -> Option<f32> {
        (k == 0).then_some(1.0)
    }

    fn latency_s(&self) -> Option<f64> {
        Some(f64::from(self.down.down_latency()) / f64::from(self.fs))
    }

    fn set_cable(&mut self, inp: usize, out: Option<usize>) {
        match out {
            Some(o) => {
                self.bay.connect(inp, o);
            }
            None => self.bay.disconnect(inp),
        }
    }

    fn cable(&self, inp: usize) -> Option<usize> {
        self.bay.source(inp)
    }

    fn set_jack_external(&mut self, inp: usize, v: Option<f32>) {
        self.bay.set_external(inp, v);
    }

    fn indicator(&self, k: usize) -> f32 {
        match k {
            0 => self.eg_v.0,
            1 => self.eg_v.1,
            _ => f32::NAN,
        }
    }

    fn process(&mut self, out: &mut [f32]) {
        Engine::process(self, out);
    }
}
