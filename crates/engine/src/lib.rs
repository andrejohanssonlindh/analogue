//! Engine: voices, voice allocation, modulation routing and the patch model.
//!
//! P9.1: N voices (default 5) with the full per-voice chain (`voice`), the global LFO,
//! wheel-mod, noise, glide/unison, pitch wheel, master tune, A-440 and the output stage.
//! Keys map to the keyboard CV as MIDI note n → (n − 36)/12 V (D-039).
//! P9.3: global settings (`settings`) and per-sample knob smoothing with the optional
//! rev3 stepped mode (D-003, D-041).

#![cfg_attr(not(test), no_std)]

pub use kit::{alloc, arp};
pub mod params;
pub mod settings;
pub mod voice;

use dsp::blosc::VoiceOsc;
use dsp::filter::NlLadder4x4;
use dsp::lfo::{self, Lfo};
use dsp::noise::{AudioNoise, WheelNoise, wheel_rms};
use dsp::osc::{PULSE_HIGH_V, PW_FULL_V};
use dsp::output::OutputStage;
use dsp::oversample::{Factor, OversamplerN};
use dsp::perf::{Glide, pitch_bend_semis};
use dsp::rng::Rng;
use dsp::smooth::{Smoother, Steps};
use dsp::wmod::{self, WheelMod};

use alloc::{Action, Allocator, MAX_VOICES};
pub use params::{Live, Patch, SetResult};
use params::{PATCH_CONTROLS, PATCH_KNOBS};
pub use settings::{Quality, Settings};
use voice::{FilterIn, Shared, Voice};

/// Version of the DSP core this engine is built against.
pub const DSP_VERSION: &str = dsp::VERSION;

/// Frames per processing block; matches one Web Audio render quantum. Control-rate work
/// (envelope knobs, drift) runs once per block.
pub const BLOCK_FRAMES: usize = 128;

/// MIDI note at keyboard CV 0 V (the lowest key, C0 on the instrument; D-039).
pub const KEY_ZERO_NOTE: u8 = 36;
/// Default voice count [S2 2-4].
pub const DEFAULT_VOICES: usize = 5;
/// Default seed for tolerances, drift, noise and start phases.
pub const DEFAULT_SEED: u64 = 0x5eed_f1e5;
/// Warm-up the render CLI runs after loading a patch, seconds (`Engine::settle`).
pub const SETTLE_S: f64 = 1.0;
/// Knob smoothing time constant, seconds (D-003: a tuning value, 5 ms).
pub const KNOB_SMOOTH_S: f32 = 0.005;
/// Number of programmable knobs (smoothed).
const NK: usize = PATCH_KNOBS.len();
/// A-440 reference: 2.5 MHz / 5682 [S2 2-20].
pub const A440_HZ: f32 = 2.5e6 / 5682.0;
/// A-440 square level into the voice summer, voice units peak (UNVERIFIED, D-039).
pub const A440_LEVEL_VU: f32 = 0.5;
/// MASTER TUNE: semitones at the knob ends (controls.json, D-012).
pub const MASTER_TUNE_MIN_SEMIS: f32 = -0.676;
pub const MASTER_TUNE_MAX_SEMIS: f32 = 0.818;

/// Keyboard CV for a MIDI note, volts (D-039).
#[inline]
pub fn key_v(note: u8) -> f32 {
    (f32::from(note) - f32::from(KEY_ZERO_NOTE)) / 12.0
}

/// MASTER TUNE knob (−5..5) to semitones.
#[inline]
pub fn master_tune_semis(knob: f32) -> f32 {
    let t = (knob.clamp(-5.0, 5.0) + 5.0) / 10.0;
    MASTER_TUNE_MIN_SEMIS + t * (MASTER_TUNE_MAX_SEMIS - MASTER_TUNE_MIN_SEMIS)
}

/// A performance event applied at the start of the next `process` call.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Event {
    NoteOn {
        note: u8,
        velocity: u8,
    },
    NoteOff {
        note: u8,
    },
    /// TUNE: recalibrate the oscillators, drift to zero, assignment restarts at voice 1.
    Retune,
}

