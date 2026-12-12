//! Kettle: a monophonic analog percussion voice with an 8-step sequencer
//! (docs/instruments/kettle/PLAN.md, spec/kettle/SPEC.md).
//!
//! K2.4: the voice. Two triangle/square VCOs (`dsp::vco`) with linear 1→2 FM and hard
//! sync; white/pink noise (`dsp::pink`); the three-input mixer saturating into the
//! filter (`dsp::softsat`); the transistor ladder, LP or HP (`dsp::ladder_bjt`); three
//! attack-decay envelopes (`dsp::decay_env`): VCO pitch, VCF cutoff and VCA. The voice
//! runs at 4x up to 48 kHz (2x up to 96 kHz, 1x above) and is decimated by
//! `dsp::oversample`.
//!
//! Sequencer (K3.1, `kit::stepseq`): 8 steps of pitch and velocity on the internal TEMPO
//! clock. A step that starts inside a host sample fires the envelopes at the matching
//! oversampled sub-sample. RUN starts from the current step and plays it; ADVANCE moves to
//! the next step without playing (the step pitch follows at once); TRIGGER plays the
//! current step without moving [KV][KS]. The step pitch goes to the VCOs as SEQ PITCH MOD
//! routes it. Play mode: with the sequencer stopped, a note-on is a hit at the note's
//! pitch (C4 = 0 V) and velocity (K3.3, D-067).
//!
//! Patch bay (K4.1, `kit::patchbay`, D-065): 15 inputs and 9 outputs (`jacks`). Inputs
//! read the outputs of the previous oversampled sample. Unpatched, TRIGGER and VELOCITY
//! follow the sequencer, and EXT AUDIO and VCF MOD take the noise; a cable replaces that
//! normal. The other inputs add to their knob or pitch. ADV/CLOCK edges step the
//! sequencer and replace the TEMPO clock while patched; RUN/STOP gates start (without
//! playing) and stop it.
//!
//! Levels (D-063): the VCOs are ±5 V; full-level noise is 2.5 V RMS over the audio band;
//! the output is `OUT_PER_V` full scale per volt at the VCA, AC-coupled at
//! `OUT_COUPLING_HZ` (a subsonic or stalled VCO does not leave a DC offset).

#![cfg_attr(not(test), no_std)]

pub mod jacks;
pub mod map;
pub mod params;

use dsp::decay_env::DecayEnv;
use dsp::ladder_bjt::{LadderBjt, LadderConfig, Mode};
use dsp::oversample::{Factor, Oversampler};
use dsp::pink::ColourNoise;
use dsp::rng::Rng;
use dsp::softsat::{MIXER_LIMIT_V, saturate, soft_limit};
use dsp::vco::{Vco, hz_from_volts, linear_fm_hz};
use jacks::Gate;
use kit::gate::Pulse;
use kit::midiclock::{ClockEvent, MidiClock};

/// `hits` wraps here so the indicator stays an exact f32 integer.
const HITS_MASK: u32 = (1 << 24) - 1;
use kit::patchbay::PatchBay;
use kit::stepseq::StepSeq;
use params::{Live, Patch, SetResult};

/// Block size of `settle` and the render tools.
pub const BLOCK_FRAMES: usize = 128;
/// Full-scale output per volt at the VCA output (D-063).
pub const OUT_PER_V: f32 = 0.1;
/// Output stage: linear to `OUT_KNEE` full scale, then a soft bend that never passes
/// full scale (D-068).
pub const OUT_KNEE: f32 = 0.9;
/// Full-level noise into the mixer: volts per unit of the noise source (unit RMS over
/// the band at 48 kHz) (D-063).
pub const NOISE_V: f32 = 2.5;
/// NOISE / VCF MOD at 10: cutoff swing in octaves per unit RMS of the noise per sample,
/// the same at every host rate (D-058, D-063).
pub const NOISE_MOD_OCT: f32 = 2.0;
/// VCA attack, seconds: FAST and SLOW [KV][KS].
pub const VCA_ATTACK_FAST_S: f32 = 0.001;
pub const VCA_ATTACK_SLOW_S: f32 = 0.1;
/// VCO and VCF envelope attack (D-060).
pub const EG_ATTACK_S: f32 = 0.001;
/// Output coupling high-pass, Hz (D-063, UNVERIFIED).
pub const OUT_COUPLING_HZ: f32 = 5.0;
/// Control smoothing time constant, seconds.
pub const SMOOTH_S: f32 = 0.002;
/// Steps in the sequence [KV][KS].
pub const STEPS: usize = 8;
/// MIDI clock ticks (24 per quarter note) per step for each SCALE position: 1/4, 1/8,
/// 1/8T, 1/16, 1/16T, 1/32 (D-059).
pub const SCALE_TICKS: [u32; 6] = [24, 12, 8, 6, 4, 3];
/// Note that is 0 V of step pitch.
pub const PITCH_REF_NOTE: u8 = 60;

