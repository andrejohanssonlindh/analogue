//! The Colander engine (C2.7): the voice parts wired as SPEC §1 draws them, played from
//! MIDI notes while the sequencers are stopped (D-112 row 27: both VCOs from C4, the
//! note's gate on both EGs, last-note priority).
//!
//! The voice runs at 4x up to 50 kHz, 2x up to 100 kHz and 1x above, as Kettle's, and is
//! decimated by `dsp::oversample`. Clock, rhythm generators and sequencers (C3) and the
//! patch bay's signals (C4) follow; until then the step volts and the MIDI transpose
//! while running are 0 V, and cables are stored (saved with a patch) but every input
//! reads its normal.
//!
//! Per oversampled sample:
//! - pitch per VCO: VCO FREQ + step + note (quantized together), fine tune, the 10 kHz
//!   ceiling, the CV input (crate::pitch);
//! - the oscillator sections (crate::osc) with their WAVE switches and sub divisors;
//! - the six levels into the mixer's soft limit, the ladder (crate::vcf) at the knob's
//!   cutoff moved by the VCF EG and VCF EG AMT;
//! - the VCA from the VCA EG, then VOLUME (crate::env). The output is `OUT_PER_V` full
//!   scale per volt at the VCA, AC-coupled at `OUT_COUPLING_HZ` and soft-limited above
//!   `OUT_KNEE` (D-112 row 18).

use crate::env::{EgMode, Envelopes, vca};
use crate::jacks::{self, Bay};
use crate::map;
use crate::osc::{Osc, Wave, sub_div};
use crate::params::{self, Live, Patch, SetResult};
use crate::pitch::{Pitch, Quantize, knob_v};
use crate::vcf::{Vcf, cutoff_hz, mix};
use dsp::oversample::{Factor, Oversampler};
use dsp::rng::Rng;
use dsp::softsat::soft_limit;
use kit::mono::{MonoEvent, MonoNotes, Priority};

/// Block size of `settle` and the render tools.
pub const BLOCK_FRAMES: usize = 128;
/// Full-scale output per volt at the VCA output (D-112 row 18).
pub const OUT_PER_V: f32 = 0.1;
/// Output stage: linear to `OUT_KNEE` full scale, then a soft bend below full scale.
pub const OUT_KNEE: f32 = 0.9;
/// Output coupling high-pass, Hz.
pub const OUT_COUPLING_HZ: f32 = 5.0;
/// Control smoothing time constant, seconds.
pub const SMOOTH_S: f32 = 0.002;
/// The MIDI note at 0 V: C4 (D-112 row 27).
pub const MIDI_ZERO_NOTE: u8 = 60;
/// Fine tune range, cents (SPEC §1).
pub const FINE_TUNE_CENTS: f32 = 50.0;

/// MIDI note as volts from C4.
#[inline]
pub fn note_volts(note: u8) -> f32 {
    (f32::from(note) - f32::from(MIDI_ZERO_NOTE)) / 12.0
}

/// Smoothed continuous controls, in physical units.
#[derive(Clone, Copy, Debug, Default)]
struct Targets {
    freq_v: [f32; 2],
    cutoff_oct: f32,
    res: f32,
    eg_oct: f32,
    volume: f32,
    levels: [f32; 6],
}

const N_SMOOTH: usize = 12;

impl Targets {
    fn of(p: &Patch) -> Self {
        Self {
            freq_v: [knob_v(p.vco1_freq), knob_v(p.vco2_freq)],
            cutoff_oct: libm::log2f(map::CUTOFF_HZ.at(p.cutoff)),
            res: map::RESONANCE.at(p.resonance),
            eg_oct: map::VCF_EG_OCT.at(p.vcf_eg_amount),
            volume: map::VOLUME.at(p.volume),
            levels: [
                p.vco1_level,
                p.vco1_sub1_level,
                p.vco1_sub2_level,
                p.vco2_level,
                p.vco2_sub1_level,
                p.vco2_sub2_level,
            ]
            .map(|l| map::LEVEL.at(l)),
        }
    }

    fn arr(&self) -> [f32; N_SMOOTH] {
        let l = self.levels;
        [
            self.freq_v[0],
            self.freq_v[1],
            self.cutoff_oct,
            self.res,
            self.eg_oct,
            self.volume,
            l[0],
            l[1],
            l[2],
            l[3],
            l[4],
            l[5],
        ]
    }