/// Construction options: the seed of every random element and the initial settings.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Options {
    pub seed: u64,
    pub settings: Settings,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            seed: DEFAULT_SEED,
            settings: Settings::default(),
        }
    }
}

/// Live controls that are smoothed (never stepped: analog, not read by the computer).
#[derive(Clone, Debug)]
struct LiveSmooth {
    master_tune: Smoother,
    volume: Smoother,
    pitch_wheel: Smoother,
    mod_wheel: Smoother,
}

/// The synthesiser engine. All memory is owned at construction; `process` never allocates.
pub struct Engine {
    sample_rate: f64,
    seed: u64,
    settings: Settings,
    n: usize,
    voices: [Voice; MAX_VOICES],
    alloc: Allocator,
    patch: Patch,
    live: Live,
    lfo: Lfo,
    audio_noise: AudioNoise,
    wheel_noise: WheelNoise,
    wheel_mod: WheelMod,
    glide: Glide,
    /// Unison: lowest held key's CV (the glide target), if a key is held or was last held.
    unison_target: f32,
    unison: bool,
    a440: VoiceOsc,
    output: OutputStage,
    /// Samples until the next control-rate step.
    ctl_left: usize,
    /// Programmable knobs, in `PATCH_KNOBS` order.
    knobs: [Smoother; NK],
    live_smooth: LiveSmooth,
    /// The voices' ladders, four voices per SIMD vector (D-042).
    lanes: [NlLadder4x4; LANE_GROUPS],
    /// The voices' filter resamplers in the same lanes (P13.3). Lane `l` of group `g`
    /// holds what voice `4g + l`'s own resamplers would; they reset on the same events.
    lane_os: [OversamplerN<LANES>; LANE_GROUPS],
    /// Arpeggiator (P15.3, D-053, post-original): gets the keys while `arp_on`.
    arp: arp::Arp,
    /// The arp switch and latch as last applied (`sync_arp`).
    arp_on: bool,
    arp_latch: bool,
    /// Tests: run each voice's scalar ladder instead of the lanes (reference for D-042).
    #[cfg(test)]
    scalar_ladders: bool,
    /// Tests: the lanes take each voice's own (scalar) resamplers, as before P13.3.
    #[cfg(test)]
    voice_resamplers: bool,
}

/// Voices per ladder vector, and vectors for `MAX_VOICES`.
const LANES: usize = 4;
const LANE_GROUPS: usize = MAX_VOICES.div_ceil(LANES);

fn smoother(fs: f32, v: f32) -> Smoother {
    let mut s = Smoother::new(v);
    s.set_time(fs, KNOB_SMOOTH_S);
    s.set_ramp(BLOCK_FRAMES as u32);
    s
}

impl Engine {
    /// Creates an engine for the given output sample rate in Hz with default options.
    pub fn new(sample_rate: f64) -> Self {
        Self::with_options(sample_rate, Options::default())
    }