/// C0-based volts of a frequency.
#[inline]
fn volts_of_hz(hz: f32) -> f32 {
    libm::log2f(hz / dsp::vco::C0_HZ)
}

/// One-pole smoother for a control value.
#[derive(Clone, Copy, Debug)]
struct Smooth {
    y: f32,
    a: f32,
}

impl Smooth {
    fn new(y: f32, fs: f32) -> Self {
        Self {
            y,
            a: 1.0 - libm::expf(-1.0 / (SMOOTH_S * fs)),
        }
    }
    #[inline]
    fn next(&mut self, target: f32) -> f32 {
        self.y += (target - self.y) * self.a;
        self.y
    }
}

/// Smoothed continuous controls, in physical units.
#[derive(Clone, Copy, Debug)]
struct Targets {
    vco1_v: f32,
    vco2_v: f32,
    vco1_eg: f32,
    vco2_eg: f32,
    fm: f32,
    l1: f32,
    l2: f32,
    ln: f32,
    cutoff_v: f32,
    vcf_eg: f32,
    noise_mod: f32,
    res: f32,
    volume: f32,
}

impl Targets {
    fn of(p: &Patch, live: &Live) -> Self {
        Self {
            vco1_v: volts_of_hz(map::VCO_FREQ_HZ.at(p.vco1_freq)),
            vco2_v: volts_of_hz(map::VCO_FREQ_HZ.at(p.vco2_freq)),
            vco1_eg: map::VCO_EG_OCT.at(p.vco1_eg_amount),
            vco2_eg: map::VCO_EG_OCT.at(p.vco2_eg_amount),
            fm: map::FM_DEPTH.at(p.fm_amount),
            l1: map::LEVEL.at(p.vco1_level),
            l2: map::LEVEL.at(p.vco2_level),
            ln: map::LEVEL.at(p.noise_level),
            cutoff_v: volts_of_hz(map::CUTOFF_HZ.at(p.vcf_cutoff)),
            vcf_eg: map::VCF_EG_OCT.at(p.vcf_eg_amount),
            noise_mod: map::VCF_NOISE_MOD.at(p.vcf_noise_mod),
            res: map::RESONANCE.at(p.vcf_resonance),
            volume: map::VOLUME.at(live.volume),
        }
    }
}

struct Smoothers([Smooth; 13]);

impl Smoothers {
    fn new(t: &Targets, fs: f32) -> Self {
        let v = Self::arr(t);
        Self(core::array::from_fn(|i| Smooth::new(v[i], fs)))
    }
    fn arr(t: &Targets) -> [f32; 13] {
        [
            t.vco1_v,
            t.vco2_v,
            t.vco1_eg,
            t.vco2_eg,
            t.fm,
            t.l1,
            t.l2,
            t.ln,
            t.cutoff_v,
            t.vcf_eg,
            t.noise_mod,
            t.res,
            t.volume,
        ]
    }
    #[inline]
    fn next(&mut self, t: &Targets) -> Targets {
        let v = Self::arr(t);
        let mut o = [0.0f32; 13];
        for i in 0..13 {
            o[i] = self.0[i].next(v[i]);
        }
        Targets {
            vco1_v: o[0],
            vco2_v: o[1],
            vco1_eg: o[2],
            vco2_eg: o[3],
            fm: o[4],
            l1: o[5],
            l2: o[6],
            ln: o[7],
            cutoff_v: o[8],
            vcf_eg: o[9],
            noise_mod: o[10],
            res: o[11],
            volume: o[12],
        }
    }
}

