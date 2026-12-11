//! Engine: voices, voice allocation, modulation routing and the patch model.
//!
//! P9.1: N voices (default 5) with the full per-voice chain (`voice`), the global LFO,
//! wheel-mod, noise, glide/unison, pitch wheel, master tune, A-440 and the output stage.
//! Keys map to the keyboard CV as MIDI note n → (n − 36)/12 V (D-039).

#![cfg_attr(not(test), no_std)]

pub mod alloc;
pub mod params;
pub mod voice;

use dsp::blosc::VoiceOsc;
use dsp::lfo::{self, Lfo};
use dsp::noise::{AudioNoise, WheelNoise, wheel_rms};
use dsp::osc::{PULSE_HIGH_V, PW_FULL_V};
use dsp::output::OutputStage;
use dsp::perf::{Glide, pitch_bend_semis};
use dsp::rng::Rng;
use dsp::wmod::{self, WheelMod};

use alloc::{Action, Allocator, MAX_VOICES};
pub use params::{Live, Patch, SetResult};
use voice::{Shared, Voice};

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
/// Default slop (1 = typical instrument).
pub const DEFAULT_SLOP: f32 = 1.0;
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

/// Construction options.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Options {
    pub voices: usize,
    pub seed: u64,
    pub slop: f32,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            voices: DEFAULT_VOICES,
            seed: DEFAULT_SEED,
            slop: DEFAULT_SLOP,
        }
    }
}

/// The synthesiser engine. All memory is owned at construction; `process` never allocates.
pub struct Engine {
    sample_rate: f64,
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
}

impl Engine {
    /// Creates an engine for the given output sample rate in Hz with default options.
    pub fn new(sample_rate: f64) -> Self {
        Self::with_options(sample_rate, Options::default())
    }

    pub fn with_options(sample_rate: f64, o: Options) -> Self {
        let fs = sample_rate as f32;
        let n = o.voices.clamp(1, MAX_VOICES);
        let slop = o.slop.max(0.0);
        let mut rng = Rng::new(o.seed ^ 0x1f0_0000);
        let lfo_phase = if slop > 0.0 { rng.next_f32() } else { 0.0 };
        // One noise source feeds the audio mixer and the wheel-mod filter (SPEC §2.5).
        let noise_seed = o.seed ^ 0x0e15_e000;
        Self {
            sample_rate,
            n,
            voices: core::array::from_fn(|i| Voice::new(fs, o.seed, i as u32, slop)),
            alloc: Allocator::new(n),
            patch: Patch::default(),
            live: Live::default(),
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
        }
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

    /// Replace the whole patch (program change).
    pub fn set_patch(&mut self, p: &Patch) {
        self.patch = *p;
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
        for v in &mut self.voices[..self.n] {
            v.gate(false);
            v.tune();
        }
        self.alloc.reset();
    }

    /// Applies an event. Call between `process` calls at the event's sample position.
    pub fn handle(&mut self, event: Event) {
        match event {
            Event::NoteOn { note, .. } => {
                let note = note.min(127);
                match self.alloc.note_on(note) {
                    Action::Assign { voice, key, .. } => {
                        let v = &mut self.voices[voice];
                        v.key_v = key_v(key);
                        // A new gate edge also for a stolen voice: attack from its level.
                        v.gate(false);
                        v.gate(true);
                    }
                    Action::UnisonPitch { key, retrigger } => {
                        self.unison_target = key_v(key);
                        if retrigger {
                            for v in &mut self.voices[..self.n] {
                                v.gate(false);
                                v.gate(true);
                            }
                        }
                    }
                    _ => {}
                }
            }
            Event::NoteOff { note } => match self.alloc.note_off(note.min(127)) {
                Action::Release { voice } => self.voices[voice].gate(false),
                Action::UnisonPitch { key, .. } => self.unison_target = key_v(key),
                Action::UnisonRelease => {
                    for v in &mut self.voices[..self.n] {
                        v.gate(false);
                    }
                }
                _ => {}
            },
            Event::Retune => self.retune(),
        }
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
        let pitch_v =
            (master_tune_semis(live.master_tune) + pitch_bend_semis(live.pitch_wheel)) / 12.0;
        for o in out.iter_mut() {
            if self.ctl_left == 0 {
                self.ctl_left = BLOCK_FRAMES;
                for v in &mut self.voices[..self.n] {
                    v.control(&p, live.release_pedal);
                }
            }
            self.ctl_left -= 1;
            let l = self.lfo.process(p.lfo_freq, shapes);
            let wn = self.wheel_noise.process();
            let bus = self
                .wheel_mod
                .process(l, wn, p.wmod_source_mix, live.mod_wheel);
            let unison_v = if self.unison {
                Some(self.glide.process(self.unison_target, p.glide))
            } else {
                None
            };
            let shared = Shared {
                pitch_v,
                wmod: wmod::route(bus, wdest),
                noise: self.audio_noise.process(),
                unison_v,
            };
            let mut sum = 0.0;
            for v in &mut self.voices[..self.n] {
                sum += v.process(&p, &shared);
            }
            let ref_tone = self.a440.step(A440_HZ, 0.5 * PW_FULL_V);
            if live.a440 {
                sum += A440_LEVEL_VU * (2.0 * ref_tone.pulse / PULSE_HIGH_V - 1.0);
            }
            *o = self.output.process(sum, live.volume);
        }
    }
}

#[cfg(test)]
mod tests;