    pub fn with_options(sample_rate: f64, o: Options) -> Self {
        let fs = sample_rate as f32;
        let settings = o.settings.clamped();
        let n = settings.voices;
        let slop = settings.slop;
        let mut rng = Rng::new(o.seed ^ 0x1f0_0000);
        let lfo_phase = if slop > 0.0 { rng.next_f32() } else { 0.0 };
        // One noise source feeds the audio mixer and the wheel-mod filter (SPEC §2.5).
        let noise_seed = o.seed ^ 0x0e15_e000;
        let patch = Patch::default();
        let knobs = params::patch_knobs(&patch);
        let live = Live::default();
        let mut e = Self {
            sample_rate,
            seed: o.seed,
            settings,
            n,
            voices: core::array::from_fn(|i| Voice::new(fs, o.seed, i as u32, slop)),
            alloc: Allocator::new(n),
            patch,
            live,
            lfo: Lfo::new(fs, lfo_phase),
            audio_noise: AudioNoise::new(noise_seed, fs),
            wheel_noise: WheelNoise::new(noise_seed, fs),
            wheel_mod: WheelMod::new(wheel_rms()),
            glide: Glide::new(fs, 0.0),
            unison_target: 0.0,
            unison: false,
            a440: VoiceOsc::new(fs, 0.0, 0.5 * PW_FULL_V),
            output: OutputStage::new(fs),
            ctl_left: 0,
            knobs: core::array::from_fn(|i| smoother(fs, knobs[i])),
            lanes: core::array::from_fn(|_| NlLadder4x4::new()),
            lane_os: core::array::from_fn(|_| OversamplerN::new(Factor::X4)),
            arp: arp::Arp::new(sample_rate, o.seed),
            arp_on: false,
            arp_latch: false,
            #[cfg(test)]
            scalar_ladders: false,
            #[cfg(test)]
            voice_resamplers: false,

            live_smooth: LiveSmooth {
                master_tune: smoother(fs, live.master_tune),
                volume: smoother(fs, live.volume),
                pitch_wheel: smoother(fs, live.pitch_wheel),
                mod_wheel: smoother(fs, live.mod_wheel),
            },
        };
        e.apply_quality_and_steps();
        e
    }

    pub fn settings(&self) -> &Settings {
        &self.settings
    }

    /// Apply global settings. A slop change rebuilds the voices (new tolerances, TUNE),
    /// and a voice-count or slop change releases every voice and restarts assignment.
    /// Allocation-free, but a slop change costs a TUNE per voice: not per sample.
    pub fn set_settings(&mut self, s: &Settings) {
        let s = s.clamped();
        let old = self.settings;
        self.settings = s;
        let fs = self.sample_rate as f32;
        if s.slop != old.slop {
            for (i, v) in self.voices.iter_mut().enumerate() {
                *v = Voice::new(fs, self.seed, i as u32, s.slop);
            }
        }
        if s.slop != old.slop || s.voices != old.voices {
            self.n = s.voices;
            self.alloc = Allocator::new(self.n);
            self.alloc.set_unison(self.unison);
            for v in &mut self.voices {
                v.gate(false);
            }
            for l in &mut self.lanes {
                l.reset();
            }
            // New voices (slop) start with fresh resamplers; on a voice-count change the
            // lanes restart too (released voices, restarted assignment).
            for o in &mut self.lane_os {
                o.reset();
            }
        }
        self.apply_quality_and_steps();
    }

    fn apply_quality_and_steps(&mut self) {
        let f = self.settings.quality.factor();
        for v in &mut self.voices {
            v.set_factor(f);
        }
        // As `Voice::set_factor`: a change of factor resets the resamplers.
        for o in &mut self.lane_os {
            if o.factor() != f {
                *o = OversamplerN::new(f);
            }
        }
        for (k, &ci) in self.knobs.iter_mut().zip(PATCH_KNOBS.iter()) {
            let c = &PATCH_CONTROLS[ci];
            k.set_steps((self.settings.stepped && c.levels > 1).then_some(Steps {
                min: c.min,
                max: c.max,
                levels: u32::from(c.levels),
            }));
        }
    }

    /// Drift of voice `i`'s OSC A and OSC B, volts (for tests and meters).
    pub fn voice_drift_v(&self, i: usize) -> (f32, f32) {
        self.voices[i].drift_v()
    }

    /// Cutoff the ladder of voice `i` last used, Hz (for tests and meters).
    pub fn voice_cutoff_hz(&self, i: usize) -> f32 {
        self.voices[i].cutoff_hz()
    }

    pub fn sample_rate(&self) -> f64 {
        self.sample_rate
    }

    pub fn voices(&self) -> usize {
        self.n
    }

    pub fn patch(&self) -> &Patch {
        &self.patch
    }

    pub fn live(&self) -> &Live {
        &self.live
    }

    /// Replace the whole patch (program change). Knob values jump (no smoothing).
    pub fn set_patch(&mut self, p: &Patch) {
        self.patch = *p;
        let v = params::patch_knobs(p);
        for (k, &x) in self.knobs.iter_mut().zip(v.iter()) {
            k.set_target(x);
            k.reset(k.target());
        }
        self.sync_unison();
    }