    fn from_arr(a: [f32; N_SMOOTH]) -> Self {
        Self {
            freq_v: [a[0], a[1]],
            cutoff_oct: a[2],
            res: a[3],
            eg_oct: a[4],
            volume: a[5],
            levels: [a[6], a[7], a[8], a[9], a[10], a[11]],
        }
    }
}

/// Discrete controls, read once per change.
#[derive(Clone, Copy, Debug)]
struct Switches {
    wave: [Wave; 2],
    sub_index: [[f32; 2]; 2],
    quantize: Quantize,
    eg: EgMode,
}

impl Switches {
    fn of(p: &Patch) -> Self {
        Self {
            wave: [Wave::from_value(p.vco1_wave), Wave::from_value(p.vco2_wave)],
            sub_index: [
                [p.vco1_sub1_freq, p.vco1_sub2_freq],
                [p.vco2_sub1_freq, p.vco2_sub2_freq],
            ],
            quantize: Quantize::from_value(p.quantize),
            eg: EgMode::from_value(p.eg),
        }
    }
}

pub struct Engine {
    fs: f32,
    os: usize,
    patch: Patch,
    live: Live,
    midi_channel: f32,
    fine_cents: f32,
    targets: Targets,
    smooth: [f32; N_SMOOTH],
    smooth_a: f32,
    sw: Switches,
    osc: [Osc; 2],
    vcf: Vcf,
    env: Envelopes,
    eg_v: (f32, f32),
    down: Oversampler,
    dc: f32,
    dc_a: f32,
    notes: MonoNotes,
    note_v: f32,
    key_gate: bool,
    bay: Bay,
}