/// The Kettle engine.
pub struct Engine {
    fs: f32,
    os: usize,
    fs_os: f32,
    patch: Patch,
    live: Live,
    midi_channel: f32,
    /// Clock source setting: 0 internal (TEMPO), 1 MIDI clock.
    clock_source: f32,
    /// The MIDI clock follower (kit::midiclock; the first tick after START plays step 1).
    midi_clock: MidiClock,
    targets: Targets,
    smooth: Smoothers,
    vco1: Vco,
    vco2: Vco,
    noise: ColourNoise,
    ladder: LadderBjt,
    env_vco: DecayEnv,
    env_vcf: DecayEnv,
    env_vca: DecayEnv,
    down: Oversampler,
    /// Scales the oversampled noise to unit RMS per sample for the cutoff modulation.
    noise_mod_norm: f32,
    /// Output coupling: low-pass state and coefficient (output = input - low-pass).
    dc: f32,
    dc_a: f32,
    seq: StepSeq<STEPS>,
    /// Step pitch in volts (0 V = `PITCH_REF_NOTE`) and the last hit's velocity.
    step_v: f32,
    velocity: f32,
    /// Velocity of the current step (0..1), for the VELOCITY output and normal.
    step_vel: f32,
    bay: PatchBay<{ jacks::INPUTS }, { jacks::OUTPUTS }>,
    /// Output jacks at the last oversampled sample, volts.
    outs: [f32; jacks::OUTPUTS],
    /// The TRIGGER output pulse (oversampled samples).
    trig: Pulse,
    gate_trigger: Gate,
    /// Voice triggers so far, modulo 2^24 (indicator `hits`).
    hits: u32,
    gate_run: Gate,
    gate_clock: Gate,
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
        let live = Live::default();
        let targets = Targets::of(&patch, &live);
        let mut e = Self {
            fs: sample_rate,
            os,
            fs_os,
            patch,
            live,
            midi_channel: 0.0,
            clock_source: 0.0,
            midi_clock: MidiClock::new(),
            targets,
            smooth: Smoothers::new(&targets, fs_os),
            vco1: Vco::new(fs_os, rng.next_f32()),
            vco2: Vco::new(fs_os, rng.next_f32()),
            noise: ColourNoise::new(Rng::stream(seed, 2).next_u32().into(), fs_os),
            // D-062's laws, passed explicitly (J10/J12): they are the dsp default today.
            ladder: LadderBjt::with_config(LadderConfig::default()),
            env_vco: DecayEnv::new(fs_os),
            env_vcf: DecayEnv::new(fs_os),
            env_vca: DecayEnv::new(fs_os),
            down: Oversampler::new(factor),
            noise_mod_norm: libm::sqrtf(48_000.0 / fs_os),
            dc: 0.0,
            dc_a: 1.0 - libm::expf(-2.0 * core::f32::consts::PI * OUT_COUPLING_HZ / sample_rate),
            seq: StepSeq::new(f64::from(sample_rate)),
            step_v: 0.0,
            velocity: 1.0,
            step_vel: 1.0,
            bay: PatchBay::new(),
            outs: [0.0; jacks::OUTPUTS],
            trig: Pulse::new(jacks::TRIGGER_OUT_S, fs_os),
            gate_trigger: jacks::gate(),
            hits: 0,
            gate_run: jacks::gate(),
            gate_clock: jacks::gate(),
        };
        e.apply_patch();
        e
    }

    pub fn patch(&self) -> &Patch {
        &self.patch
    }

    /// Envelope levels (VCO, VCF, VCA), for tests and measurement taps.
    pub fn envelopes(&self) -> [f32; 3] {
        [
            self.env_vco.level(),
            self.env_vcf.level(),
            self.env_vca.level(),
        ]
    }

    /// Recomputes everything that follows from the patch (not per sample).
    fn apply_patch(&mut self) {
        let p = &self.patch;
        self.env_vco.set_attack(EG_ATTACK_S);
        self.env_vcf.set_attack(EG_ATTACK_S);
        self.env_vca.set_attack(if p.vca_slow_attack {
            VCA_ATTACK_SLOW_S
        } else {
            VCA_ATTACK_FAST_S
        });
        self.env_vco.set_decay(map::VCO_DECAY_S.at(p.vco_decay));
        self.env_vcf.set_decay(map::VCF_DECAY_S.at(p.vcf_decay));
        self.env_vca.set_decay(map::VCA_DECAY_S.at(p.vca_decay));
        self.targets = Targets::of(&self.patch, &self.live);
    }

    /// Pitch (volts) and velocity (0..1) of step `i`.
    pub fn step_values(&self, i: usize) -> (f32, f32) {
        let p = &self.patch;
        let (pitch, vel) = match i {
            0 => (p.pitch_1, p.velocity_1),
            1 => (p.pitch_2, p.velocity_2),
            2 => (p.pitch_3, p.velocity_3),
            3 => (p.pitch_4, p.velocity_4),
            4 => (p.pitch_5, p.velocity_5),
            5 => (p.pitch_6, p.velocity_6),
            6 => (p.pitch_7, p.velocity_7),
            _ => (p.pitch_8, p.velocity_8),
        };
        (
            map::STEP_PITCH_ST.at(pitch) / 12.0,
            map::STEP_VELOCITY.at(vel),
        )
    }

    /// The sequencer's current step (for the step lights).
    pub fn current_step(&self) -> usize {
        self.seq.step()
    }

    /// Step pitch in volts now applied (0 V = C4).
    pub fn step_pitch_v(&self) -> f32 {
        self.step_v
    }

    /// True when the sequencer follows MIDI clock instead of TEMPO.
    #[inline]
    fn midi_clocked(&self) -> bool {
        self.clock_source >= 0.5
    }

    /// MIDI real-time messages, when the clock source is MIDI. START goes to step 1 and
    /// plays it on the first clock tick; CONTINUE resumes from the current step; STOP
    /// stops. While running, every `SCALE_TICKS` ticks is a step (D-066).
    pub fn midi_realtime(&mut self, status: u8) {
        if !self.midi_clocked() {
            return;
        }
        // A cable at ADV/CLOCK replaces the MIDI clock as it replaces TEMPO (D-066).
        if status == 0xF8 && !(self.live.run && !self.bay.is_patched(jacks::IN_ADV_CLOCK)) {
            return;
        }
        let k = (libm::roundf(self.live.clock_scale) as usize).min(SCALE_TICKS.len() - 1);
        match self.midi_clock.message(status, SCALE_TICKS[k] as f32) {
            ClockEvent::Start => {
                self.seq.reset();
                self.seq.set_running(true, false);
                self.live.run = true;
                self.go_to_step(0, false);
            }
            ClockEvent::Continue => {
                self.seq.set_running(true, false);
                self.live.run = true;
                let i = self.seq.step();
                self.go_to_step(i, false); // the step's pitch and velocity, after any note
            }
            ClockEvent::Stop => {
                self.seq.set_running(false, false);
                self.live.run = false;
            }
            ClockEvent::Downbeat => {
                let i = self.seq.step();
                self.go_to_step(i, true);
            }
            // Whole ticks per step: every boundary is on a tick.
            ClockEvent::Step | ClockEvent::StepIn(_) => {
                let i = self.seq.advance();
                self.go_to_step(i, true);
            }
            ClockEvent::None => {}
        }
    }

    /// Connects output jack `out` to input jack `inp` (`jacks` indices). False for a jack
    /// that does not exist.
    pub fn connect(&mut self, inp: usize, out: usize) -> bool {
        self.bay.connect(inp, out)
    }

    /// Removes the cable at input `inp`; the input returns to its normal.
    /// An unplugged gate input reads 0 V: a high gate falls (RUN/STOP stops the
    /// sequencer), and the next cable's rise is an edge.
    pub fn disconnect(&mut self, inp: usize) {
        self.bay.disconnect(inp);
        match inp {
            jacks::IN_TRIGGER => self.gate_trigger = jacks::gate(),
            jacks::IN_ADV_CLOCK => self.gate_clock = jacks::gate(),
            jacks::IN_RUN_STOP if self.gate_run.edge(0.0) == Some(false) => {
                self.seq.set_running(false, false);
                self.live.run = false;
            }
            _ => {}
        }
        self.apply_patch(); // decay inputs no longer offset the knobs
    }

    /// Cables as (input, output).
    pub fn cables(&self) -> impl Iterator<Item = (usize, usize)> + '_ {
        self.bay.cables()
    }

    /// True when input `inp` is patched (an internal cable or driven from outside, R2a).
    pub fn is_patched(&self, inp: usize) -> bool {
        self.bay.is_patched(inp)
    }

    /// Output jacks at the last oversampled sample, volts.
    pub fn outputs(&self) -> [f32; jacks::OUTPUTS] {
        self.outs
    }

    #[inline]
    fn input(&self, inp: usize, normal: f32) -> f32 {
        self.bay.read(inp, &self.outs, normal)
    }

    /// Velocity for a hit now: the VELOCITY input, normalled to the current step's.
    #[inline]
    fn velocity_in(&self) -> f32 {
        self.input(jacks::IN_VELOCITY, self.step_vel * jacks::VELOCITY_FULL_V)
            / jacks::VELOCITY_FULL_V
    }

    /// Moves to step `i`: its pitch and velocity apply at once. If `play`, the sequencer
    /// sends a trigger: out at the TRIGGER jack, and into the envelopes unless TRIGGER
    /// in is patched (the cable replaces that normal).
    fn go_to_step(&mut self, i: usize, play: bool) {
        let (pitch_v, vel) = self.step_values(i);
        self.step_v = pitch_v;
        self.step_vel = vel;
        if play {
            self.trig.fire();
            if !self.bay.is_patched(jacks::IN_TRIGGER) {
                self.hit(self.velocity_in());
            }
        }
    }

    /// Fires the three envelopes at velocity `v` (0..1).
    pub fn hit(&mut self, v: f32) {
        self.hits = self.hits.wrapping_add(1) & HITS_MASK;
        self.velocity = v.clamp(0.0, 1.0);
        self.env_vco.trigger(self.velocity);
        self.env_vcf.trigger(self.velocity);
        self.env_vca.trigger(self.velocity);
    }

    /// Sets a control by id. Actions run; their value is ignored.
    pub fn set(&mut self, id: &str, v: f32) -> SetResult {
        let was_running = self.live.run;
        let r = params::set(&mut self.patch, &mut self.live, id, v);
        match r {
            SetResult::Patch | SetResult::Live => self.apply_patch(),
            SetResult::Trigger => {
                let i = self.seq.trigger();
                self.go_to_step(i, true);
            }
            SetResult::Advance => {
                let i = self.seq.advance();
                self.go_to_step(i, false);
            }
            SetResult::Unknown => {}
        }
        if self.live.run != was_running {
            // The RUN button: starting plays the current step [KS].
            if let Some(i) = self.seq.set_running(self.live.run, true) {
                self.go_to_step(i, true);
            }
        }
        r
    }

    pub fn set_patch(&mut self, p: &Patch) {
        self.patch = *p;
        self.apply_patch();
    }

    /// Play mode (K3.3, D-067): with the sequencer stopped, a note is a hit at the
    /// note's pitch (1 V/oct, C4 = 0 V, routed by SEQ PITCH MOD) and velocity. The
    /// PITCH and VELOCITY outputs follow it and TRIGGER out pulses. While the sequencer
    /// runs it owns the pitch and notes are ignored.
    pub fn note_on(&mut self, note: u8, velocity: u8) {
        if self.live.run {
            return;
        }
        self.step_v = (f32::from(note.min(127)) - f32::from(PITCH_REF_NOTE)) / 12.0;
        self.step_vel = f32::from(velocity.min(127)) / 127.0;
        self.trig.fire();
        self.hit(self.step_vel);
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
        self.gates();
        let t = self.smooth.next(&self.targets);
        let ev = self.env_vco.process();
        let ef = self.env_vcf.process();
        let ea = self.env_vca.process();
        let cv1 = self.input(jacks::IN_VCO1_CV, 0.0);
        let cv2 = self.input(jacks::IN_VCO2_CV, 0.0);
        let fm =
            (t.fm + self.input(jacks::IN_FM_AMOUNT, 0.0) / jacks::UNIPOLAR_FULL_V).clamp(0.0, 1.0);
        let ln = (t.ln + self.input(jacks::IN_NOISE_LEVEL, 0.0) / jacks::UNIPOLAR_FULL_V)
            .clamp(0.0, 1.0);
        let vca_cv = self.input(jacks::IN_VCA_CV, 0.0) / jacks::UNIPOLAR_FULL_V;
        let p = &self.patch;
        let route = map::pitch_route(p.seq_pitch_mod);

        let step1 = if route.vco1 { self.step_v } else { 0.0 };
        let step2 = if route.vco2 { self.step_v } else { 0.0 };
        let f1 = hz_from_volts(t.vco1_v + step1 + t.vco1_eg * ev + cv1);
        let s1 = self.vco1.step(f1, p.vco1_square, None);
        let f2 = linear_fm_hz(
            hz_from_volts(t.vco2_v + step2 + t.vco2_eg * ev + cv2),
            s1,
            fm,
        );
        let sync = if p.hard_sync {
            self.vco1.last_reset()
        } else {
            None
        };
        let s2 = self.vco2.step(f2, p.vco2_square, sync);
        let n = self.noise.process(p.noise_pink);
        let hp = p.vcf_hp;

        let ext = self.input(jacks::IN_EXT_AUDIO, NOISE_V * n);
        let mix = saturate(t.l1 * s1 + t.l2 * s2 + ln * ext, MIXER_LIMIT_V);
        let vcf_mod = if self.bay.is_patched(jacks::IN_VCF_MOD) {
            jacks::VCF_MOD_OCT_PER_V * self.input(jacks::IN_VCF_MOD, 0.0)
        } else {
            NOISE_MOD_OCT * self.noise_mod_norm * n
        };
        let cutoff_v = t.cutoff_v + t.vcf_eg * ef + t.noise_mod * vcf_mod;
        let mode = if hp { Mode::HighPass } else { Mode::LowPass };
        self.ladder.set(
            hz_from_volts(cutoff_v).min(24_000.0),
            self.fs_os,
            t.res,
            mode,
        );
        let y = self.ladder.process(mix);
        let vca = y * (ea + vca_cv).clamp(0.0, 1.0) * t.volume;
        let trig_high = self.trig.tick();
        self.outs = [
            vca,
            ea * jacks::EG_OUT_V,
            ef * jacks::EG_OUT_V,
            ev * jacks::EG_OUT_V,
            s1,
            s2,
            if trig_high { jacks::TRIGGER_OUT_V } else { 0.0 },
            self.step_vel * jacks::VELOCITY_FULL_V,
            self.step_v,
        ];
        vca
    }

    /// Gate inputs, once per oversampled sample: TRIGGER (when patched), ADV/CLOCK and
    /// RUN/STOP.
    #[inline]
    fn gates(&mut self) {
        if self.bay.is_patched(jacks::IN_TRIGGER) {
            let v = self.input(jacks::IN_TRIGGER, 0.0);
            if self.gate_trigger.edge(v) == Some(true) {
                self.hit(self.velocity_in());
            }
        }
        if self.bay.is_patched(jacks::IN_ADV_CLOCK) {
            let v = self.input(jacks::IN_ADV_CLOCK, 0.0);
            if self.gate_clock.edge(v) == Some(true) {
                let i = self.seq.clock();
                self.go_to_step(i, true);
            }
        }
        if self.bay.is_patched(jacks::IN_RUN_STOP) {
            let v = self.input(jacks::IN_RUN_STOP, 0.0);
            if let Some(on) = self.gate_run.edge(v) {
                // A gate starts without playing the current step [KS].
                self.seq.set_running(on, false);
                self.live.run = on;
                if on {
                    let i = self.seq.step();
                    self.go_to_step(i, false);
                }
            }
        }
    }

    /// Decay inputs, once per host sample while patched: they offset their knobs.
    fn decay_cvs(&mut self) {
        let p = self.patch;
        let off = |e: &Self, j| e.input(j, 0.0) * jacks::DECAY_DIAL_PER_V;
        if self.bay.is_patched(jacks::IN_VCO_DECAY) {
            let k = (p.vco_decay + off(self, jacks::IN_VCO_DECAY)).clamp(0.0, 10.0);
            self.env_vco.set_decay(map::VCO_DECAY_S.at(k));
        }
        if self.bay.is_patched(jacks::IN_VCF_DECAY) {
            let k = (p.vcf_decay + off(self, jacks::IN_VCF_DECAY)).clamp(0.0, 10.0);
            self.env_vcf.set_decay(map::VCF_DECAY_S.at(k));
        }
        if self.bay.is_patched(jacks::IN_VCA_DECAY) {
            let k = (p.vca_decay + off(self, jacks::IN_VCA_DECAY)).clamp(0.0, 10.0);
            self.env_vca.set_decay(map::VCA_DECAY_S.at(k));
        }
    }

    /// Renders `out.len()` mono frames (full scale 1.0).
    pub fn process(&mut self, out: &mut [f32]) {
        let mut buf = [0.0f32; 4];
        let mut o = [0.0f32; 1];
        let os = self.os;
        for x in out.iter_mut() {
            self.decay_cvs();
            let tempo_cv = self.input(jacks::IN_TEMPO, 0.0);
            let rate = f64::from(map::TEMPO_HZ.at(self.patch.tempo) * libm::exp2f(tempo_cv));
            // A step starting at fraction `at` of this interval fires before the first
            // oversampled sample at or after it. A cable at ADV/CLOCK replaces the clock.
            let internal = !self.bay.is_patched(jacks::IN_ADV_CLOCK) && !self.midi_clocked();
            let fire = internal.then(|| self.seq.tick(rate)).flatten().map(|h| {
                let j = libm::ceilf(h.at * os as f32) as usize;
                (h.step, j.saturating_sub(1).min(os - 1))
            });
            for (j, b) in buf[..os].iter_mut().enumerate() {
                if let Some((step, at)) = fire
                    && at == j
                {
                    self.go_to_step(step, true);
                }
                *b = self.voice();
            }
            self.down.downsample(&buf[..self.os], &mut o);
            self.dc += (o[0] - self.dc) * self.dc_a;
            *x = soft_limit((o[0] - self.dc) * OUT_PER_V, OUT_KNEE, 1.0);
        }
    }
}