    /// Set one control by `spec/controls.json` id. `retune` runs the TUNE action.
    pub fn set(&mut self, id: &str, value: f32) -> SetResult {
        let r = params::set(&mut self.patch, &mut self.live, id, value);
        match r {
            SetResult::Patch => self.sync_unison(),
            SetResult::Retune => self.retune(),
            _ => {}
        }
        r
    }

    /// Key of voice `i` and whether its gate is open.
    pub fn voice_state(&self, i: usize) -> (Option<u8>, bool) {
        self.alloc.voice(i)
    }

    fn sync_unison(&mut self) {
        if self.patch.unison != self.unison {
            self.unison = self.patch.unison;
            self.alloc.set_unison(self.unison);
            for v in &mut self.voices[..self.n] {
                v.gate(false);
            }
        }
    }

    fn retune(&mut self) {
        // Every voice, not only the first `n`: a voice above the current count would
        // otherwise come back with its old drift when the count is raised.
        for v in &mut self.voices {
            v.gate(false);
            v.tune();
        }
        self.alloc.reset();
    }

    /// Applies an event. Call between `process` calls at the event's sample position.
    /// While the arp is on, keys go to it and it plays the voices (P15.3).
    pub fn handle(&mut self, event: Event) {
        match event {
            Event::NoteOn { note, velocity } => {
                let note = note.min(127);
                self.arp
                    .key_down(note, velocity, self.arp_on && self.arp_latch);
                if !self.arp_on {
                    self.voice_on(note, velocity);
                }
            }
            Event::NoteOff { note } => {
                let note = note.min(127);
                self.arp.key_up(note, self.arp_on && self.arp_latch);
                if !self.arp_on {
                    self.voice_off(note);
                }
            }
            Event::Retune => self.retune(),
        }
    }

    fn voice_on(&mut self, note: u8, velocity: u8) {
        let vel = self.settings.velocity_gain(velocity);
        match self.alloc.note_on(note) {
            Action::Assign { voice, key, .. } => {
                let v = &mut self.voices[voice];
                v.key_v = key_v(key);
                v.vel_gain = vel;
                // A new gate edge also for a stolen voice: attack from its level.
                v.gate(false);
                v.gate(true);
            }
            Action::UnisonPitch { key, retrigger } => {
                self.unison_target = key_v(key);
                if retrigger {
                    for v in &mut self.voices[..self.n] {
                        v.vel_gain = vel;
                        v.gate(false);
                        v.gate(true);
                    }
                }
            }
            _ => {}
        }
    }

    fn voice_off(&mut self, note: u8) {
        match self.alloc.note_off(note) {
            Action::Release { voice } => self.voices[voice].gate(false),
            Action::UnisonPitch { key, .. } => self.unison_target = key_v(key),
            Action::UnisonRelease => {
                for v in &mut self.voices[..self.n] {
                    v.gate(false);
                }
            }
            _ => {}
        }
    }

    fn play_arp(&mut self, out: &arp::OutBuf) {
        for &e in out.events() {
            match e {
                arp::Out::On { note, velocity } => self.voice_on(note, velocity),
                arp::Out::Off { note } => self.voice_off(note),
            }
        }
    }

    /// Apply the arp switch and latch from the panel. On: the held keys' voices are
    /// released and the arp takes the keys. Off: its notes end and the keys still held
    /// sound as usual. Latch off: notes no longer held leave the arp.
    fn sync_arp(&mut self) {
        let (on, latch) = (self.live.arp_on, self.live.arp_latch);
        if on == self.arp_on && latch == self.arp_latch {
            return;
        }
        let mut out = arp::OutBuf::default();
        if on && !self.arp_on {
            // Every key the voices hold, not only the arp's first MAX_KEYS: with the arp
            // on, note-offs no longer reach the voices (verifier P15.5 finding 4).
            for note in 0..=127u8 {
                if self.alloc.is_held(note) {
                    self.voice_off(note);
                }
            }
        } else if !on && self.arp_on {
            self.arp.stop(&mut out);
            self.play_arp(&out);
            self.arp.unlatch();
            let mut held = [(0u8, 0u8); arp::MAX_KEYS];
            let mut n = 0;
            for k in self.arp.held() {
                held[n] = k;
                n += 1;
            }
            for &(note, velocity) in &held[..n] {
                self.voice_on(note, velocity);
            }
        } else if on && self.arp_latch && !latch {
            self.arp.unlatch();
        }
        self.arp_on = on;
        self.arp_latch = latch;
    }