impl Engine {
    /// Engine at `sample_rate` (8 kHz to 384 kHz), random start phases from `seed`.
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
        let targets = Targets::of(&patch);
        let mut e = Self {
            fs: sample_rate,
            os,
            patch,
            live: Live::default(),
            midi_channel: 1.0,
            fine_cents: 0.0,
            targets,
            smooth: targets.arr(),
            smooth_a: 1.0 - libm::expf(-1.0 / (SMOOTH_S * fs_os)),
            sw: Switches::of(&patch),
            osc: [
                Osc::new(fs_os, rng.next_f32()),
                Osc::new(fs_os, rng.next_f32()),
            ],
            vcf: Vcf::new(fs_os),
            env: Envelopes::new(fs_os),
            eg_v: (0.0, 0.0),
            down: Oversampler::new(factor),
            dc: 0.0,
            dc_a: 1.0 - libm::expf(-2.0 * core::f32::consts::PI * OUT_COUPLING_HZ / sample_rate),
            notes: MonoNotes::new(Priority::Last),
            note_v: 0.0,
            key_gate: false,
            bay: Bay::new(),
        };
        e.apply_patch();
        e
    }

    pub fn patch(&self) -> &Patch {
        &self.patch
    }

    /// (VCF EG, VCA EG), volts, at the last oversampled sample.
    pub fn eg_volts(&self) -> (f32, f32) {
        self.eg_v
    }

    /// True while a key holds the gate.
    pub fn gate(&self) -> bool {
        self.key_gate
    }

    /// Everything that follows the patch: targets, switches, envelope times and modes.
    fn apply_patch(&mut self) {
        let p = self.patch;
        self.targets = Targets::of(&p);
        self.sw = Switches::of(&p);
        self.env.set_times(
            map::ATTACK_S.at(p.vcf_attack),
            map::DECAY_S.at(p.vcf_decay),
            map::ATTACK_S.at(p.vca_attack),
            map::DECAY_S.at(p.vca_decay),
        );
        self.env.set_held(self.sw.eg == EgMode::Held);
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
        self.smooth = self.targets.arr();
    }

    pub fn note_on(&mut self, note: u8, velocity: u8) {
        if velocity == 0 {
            return self.note_off(note);
        }
        let ev = self.notes.press(note.min(127), velocity);
        self.play(ev);
    }

    pub fn note_off(&mut self, note: u8) {
        let ev = self.notes.release(note.min(127));
        self.play(ev);
    }

    fn play(&mut self, ev: MonoEvent) {
        match ev {
            MonoEvent::None => {}
            MonoEvent::Play { note, legato, .. } => {
                self.note_v = note_volts(note);
                if !legato {
                    self.key_gate = true;
                    self.env.gate(true);
                }
            }
            MonoEvent::Release => {
                self.key_gate = false;
                self.env.gate(false);
            }
        }
    }

    /// Channel messages: CC 120 and 123 (all sound / notes off).
    pub fn midi_message(&mut self, status: u8, d1: u8, _d2: u8) {
        if status == 0xB0 && matches!(d1, 120 | 123) {
            let ev = self.notes.clear();
            self.play(ev);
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

    /// One sample of the voice at the oversampled rate, volts at the VCA output.
    #[inline]
    fn voice(&mut self) -> f32 {
        let goal = self.targets.arr();
        for (s, g) in self.smooth.iter_mut().zip(goal) {
            *s += (g - *s) * self.smooth_a;
        }
        let t = Targets::from_arr(self.smooth);
        let sw = self.sw;
        let mut src = [0.0f32; 6];
        for i in 0..2 {
            let hz = Pitch {
                knob_v: t.freq_v[i],
                step_v: 0.0,
                transpose_v: self.note_v,
                fine_cents: self.fine_cents,
                cv_v: 0.0,
            }
            .hz(sw.quantize);
            let div = [
                sub_div(sw.sub_index[i][0], 0.0),
                sub_div(sw.sub_index[i][1], 0.0),
            ];
            let o = self.osc[i].step(hz, sw.wave[i], None, div);
            src[3 * i] = o.vco;
            src[3 * i + 1] = o.sub1;
            src[3 * i + 2] = o.sub2;
        }
        let (vcf_eg, vca_eg) = self.env.process();
        self.eg_v = (vcf_eg, vca_eg);
        let fc = cutoff_hz(libm::exp2f(t.cutoff_oct), vcf_eg, t.eg_oct, 0.0);
        let y = self.vcf.process(mix(src, t.levels), fc, t.res);
        vca(y, vca_eg, 0.0, t.volume)
    }

    /// Renders `out.len()` mono frames (full scale 1.0).
    pub fn process(&mut self, out: &mut [f32]) {
        let mut buf = [0.0f32; 4];
        let mut o = [0.0f32; 1];
        let os = self.os;
        for x in out.iter_mut() {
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
    const ID: &'static str = "colander";
    const PATCH: &'static [kit::params::ControlInfo] = &params::PATCH_CONTROLS;
    const PATCH_VERSION: u32 = params::PATCH_VERSION;
    /// MIDI channel (0 omni, default 1) and fine tune (±50 cents, default 0; kept across
    /// power cycles on the original [CM p.40]). Transport, note priority and rhythm logic
    /// follow with C3.5.
    const SETTINGS: &'static [&'static str] = &["midi_channel", "fine_tune"];
    /// Both EGs' volts and the key gate.
    const INDICATORS: &'static [&'static str] = &["vcf_eg_v", "vca_eg_v", "gate"];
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

    fn note_off(&mut self, note: u8) {
        Engine::note_off(self, note);
    }

    fn midi_message(&mut self, status: u8, d1: u8, d2: u8) {
        Engine::midi_message(self, status, d1, d2);
    }

    fn set_settings(&mut self, values: &[f32]) {
        let ok = |k: usize| values.get(k).copied().filter(|c| c.is_finite());
        if let Some(c) = ok(0) {
            self.midi_channel = libm::roundf(c.clamp(0.0, 16.0));
        }
        if let Some(c) = ok(1) {
            self.fine_cents = c.clamp(-FINE_TUNE_CENTS, FINE_TUNE_CENTS);
        }
    }

    fn setting(&self, k: usize) -> f32 {
        match k {
            0 => self.midi_channel,
            1 => self.fine_cents,
            _ => f32::NAN,
        }
    }

    fn setting_range(k: usize) -> Option<(f32, f32)> {
        match k {
            0 => Some((0.0, 16.0)),
            1 => Some((-FINE_TUNE_CENTS, FINE_TUNE_CENTS)),
            _ => None,
        }
    }

    fn setting_step(k: usize) -> Option<f32> {
        match k {
            0 => Some(1.0),
            _ => None,
        }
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
            2 => f32::from(u8::from(self.key_gate)),
            _ => f32::NAN,
        }
    }

    fn process(&mut self, out: &mut [f32]) {
        Engine::process(self, out);
    }
}