impl kit::Instrument for Engine {
    const ID: &'static str = "kettle";
    const PATCH: &'static [kit::params::ControlInfo] = &params::PATCH_CONTROLS;
    const PATCH_VERSION: u32 = params::PATCH_VERSION;
    const SETTINGS: &'static [&'static str] = &["midi_channel", "clock_source"];
    /// `hits` counts voice triggers (modulo 2^24, exact in f32), `pitch_v` is the PITCH
    /// output and `velocity` the last hit's: a host sends them as MIDI notes (K5.4).
    const INDICATORS: &'static [&'static str] = &["step", "running", "hits", "pitch_v", "velocity"];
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
        if let Some(&c) = values.first().filter(|c| c.is_finite()) {
            self.midi_channel = libm::roundf(c.clamp(0.0, 16.0));
        }
        if let Some(&c) = values.get(1).filter(|c| c.is_finite()) {
            self.clock_source = libm::roundf(c.clamp(0.0, 1.0));
        }
    }

    fn setting(&self, k: usize) -> f32 {
        match k {
            0 => self.midi_channel,
            1 => self.clock_source,
            _ => f32::NAN,
        }
    }

    fn setting_range(k: usize) -> Option<(f32, f32)> {
        match k {
            0 => Some((0.0, 16.0)),
            1 => Some((0.0, 1.0)),
            _ => None,
        }
    }

    fn setting_step(k: usize) -> Option<f32> {
        (k < 2).then_some(1.0)
    }

    fn latency_s(&self) -> Option<f64> {
        Some(f64::from(self.down.down_latency()) / f64::from(self.fs))
    }

    fn midi_realtime(&mut self, status: u8) {
        Engine::midi_realtime(self, status);
    }

    fn set_cable(&mut self, inp: usize, out: Option<usize>) {
        match out {
            Some(o) => {
                self.connect(inp, o);
            }
            None => self.disconnect(inp),
        }
    }

    fn cable(&self, inp: usize) -> Option<usize> {
        self.bay.source(inp)
    }

    fn jack_out(&self, k: usize) -> f32 {
        self.outs.get(k).copied().unwrap_or(f32::NAN)
    }

    fn set_jack_external(&mut self, inp: usize, v: Option<f32>) {
        self.bay.set_external(inp, v);
    }

    fn indicator(&self, k: usize) -> f32 {
        match k {
            0 => self.current_step() as f32,
            1 => f32::from(u8::from(self.live.run)),
            2 => self.hits as f32,
            3 => self.step_v,
            4 => self.velocity,
            _ => f32::NAN,
        }
    }

    fn process(&mut self, out: &mut [f32]) {
        Engine::process(self, out);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn render(e: &mut Engine, seconds: f32) -> Vec<f32> {
        let mut v = vec![0.0f32; (seconds * e.fs) as usize];
        for c in v.chunks_mut(BLOCK_FRAMES) {
            e.process(c);
        }
        v
    }

    fn peak(x: &[f32]) -> f32 {
        x.iter().fold(0.0f32, |m, v| m.max(v.abs()))
    }

    #[test]
    fn silent_until_hit_then_a_decaying_hit() {
        for fs in [44_100.0, 48_000.0, 96_000.0, 192_000.0] {
            let mut e = Engine::new(fs, 1);
            let quiet = render(&mut e, 0.2);
            assert!(peak(&quiet) < 1e-6, "{fs}: {}", peak(&quiet));
            e.note_on(60, 127);
            let hit = render(&mut e, 2.0);
            let n = hit.len();
            let head = peak(&hit[..n / 10]);
            let tail = peak(&hit[n - n / 10..]);
            assert!(head > 0.05 && head < 1.0, "{fs}: head {head}");
            assert!(tail < 0.01 * head, "{fs}: tail {tail} vs {head}");
            assert!(hit.iter().all(|x| x.is_finite()));
        }
    }

    #[test]
    fn velocity_zero_is_silent_and_seeded_renders_repeat() {
        let mut e = Engine::new(48_000.0, 3);
        e.note_on(60, 0);
        assert!(peak(&render(&mut e, 0.5)) < 1e-6);
        let run = |seed| {
            let mut e = Engine::new(48_000.0, seed);
            e.set("noise_level", 8.0);
            e.note_on(55, 100);
            render(&mut e, 0.3)
        };
        assert_eq!(run(5), run(5));
        assert_ne!(run(5), run(6));
    }

    #[test]
    fn a_stalled_vco_leaves_no_dc_at_the_output() {
        // VCO 2 far below 1 Hz, hard-synced to VCO 1: its square sits at one level.
        let mut e = Engine::new(44_100.0, 1);
        for (id, v) in [
            ("vco1_level", 0.0),
            ("vco2_level", 10.0),
            ("vco2_square", 1.0),
            ("vco2_freq", 0.0),
            ("hard_sync", 1.0),
            ("vcf_cutoff", 10.0),
            ("vca_decay", 10.0),
        ] {
            e.set(id, v);
        }
        e.note_on(10, 127);
        let x = render(&mut e, 1.0);
        let tail = &x[x.len() - 4410..];
        let mean = tail.iter().map(|v| f64::from(*v)).sum::<f64>() / tail.len() as f64;
        assert!(mean.abs() < 0.01, "DC {mean}");
    }

    #[test]
    fn velocity_scales_all_three_envelopes() {
        let peaks = |vel: u8| {
            let mut e = Engine::new(48_000.0, 1);
            e.note_on(60, vel);
            let mut m = [0.0f32; 3];
            let mut buf = [0.0f32; 1];
            for _ in 0..480 {
                e.process(&mut buf);
                for (m, l) in m.iter_mut().zip(e.envelopes()) {
                    *m = m.max(l);
                }
            }
            m
        };
        let (full, half, zero) = (peaks(127), peaks(64), peaks(0));
        for i in 0..3 {
            assert!(full[i] > 0.9, "{i}: {full:?}");
            assert!(
                (half[i] / full[i] - 64.0 / 127.0).abs() < 0.02,
                "{i}: {half:?} vs {full:?}"
            );
            assert_eq!(zero[i], 0.0, "{i}");
        }
    }

    #[test]
    fn noise_mod_depth_is_the_same_at_every_rate() {
        for fs in [8_000.0f32, 48_000.0, 384_000.0] {
            let e = Engine::new(fs, 1);
            let os_rms = libm::sqrtf(e.fs_os / 48_000.0);
            assert!((e.noise_mod_norm * os_rms - 1.0).abs() < 1e-6, "{fs}");
        }
    }

    #[test]
    fn trigger_button_fires_without_a_note() {
        let mut e = Engine::new(48_000.0, 1);
        assert_eq!(e.set("trigger", 1.0), SetResult::Trigger);
        assert!(peak(&render(&mut e, 0.2)) > 0.05);
    }

    fn tempo_knob(hz: f32) -> f32 {
        let l = map::TEMPO_HZ;
        10.0 * libm::logf(hz / l.at_min) / libm::logf(l.at_max / l.at_min)
    }

    /// Base-rate sample indices at which the VCA envelope restarts its attack.
    fn hit_times(e: &mut Engine, frames: usize) -> Vec<usize> {
        let mut buf = [0.0f32; 1];
        let mut prev = e.envelopes()[2];
        let mut falling = true;
        let mut t = Vec::new();
        for i in 0..frames {
            e.process(&mut buf);
            let l = e.envelopes()[2];
            if l > prev && falling {
                t.push(i);
            }
            falling = l <= prev;
            prev = l;
        }
        t
    }

    #[test]
    fn sequencer_steps_land_on_the_grid() {
        // 120 BPM in sixteenths (8 steps/s) and audio rate (700 steps/s).
        for hz in [8.0f32, 700.0] {
            let mut e = Engine::new(48_000.0, 1);
            e.set("tempo", tempo_knob(hz));
            e.set("vca_decay", 0.0);
            e.set("run", 1.0);
            let period = 48_000.0 / f64::from(map::TEMPO_HZ.at(e.patch().tempo));
            let t = hit_times(&mut e, if hz < 10.0 { 48_000 } else { 4_800 });
            assert!(t.len() > 5, "{hz}: {t:?}");
            for (k, &ti) in t.iter().enumerate().skip(1) {
                let ideal = k as f64 * period;
                assert!(
                    (ti as f64 - ideal).abs() <= 1.0,
                    "{hz} Hz step {k}: {ti} vs {ideal}"
                );
            }
        }
    }

    #[test]
    fn transport_and_step_values() {
        let mut e = Engine::new(48_000.0, 1);
        e.set("pitch_2", 6.0); // +12 semitones
        e.set("velocity_2", 5.0);
        e.set("velocity_3", 0.0);
        // ADVANCE: moves and the pitch follows, nothing plays.
        assert_eq!(e.set("advance", 1.0), SetResult::Advance);
        assert_eq!(e.current_step(), 1);
        assert!((e.step_pitch_v() - 1.0).abs() < 1e-6);
        assert_eq!(e.envelopes(), [0.0; 3]);
        // TRIGGER: plays step 2's velocity, does not move.
        e.set("trigger", 1.0);
        let mut buf = [0.0f32; 480];
        e.process(&mut buf[..60]); // past the 1 ms attack
        assert_eq!(e.current_step(), 1);
        let l = e.envelopes()[2];
        assert!(l > 0.45 && l < 0.51, "velocity 5 of 10: {l}");
        // A step with velocity 0 is silent.
        let mut e = Engine::new(48_000.0, 1);
        e.set("velocity_1", 0.0);
        e.set("run", 1.0);
        e.process(&mut buf);
        assert_eq!(e.envelopes(), [0.0; 3]);
        // RUN plays the current step at once; stopping keeps the step.
        let mut e = Engine::new(48_000.0, 1);
        e.set("advance", 1.0);
        e.set("run", 1.0);
        e.process(&mut buf);
        assert!(e.envelopes()[2] > 0.5);
        e.set("run", 0.0);
        assert_eq!(e.current_step(), 1);
    }
}