    /// Runs the engine for `seconds` with the output discarded: the power-on warm-up. The
    /// filter output reaches each final VCA through a 1.06 Hz coupling (C4164, R4460) that
    /// starts empty, so without it the first notes after construction or a patch change
    /// carry a decaying DC step (as the instrument would just after switch-on). Does not
    /// allocate.
    pub fn settle(&mut self, seconds: f64) {
        let mut buf = [0.0f32; BLOCK_FRAMES];
        let mut left = (seconds.max(0.0) * self.sample_rate) as usize;
        while left > 0 {
            let n = left.min(BLOCK_FRAMES);
            self.process(&mut buf[..n]);
            left -= n;
        }
    }

    /// Renders `out.len()` mono frames (full scale 1.0).
    pub fn process(&mut self, out: &mut [f32]) {
        let p = self.patch;
        let live = self.live;
        let shapes = lfo::Shapes {
            saw: p.lfo_saw,
            tri: p.lfo_tri,
            square: p.lfo_square,
        };
        let wdest = wmod::Dest {
            freq_a: p.wmod_freq_a,
            freq_b: p.wmod_freq_b,
            pw_a: p.wmod_pw_a,
            pw_b: p.wmod_pw_b,
            filter: p.wmod_filter,
        };
        self.sync_arp();
        let arp_params = arp::Params::from_panel(&arp::Panel {
            pattern: live.arp_pattern,
            octaves: live.arp_octaves,
            tempo: live.arp_tempo,
            division: live.arp_division,
            gate: live.arp_gate,
            swing: live.arp_swing,
            latch: live.arp_latch,
        });
        let mut arp_out = arp::OutBuf::default();
        let tuning_v = self.settings.tuning_v();
        let ratio = self.settings.quality.factor().ratio();
        let rate = self.sample_rate as f32 * ratio as f32;
        // Switches act at once; knobs go through their smoothers.
        let mut ps = p;
        let mut kv = [0.0f32; NK];
        let mut knobs_moving = true;
        for o in out.iter_mut() {
            if self.ctl_left == 0 {
                self.ctl_left = BLOCK_FRAMES;
                let targets = params::patch_knobs(&p);
                for (k, &t) in self.knobs.iter_mut().zip(targets.iter()) {
                    k.set_target(t);
                }
                let ls = &mut self.live_smooth;
                ls.master_tune.set_target(live.master_tune);
                ls.volume.set_target(live.volume);
                ls.pitch_wheel.set_target(live.pitch_wheel);
                ls.mod_wheel.set_target(live.mod_wheel);
                for (x, k) in kv.iter_mut().zip(self.knobs.iter()) {
                    *x = k.value();
                }
                params::set_patch_knobs(&mut ps, &kv);
                // Settled smoothers return their target every sample: skip them for
                // this block (P9.5).
                knobs_moving = !self.knobs.iter().all(Smoother::settled);
                for v in &mut self.voices[..self.n] {
                    v.control(&ps, live.release_pedal);
                }
            }
            self.ctl_left -= 1;
            if self.arp_on {
                self.arp.tick(&arp_params, &mut arp_out);
                if !arp_out.events().is_empty() {
                    self.play_arp(&arp_out);
                }
            }
            if knobs_moving {
                for (x, k) in kv.iter_mut().zip(self.knobs.iter_mut()) {
                    *x = k.next_value();
                }
                params::set_patch_knobs(&mut ps, &kv);
            }
            let ls = &mut self.live_smooth;
            let pitch_v = (master_tune_semis(ls.master_tune.next_value())
                + pitch_bend_semis(ls.pitch_wheel.next_value()))
                / 12.0
                + tuning_v;
            let wheel = ls.mod_wheel.next_value();
            let volume = ls.volume.next_value();
            let l = self.lfo.process(ps.lfo_freq, shapes);
            let wn = self.wheel_noise.process();
            let bus = self.wheel_mod.process(l, wn, ps.wmod_source_mix, wheel);
            let unison_v = if self.unison {
                Some(self.glide.process(self.unison_target, ps.glide))
            } else {
                None
            };
            let shared = Shared {
                pitch_v,
                wmod: wmod::route(bus, wdest),
                noise: self.audio_noise.process(),
                unison_v,
            };
            let n = self.n;
            #[cfg(test)]
            if self.scalar_ladders {
                let mut sum = 0.0;
                for v in &mut self.voices[..n] {
                    sum += v.process(&ps, &shared);
                }
                let ref_tone = self.a440.step(A440_HZ, 0.5 * PW_FULL_V);
                if live.a440 {
                    sum += A440_LEVEL_VU * (2.0 * ref_tone.pulse / PULSE_HIGH_V - 1.0);
                }
                *o = self.output.process(sum, volume);
                continue;
            }
            #[cfg(test)]
            let per_voice = self.voice_resamplers;
            #[cfg(not(test))]
            let per_voice = false;
            let mut fin = [FilterIn::default(); MAX_VOICES];
            for (f, v) in fin.iter_mut().zip(self.voices[..n].iter_mut()) {
                *f = if per_voice {
                    v.filter_in(&ps, &shared)
                } else {
                    v.filter_cv_in(&ps, &shared)
                };
            }
            // Per lane group: upsample, ladder per sub-sample, downsample (P13.3: the
            // resamplers run four voices per vector, as the ladders do, D-042).
            let mut down = [0.0f32; MAX_VOICES];
            for (g, (lane, os)) in self.lanes[..n.div_ceil(LANES)]
                .iter_mut()
                .zip(self.lane_os.iter_mut())
                .enumerate()
            {
                let base = g * LANES;
                let live = (n - base).min(LANES);
                let k: [f32; LANES] =
                    core::array::from_fn(|l| if l < live { fin[base + l].k } else { 0.0 });
                let mut up = [[0.0f32; LANES]; 4];
                if !per_voice {
                    let xb: [f32; LANES] =
                        core::array::from_fn(|l| if l < live { fin[base + l].base } else { 0.0 });
                    os.upsample(xb, &mut up);
                }
                let mut ys = [[0.0f32; LANES]; 4];
                for j in 0..ratio {
                    let fc: [f32; LANES] = core::array::from_fn(|l| {
                        if l < live {
                            fin[base + l].fc_hz[j]
                        } else {
                            1000.0
                        }
                    });
                    let x: [f32; LANES] = core::array::from_fn(|l| {
                        if l >= live {
                            0.0
                        } else if per_voice {
                            fin[base + l].x[j]
                        } else {
                            up[j][l] + fin[base + l].noise[j]
                        }
                    });
                    lane.set(fc, rate, k);
                    let y = lane.process(x);
                    for l in 0..live {
                        fin[base + l].x[j] = y[l];
                    }
                    ys[j] = y;
                }
                if !per_voice {
                    let d = os.downsample(&ys);
                    down[base..base + live].copy_from_slice(&d[..live]);
                }
            }
            let mut sum = 0.0;
            for ((f, v), &d) in fin.iter().zip(self.voices[..n].iter_mut()).zip(down.iter()) {
                sum += if per_voice {
                    v.filter_out(&f.x[..ratio], f.amp)
                } else {
                    v.post(d, f.amp)
                };
            }
            let ref_tone = self.a440.step(A440_HZ, 0.5 * PW_FULL_V);
            if live.a440 {
                sum += A440_LEVEL_VU * (2.0 * ref_tone.pulse / PULSE_HIGH_V - 1.0);
            }
            *o = self.output.process(sum, volume);
        }
    }
}

#[cfg(test)]
mod tests;

/// Settings from the host's array, in `SETTINGS` order (missing or non-finite values
/// take their defaults; the engine clamps the rest).
fn settings_from(v: &[f32]) -> Settings {
    let d = Settings::default();
    let at = |k: usize, def: f32| v.get(k).copied().filter(|x| x.is_finite()).unwrap_or(def);
    Settings {
        voices: at(0, d.voices as f32).max(0.0) as usize,
        slop: at(1, d.slop),
        quality: if at(2, 4.0) == 2.0 {
            Quality::Standard
        } else {
            Quality::High
        },
        stepped: at(3, 0.0) != 0.0,
        a4_hz: at(4, d.a4_hz),
        velocity: at(5, 0.0) != 0.0,
        midi_channel: at(6, 0.0).clamp(0.0, 16.0) as u8,
    }
}

/// The shared interface (kit::Instrument): WASM exports, web host and tools use this.
impl kit::Instrument for Engine {
    const ID: &'static str = "fivefold";
    const PATCH: &'static [kit::params::ControlInfo] = &params::PATCH_CONTROLS;
    const PATCH_VERSION: u32 = params::PATCH_VERSION;
    const SETTLE_S: f64 = SETTLE_S;
    const DEFAULT_SEED: u64 = DEFAULT_SEED;
    const SETTINGS: &'static [&'static str] = &[
        "voices",
        "slop",
        "quality",
        "stepped",
        "a4_hz",
        "velocity",
        "midi_channel",
    ];

    fn new(sample_rate: f32, seed: u64) -> Option<Self> {
        (8_000.0..=384_000.0).contains(&sample_rate).then(|| {
            Engine::with_options(
                f64::from(sample_rate),
                Options {
                    seed,
                    ..Options::default()
                },
            )
        })
    }

    fn with_settings(sample_rate: f32, seed: u64, settings: &[f32]) -> Option<Self> {
        (8_000.0..=384_000.0).contains(&sample_rate).then(|| {
            Engine::with_options(
                f64::from(sample_rate),
                Options {
                    seed,
                    settings: settings_from(settings),
                },
            )
        })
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
        let mut live = Live::default();
        for (c, &v) in params::PATCH_CONTROLS.iter().zip(values) {
            params::set(&mut patch, &mut live, c.id, params::quantise(c, v));
        }
        self.set_patch(&patch);
    }

    fn note_on(&mut self, note: u8, velocity: u8) {
        self.handle(Event::NoteOn { note, velocity });
    }

    fn note_off(&mut self, note: u8) {
        self.handle(Event::NoteOff { note });
    }

    fn set_settings(&mut self, v: &[f32]) {
        Engine::set_settings(self, &settings_from(v));
    }

    fn setting_range(k: usize) -> Option<(f32, f32)> {
        match k {
            0 => Some((1.0, MAX_VOICES as f32)),
            1 => Some((0.0, settings::SLOP_MAX)),
            2 => Some((2.0, 4.0)),
            3 | 5 => Some((0.0, 1.0)),
            4 => Some((settings::A4_MIN_HZ, settings::A4_MAX_HZ)),
            6 => Some((0.0, 16.0)),
            _ => None,
        }
    }

    fn setting_step(k: usize) -> Option<f32> {
        match k {
            0 | 3 | 5 | 6 => Some(1.0),
            2 => Some(2.0),
            _ => None,
        }
    }

    fn setting(&self, k: usize) -> f32 {
        let s = &self.settings;
        match k {
            0 => s.voices as f32,
            1 => s.slop,
            2 => match s.quality {
                Quality::Standard => 2.0,
                Quality::High => 4.0,
            },
            3 => f32::from(u8::from(s.stepped)),
            4 => s.a4_hz,
            5 => f32::from(u8::from(s.velocity)),
            6 => f32::from(s.midi_channel),
            _ => f32::NAN,
        }
    }

    fn process(&mut self, out: &mut [f32]) {
        Engine::process(self, out);
    }
}
