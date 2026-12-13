//! The Whisk engine (W2.6): the voice wired as SPEC §1 draws it, at the values of D-116,
//! triggered from the TRIGGER line: the TRIGGER button, MIDI notes while the sequencers
//! are stopped [WM p.47] and the sequencers' triggers through EG TRIG MIX.
//!
//! The voice runs at 4x up to 50 kHz, 2x up to 100 kHz and 1x above, and is decimated by
//! `dsp::oversample` (D-116: both oscillators at 4x at 48 kHz).
//!
//! Per output frame (W3.4, W3.5, D-130):
//! - the TEMPO clock (`kit::stepseq`, only while RUN is on, its first clock with RUN)
//!   drives CLOCK 1, CLOCK 1 drives CLOCK 2; a patched CLOCK jack replaces its normal;
//! - each clocked sequencer (`seq::Sequencers`) plays its bit: SEQ TRIG fires on an on
//!   bit, SEQ CV holds the last on bit's voltage through CV RANGE and the quantizer
//!   (`qtz`); the CV jacks take the unipolar setting;
//! - the trigger line: the button, a note, SEQ1 TRIG at 1 − EG TRIG MIX and SEQ2 TRIG at
//!   EG TRIG MIX, limited to 1, is the TRIGGER jack's normal; it fires EG1, and EG2 while
//!   EG2 TRIG is unpatched;
//! - CLOCK and SEQ TRIG pulses: 5 ms at 5 V, half the clock's period when that is
//!   shorter (D-117 row 24).
//!
//! - before the clocks: the panel's sequencer buttons and combos (`panel`, W3.5a), CHAIN
//!   SEQ, the BIT FLIP jacks (high: a flip at each clock) and the RESET jack's edges.
//!
//! - MIDI (W3.7, D-133): a clock tick or START makes MIDI the master clock (the CLOCK 1
//!   normal and CLOCK out), one step per `midi_ticks_per_step` ticks on kit::midiclock,
//!   the first tick after START the downbeat; it stays the master while any MIDI message
//!   comes within `MIDI_TIMEOUT_S`. START resets and runs, STOP stops, CONTINUE runs,
//!   Song Position 0 resets. A note transposes the quantizer's root by (note − 60)
//!   semitones and, while stopped, triggers. The host filters the channel.
//!
//! The other jacks (W4) follow; until then the M VCO SYNC is low and the other inputs
//! read their normals.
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
//!   order the ORDER switch picks; SEQ1 and SEQ2 CVs through their SEQ AMTs into the VCO
//!   and MOD VCO pitches and the cutoff (1 V/oct at QTZ) and the fold (1 V per unit);
//! - a linear VCA per path from EG2, BLEND, VOLUME. The output is `OUT_PER_V` full scale
//!   per volt at the VCA jack, AC-coupled at `OUT_COUPLING_HZ` and soft-limited above
//!   `OUT_KNEE` (D-116 row 21).

use crate::jacks::{self, Bay};
use crate::map;
use crate::panel::{Action, Buttons, Panel};
use crate::params::{self, Live, Patch, SetResult};
use crate::qtz;
use crate::seq::{SNAPSHOT_VALUES, STEPS, Sequencers, Snapshot};
use dsp::blend::{crossfade, vca_linear};
use dsp::decay_env::{DecayEnv, DecayOptions};
use dsp::oversample::{Factor, Oversampler, OversamplerN};
use dsp::ringmod::RingMod;
use dsp::rng::Rng;
use dsp::softmix::SoftMix;
use dsp::softsat::soft_limit;
use dsp::svf2::Svf2;
use dsp::tilt::TiltNoise;
use dsp::tzfm::{HoldTri, PEAK_V, TzSine};
use dsp::wavefold::Wavefold;
use kit::gate::{Gate, Pulse};
use kit::midiclock::{ClockEvent, MidiClock};
use kit::stepseq::StepSeq;

/// Block size of `settle` and the render tools.
pub const BLOCK_FRAMES: usize = 128;
/// Full-scale output per volt at the VCA jack (D-116 row 21).
pub const OUT_PER_V: f32 = 0.1;
/// Output stage: linear to `OUT_KNEE` full scale, then a soft bend below full scale.
pub const OUT_KNEE: f32 = 0.9;
/// Output coupling high-pass, Hz.
pub const OUT_COUPLING_HZ: f32 = 5.0;
/// The audio jacks decimated for per-frame readers (W4.3a); the VCA jack has the voice's
/// own decimator.
const AUDIO_JACKS: [usize; 4] = [
    jacks::OUT_MVCO,
    jacks::OUT_NOISE,
    jacks::OUT_MIXER,
    jacks::OUT_UMIX,
];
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
/// The VCF's output stage: identity to `VCF_KNEE_V`, then bent toward `VCF_LIMIT_V`, so the
/// resonant peak stays inside the VCA jack's ±5 V [WM p.40] (W4.1a, D-138; SPEC row 45).
pub const VCF_KNEE_V: f32 = 4.8;
pub const VCF_LIMIT_V: f32 = 5.0;
/// BLEND jack: ±5 V moves the crossfade its full travel each way (row 17).
pub const BLEND_PER_V: f32 = 0.2;
/// U MIX 1+2 output: identity to `UMIX_KNEE_V`, then bent toward `UMIX_LIMIT_V`, as the
/// mixer's sum (D-135).
pub const UMIX_KNEE_V: f32 = 4.8;
pub const UMIX_LIMIT_V: f32 = 5.0;
/// Noise level, volts RMS (D-116 row 8).
pub const NOISE_RMS_V: f32 = 2.5;
/// The noise source: identity to `NOISE_KNEE_V`, then bent toward `NOISE_LIMIT_V`, inside
/// the ±12 V rails (W4.3b, D-137; SPEC row 44, UNVERIFIED).
pub const NOISE_KNEE_V: f32 = 9.0;
pub const NOISE_LIMIT_V: f32 = 10.0;
/// The model's pitch ceiling for both oscillators, Hz: an implementation bound (D-126),
/// far above the knobs' ends, where EG1 can push the pitch 8 octaves up. At host rates
/// below about 11 kHz the voice's Nyquist is lower: there the ceiling is
/// `PITCH_CEILING_NYQUIST` of the oversampled rate (W2.8a).
pub const PITCH_CEILING_HZ: f32 = 20_000.0;
/// The pitch ceiling's bound as a fraction of the oversampled rate (W2.8a).
pub const PITCH_CEILING_NYQUIST: f32 = 0.45;
/// Mixer: channel gains 0..4, each channel soft-limited at 5 V towards 6 V, the sum at
/// 4.8 V towards 5 V (D-116 row 9).
pub const MIX: SoftMix = SoftMix::new(4.0, 5.0, 6.0, 4.8, 5.0);
/// Ring modulator: a·b/5 V, soft-limited at 4.8 V towards 5 V (D-116 row 7).
pub const RING: RingMod = RingMod::new(5.0, 4.8, 5.0);
/// TRIGGER button, MIDI notes and the jacks trigger at velocity 1 (D-116 row 20).
const TRIGGER_VELOCITY: f32 = 1.0;
/// CLOCK and TRIG outputs: `PULSE_S` at `PULSE_V`, or half the clock's period when that
/// is shorter (D-117 row 24).
pub const PULSE_V: f32 = 5.0;
pub const PULSE_S: f32 = 0.005;
/// MIDI stays the master clock while a MIDI message came within this time [WM p.47].
pub const MIDI_TIMEOUT_S: f32 = 5.0;
/// MIDI note with no transpose (D-117 row 36).
pub const MIDI_ROOT_NOTE: u8 = 60;
/// BUFFER's long holds (save; clear with RESET), seconds [WM p.17, p.37].
pub const BUFFER_HOLD_S: f32 = 1.0;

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
/// SEQ AMTs: VCO ← SEQ1, MOD VCO ← SEQ2, FOLD ← SEQ1, CUTOFF ← SEQ2.
const VCO_SEQ: usize = 18;
const MOD_SEQ: usize = 19;
const FOLD_SEQ: usize = 20;
const CUTOFF_SEQ: usize = 21;
const UMIX_LVL: usize = 22;
const N_SMOOTH: usize = 23;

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
    t[VCO_SEQ] = map::SEQ_AMT.at(p.vco_seq1_amt);
    t[MOD_SEQ] = map::SEQ_AMT.at(p.mod_vco_seq2_amt);
    t[FOLD_SEQ] = map::SEQ_AMT.at(p.fold_seq1_amt);
    t[CUTOFF_SEQ] = map::SEQ_AMT.at(p.cutoff_seq2_amt);
    t[UMIX_LVL] = map::FRACTION.at(p.umix1_level);
    t
}

/// A pulse output's length for a clock of `period` samples (0 = unknown), seconds.
fn pulse_len_s(period: u32, fs: f32) -> f32 {
    if period == 0 {
        PULSE_S
    } else {
        PULSE_S.min(0.5 * period as f32 / fs)
    }
}

/// One clock input: its gate, and the samples since and between its edges (0 until two
/// edges have come).
#[derive(Clone, Copy, Debug, Default)]
struct ClockIn {
    gate: Gate,
    seen: bool,
    since: u32,
    period: u32,
}

impl ClockIn {
    /// One sample: counts, and records the period at `edge`.
    #[inline]
    fn count(&mut self, edge: bool) {
        self.since = self.since.saturating_add(1);
        if edge {
            if self.seen {
                self.period = self.since;
            }
            self.seen = true;
            self.since = 0;
        }
    }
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
    /// M VCO, NOISE, MIXER and U MIX decimated for per-frame readers (W4.3a).
    down_jacks: OversamplerN<4>,
    /// The jacks as read once per frame (`jack_out`, the rack): the audio jacks decimated,
    /// the others their last value. Cables within the voice read `outs`.
    frame_outs: [f32; jacks::OUTPUTS],
    /// Each output's lowest and highest oversampled value since `take_jack_range`.
    jack_lo: [f32; jacks::OUTPUTS],
    jack_hi: [f32; jacks::OUTPUTS],
    dc: f32,
    /// The last output frame before the output's bend, full scale (tests).
    pre: f32,
    /// Both oscillators' pitch ceiling at this rate, Hz.
    ceiling: f32,
    dc_a: f32,
    bay: Bay,
    outs: [f32; jacks::OUTPUTS],
    seqs: Sequencers,
    tempo: StepSeq<1>,
    running: bool,
    clock_in: [ClockIn; 2],
    trigger_in: Gate,
    eg2_in: Gate,
    /// M VCO SYNC: the MOD VCO is held while high (row 3, threshold 2.5 V).
    sync_in: Gate,
    clock_out: Pulse,
    seq_trig: [Pulse; 2],
    /// Each sequencer's held (stored) voltage, and its SEQ CV after CV RANGE and QTZ.
    held: [f32; 2],
    seq_cv: [f32; 2],
    qtz_mode: usize,
    transpose_v: f32,
    unipolar: bool,
    panel: Panel,
    /// BUFFER: the saved pattern and quantizer mode.
    buffer: Option<(Snapshot, usize)>,
    /// RESET IN also recalls the buffer (a setting).
    reset_recalls: bool,
    /// Index into `map::MIDI_TICKS_PER_STEP`.
    midi_division: usize,
    bit_flip_in: [Gate; 2],
    /// Buttons pressed by `set` since the last frame: a press and its release within
    /// one block still last one frame (D-139).
    /// Presses seen in `set` and not yet given a frame, per button (BUTTON_IDS order), and
    /// each button's state at the last frame (D-139, W5.5c).
    taps: [u8; 9],
    last_down: [bool; 9],
    reset_in: Gate,
    midi: MidiClock,
    /// MIDI is the master clock; frames since the last MIDI message; a MIDI step due.
    midi_master: bool,
    midi_since: u32,
    midi_due: bool,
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
            down_jacks: OversamplerN::new(factor),
            frame_outs: [0.0; jacks::OUTPUTS],
            jack_lo: [f32::INFINITY; jacks::OUTPUTS],
            jack_hi: [f32::NEG_INFINITY; jacks::OUTPUTS],
            dc: 0.0,
            pre: 0.0,
            ceiling: PITCH_CEILING_HZ.min(PITCH_CEILING_NYQUIST * fs_os),
            dc_a: 1.0 - libm::expf(-2.0 * core::f32::consts::PI * OUT_COUPLING_HZ / sample_rate),
            bay: Bay::new(),
            outs: [0.0; jacks::OUTPUTS],
            seqs: Sequencers::new(seed),
            tempo: StepSeq::new(f64::from(sample_rate)),
            running: false,
            clock_in: [ClockIn::default(); 2],
            trigger_in: Gate::default(),
            eg2_in: Gate::default(),
            sync_in: Gate::default(),
            clock_out: Pulse::default(),
            seq_trig: [Pulse::default(); 2],
            held: [0.0; 2],
            seq_cv: [0.0; 2],
            qtz_mode: qtz::DEFAULT_MODE,
            transpose_v: 0.0,
            unipolar: false,
            panel: Panel::new(libm::roundf(sample_rate * BUFFER_HOLD_S) as u32),
            buffer: None,
            reset_recalls: false,
            midi_division: map::MIDI_DEFAULT_DIVISION,
            bit_flip_in: [Gate::default(); 2],
            taps: [0; 9],
            last_down: [false; 9],
            reset_in: Gate::default(),
            midi: MidiClock::new(),
            midi_master: false,
            midi_since: u32::MAX,
            midi_due: false,
        };
        e.apply_patch();
        e
    }

    pub fn patch(&self) -> &Patch {
        &self.patch
    }

    /// The last output frame before the output's bend, full scale: the level the bend
    /// (knee `OUT_KNEE`) acts on.
    pub fn pre_limit(&self) -> f32 {
        self.pre
    }

    /// Both oscillators' pitch ceiling at this sample rate, Hz.
    pub fn pitch_ceiling_hz(&self) -> f32 {
        self.ceiling
    }

    /// (EG1, EG2), volts, at the last oversampled sample.
    pub fn eg_volts(&self) -> (f32, f32) {
        self.eg_v
    }

    pub fn sequencers(&self) -> &Sequencers {
        &self.seqs
    }

    pub fn sequencers_mut(&mut self) -> &mut Sequencers {
        &mut self.seqs
    }

    /// The quantizer's mode, 0-based (`qtz::MODES`).
    pub fn qtz_mode(&self) -> usize {
        self.qtz_mode
    }

    pub fn set_qtz_mode(&mut self, mode: usize) {
        self.qtz_mode = mode.min(qtz::MODES.len() - 1);
    }

    /// MIDI clock ticks per step (BIT SHIFT 2 + BIT FLIP 2 / LENGTH 2).
    pub fn midi_ticks_per_step(&self) -> u8 {
        map::MIDI_TICKS_PER_STEP[self.midi_division]
    }

    /// The MIDI clock division, an index into `map::MIDI_TICKS_PER_STEP` (0..16).
    pub fn set_midi_division(&mut self, index: usize) {
        self.midi_division = index.min(map::MIDI_TICKS_PER_STEP.len() - 1);
    }

    /// The quantizer root's MIDI transpose, volts (1 V/oct).
    pub fn transpose_v(&self) -> f32 {
        self.transpose_v
    }

    /// A MIDI real-time byte: clock 0xF8, START 0xFA, CONTINUE 0xFB, STOP 0xFC.
    pub fn midi_realtime(&mut self, status: u8) {
        self.midi_since = 0;
        let tps = f32::from(self.midi_ticks_per_step());
        match self.midi.message(status, tps) {
            ClockEvent::Start => {
                self.midi_master = true;
                self.midi_due = false;
                self.seqs.reset();
                self.live.run = true;
            }
            ClockEvent::Continue => {
                self.midi_master = true;
                self.live.run = true;
            }
            ClockEvent::Stop => self.live.run = false,
            ClockEvent::Downbeat | ClockEvent::Step | ClockEvent::StepIn(_) => {
                self.midi_due = true;
            }
            ClockEvent::None => {}
        }
        if status == 0xF8 {
            self.midi_master = true;
        }
    }

    /// Other MIDI messages: Song Position 0 resets [WM p.47]; any message keeps MIDI
    /// the master clock.
    pub fn midi_message(&mut self, status: u8, d1: u8, d2: u8) {
        self.midi_since = 0;
        if status == 0xF2 && d1 == 0 && d2 == 0 {
            self.seqs.reset();
            self.midi.realign();
        }
    }

    /// Output jack `k`'s value at the last frame, volts.
    pub fn jack_out(&self, k: usize) -> f32 {
        self.frame_outs.get(k).copied().unwrap_or(f32::NAN)
    }

    /// Each output's (lowest, highest) value at the voice's rate since the last call: what
    /// cables hear (tests and meters, W4.3a).
    pub fn take_jack_range(&mut self) -> ([f32; jacks::OUTPUTS], [f32; jacks::OUTPUTS]) {
        let r = (self.jack_lo, self.jack_hi);
        self.jack_lo = [f32::INFINITY; jacks::OUTPUTS];
        self.jack_hi = [f32::NEG_INFINITY; jacks::OUTPUTS];
        r
    }

    /// Everything that follows the patch: targets, ORDER, noise tilt, decay times, CORRUPT.
    fn apply_patch(&mut self) {
        let p = self.patch;
        self.goal = targets(&p);
        self.order = Order::from_value(p.order);
        self.noise
            .set_tilt(map::tilt_db_per_oct(map::NOISE_TILT.at(p.noise_tone)));
        self.eg[0].set_decay(map::DECAY_S.at(p.eg1_decay));
        self.eg[1].set_decay(map::DECAY_S.at(p.eg2_decay));
        self.seqs.rows[0].set_corrupt(p.corrupt_1);
        self.seqs.rows[1].set_corrupt(p.corrupt_2);
    }

    /// Sets a control by id.
    pub fn set(&mut self, id: &str, v: f32) -> SetResult {
        let was_down = to_array(buttons(&self.live));
        let r = params::set(&mut self.patch, &mut self.live, id, v);
        if r == SetResult::Patch {
            self.apply_patch();
        }
        // The sequencer strip (W5.2, D-140): the combos as controls of their own.
        let action = match r {
            SetResult::LengthReset1 => Some(Action::LengthReset(0)),
            SetResult::LengthReset2 => Some(Action::LengthReset(1)),
            SetResult::RotateReset1 => Some(Action::RotateBack(0)),
            SetResult::RotateReset2 => Some(Action::RotateBack(1)),
            SetResult::WriteAhead1 => Some(Action::WriteAhead(0)),
            SetResult::WriteAhead2 => Some(Action::WriteAhead(1)),
            SetResult::WriteReset1 => Some(Action::WriteBack(0)),
            SetResult::WriteReset2 => Some(Action::WriteBack(1)),
            SetResult::BufferSave => Some(Action::Save),
            SetResult::BufferRecall => Some(Action::Recall),
            SetResult::BufferClear => Some(Action::Clear),
            _ => None,
        };
        if let Some(a) = action {
            self.act(a);
            return r;
        }
        match id {
            "qtz_select" => {
                self.qtz_mode =
                    (libm::roundf(self.live.qtz_select) as usize).min(qtz::MODES.len() - 1)
            }
            "midi_division" => {
                self.set_midi_division(libm::roundf(self.live.midi_division) as usize)
            }
            _ => {}
        }
        if v >= 0.5 {
            // Count a press of this button (only this one), so a short click within one
            // block, or two, still reaches the panel as presses (D-139, W5.5c).
            if let Some(k) = BUTTON_IDS
                .iter()
                .position(|&b| b == id)
                .filter(|&k| !was_down[k])
            {
                self.taps[k] = self.taps[k].saturating_add(1).min(8);
            }
            // TRIGGER: the next frame fires even if the release came in the same block.
            if id == "trigger" && !self.button {
                self.pending = true;
            }
        }
        r
    }

    /// Program change: every control at once, without smoothing.
    pub fn set_patch(&mut self, p: &Patch) {
        self.patch = *p;
        self.apply_patch();
        self.smooth = self.goal;
    }

    /// A note transposes the quantizer's root (note 60 none) and, while the sequencers
    /// are stopped, triggers the envelopes [WM p.47].
    pub fn note_on(&mut self, note: u8, velocity: u8) {
        self.midi_since = 0;
        if velocity == 0 {
            return;
        }
        self.transpose_v = (f32::from(note.min(127)) - f32::from(MIDI_ROOT_NOTE)) / 12.0;
        if !self.live.run {
            self.pending = true;
        }
    }

    pub fn note_off(&mut self, _note: u8) {
        self.midi_since = 0;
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

    /// An input jack read as patched (a cable or a value from outside).
    #[inline]
    fn patched(&self, inp: usize) -> bool {
        self.bay.is_patched(inp) || self.bay.external(inp).is_some()
    }

    #[inline]
    fn read(&self, inp: usize) -> f32 {
        self.bay.read(inp, &self.outs, 0.0)
    }

    /// An input with its normal: the normal while unpatched (W4.1).
    #[inline]
    fn input(&self, inp: usize, normal: f32) -> f32 {
        self.bay.read(inp, &self.outs, normal)
    }

    /// One of the panel's actions.
    fn act(&mut self, a: Action) {
        let last = qtz::MODES.len() - 1;
        let s = &mut self.seqs;
        match a {
            Action::Length(k) => s.rows[k].press_length(),
            Action::LengthReset(k) => s.rows[k].reset_length(),
            Action::BitShift(k) => s.press_bit_shift(k),
            Action::RotateBack(k) => s.rotate_back(k),
            Action::Flip(k) => s.flip_now(k),
            Action::WriteAhead(k) => s.rows[k].set_write_offset(1),
            Action::WriteBack(k) => s.rows[k].set_write_offset(0),
            Action::Reset => s.reset(),
            Action::Advance => s.advance(),
            Action::QtzUp => self.qtz_mode = (self.qtz_mode + 1).min(last),
            Action::QtzDown => self.qtz_mode = self.qtz_mode.saturating_sub(1),
            Action::DivisionUp => {
                self.midi_division =
                    (self.midi_division + 1).min(map::MIDI_TICKS_PER_STEP.len() - 1)
            }
            Action::DivisionDown => self.midi_division = self.midi_division.saturating_sub(1),
            Action::Save => self.buffer = Some((self.seqs.snapshot(), self.qtz_mode)),
            Action::Recall => self.recall(),
            Action::Clear => {
                self.seqs.clear();
                self.qtz_mode = qtz::UNQUANTIZED;
            }
        }
    }

    /// Bit lights of row `row` in kit/ui/leds.ts's "bits" code: per light, colour 1 an on
    /// bit, 2 a play head, and the blink bit an offset write head (D-134).
    fn lights(&self, row: usize) -> f32 {
        let mut code = [0u32; STEPS];
        let bits = self.seqs.rows[row].bits();
        for (i, c) in code.iter_mut().enumerate() {
            *c = u32::from((bits >> i) & 1);
        }
        for k in 0..2 {
            let ((pr, pi), (wr, wi)) = self.seqs.heads(k);
            if pr == row {
                code[pi] = (code[pi] & 4) | 2;
            }
            if wr == row && (wr, wi) != (pr, pi) {
                code[wi] |= 4;
            }
        }
        let v = code
            .iter()
            .enumerate()
            .fold(0u32, |acc, (i, &c)| acc | c << (3 * i));
        v as f32
    }

    /// BUFFER recall; the CHAIN SEQ switch follows the recalled status.
    fn recall(&mut self) {
        if let Some((snap, mode)) = self.buffer {
            self.seqs.restore(&snap);
            self.qtz_mode = mode;
            self.live.chain_seq = snap.chained;
        }
    }

    /// The panel's buttons, CHAIN SEQ, and the BIT FLIP and RESET jacks.
    #[inline]
    fn panel(&mut self) {
        let l = self.live;
        // A counted press gives the button one frame down, after a frame up if it was
        // down at the last frame; with none counted, the button reads its live state.
        let mut down = to_array(buttons(&l));
        for k in 0..9 {
            if self.taps[k] > 0 {
                down[k] = !self.last_down[k];
                if down[k] {
                    self.taps[k] -= 1;
                }
            }
        }
        self.last_down = down;
        let now = from_array(down);
        let mut panel = self.panel;
        let held = panel.update(now, |a| self.act(a));
        self.panel = panel;
        if l.chain_seq != self.seqs.chained() {
            self.seqs.set_chain(l.chain_seq);
        }
        for k in 0..2 {
            let inp = jacks::IN_BIT_FLIP[k];
            let high = self.patched(inp) && {
                let v = self.read(inp);
                self.bit_flip_in[k].edge(v);
                self.bit_flip_in[k].is_high()
            };
            self.seqs.rows[k].set_flip_held(held[k]);
            self.seqs.rows[k].set_flip_jack(high);
        }
        if self.patched(jacks::IN_RESET) {
            let v = self.read(jacks::IN_RESET);
            if self.reset_in.edge(v) == Some(true) {
                self.seqs.reset();
                if self.reset_recalls {
                    self.recall();
                }
            }
        }
    }

    /// One output frame of the clocks, the sequencers, the trigger line and their jacks.
    #[inline]
    fn control(&mut self) {
        self.panel();
        let fs = self.fs;
        // RUN: the TEMPO clock runs with it, its first clock at once (D-130).
        let run = self.live.run;
        let mut tempo_hit = false;
        if run != self.running {
            self.running = run;
            self.seqs.set_running(run);
            tempo_hit = self.tempo.set_running(run, true).is_some();
        }
        let hz = map::TEMPO_HZ.at(self.patch.tempo);
        // The start frame is the first step's time 0: the clock counts from the next.
        if !tempo_hit {
            tempo_hit = self.tempo.tick(f64::from(hz)).is_some();
        }
        let mut tempo_period = libm::roundf(fs / hz) as u32;
        // MIDI as the master clock until `MIDI_TIMEOUT_S` without a message.
        self.midi.elapse(1);
        self.midi_since = self.midi_since.saturating_add(1);
        if self.midi_since as f32 > MIDI_TIMEOUT_S * fs {
            self.midi_master = false;
        }
        let midi_step = core::mem::take(&mut self.midi_due);
        let internal = if self.midi_master {
            tempo_period =
                libm::roundf(self.midi.tick_period() * f32::from(self.midi_ticks_per_step()))
                    as u32;
            midi_step && self.running
        } else {
            tempo_hit
        };
        // CLOCK 1 ← the internal clock, CLOCK 2 ← the CLOCK 1 jack.
        let mut clocked = [internal, internal];
        let mut periods = [tempo_period; 2];
        for k in 0..2 {
            let inp = jacks::IN_CLOCK[k];
            if self.patched(inp) {
                let v = self.read(inp);
                let c = &mut self.clock_in[k];
                let edge = c.gate.edge(v) == Some(true);
                c.count(edge);
                clocked[k] = edge;
                periods[k] = c.period;
            } else if k == 1 {
                clocked[1] = clocked[0];
                periods[1] = periods[0];
            }
        }
        // Outputs: pulses fired this frame are high from it on.
        self.clock_out.tick();
        for p in &mut self.seq_trig {
            p.tick();
        }
        if internal {
            self.clock_out = Pulse::new(pulse_len_s(tempo_period, fs), fs);
            self.clock_out.fire();
        }
        let mix = map::FRACTION.at(self.patch.eg_trig_mix).clamp(0.0, 1.0);
        let mut velocity = 0.0f32;
        for k in 0..2 {
            if !(clocked[k] && self.running) {
                continue;
            }
            let o = self.seqs.clock(k);
            self.held[k] = o.cv;
            if o.trig {
                self.seq_trig[k] = Pulse::new(pulse_len_s(periods[k], fs), fs);
                self.seq_trig[k].fire();
                velocity += if k == 0 { 1.0 - mix } else { mix };
            }
        }
        // The trigger line: the TRIGGER jack's normal.
        let button = self.live.trigger >= 0.5;
        if (button && !self.button) || self.pending {
            velocity = TRIGGER_VELOCITY;
        }
        self.button = button;
        self.pending = false;
        let mut line = velocity.min(1.0);
        if self.patched(jacks::IN_TRIGGER) {
            let v = self.read(jacks::IN_TRIGGER);
            line = if self.trigger_in.edge(v) == Some(true) {
                TRIGGER_VELOCITY
            } else {
                0.0
            };
        }
        let eg2 = if self.patched(jacks::IN_EG2_TRIG) {
            let v = self.read(jacks::IN_EG2_TRIG);
            if self.eg2_in.edge(v) == Some(true) {
                TRIGGER_VELOCITY
            } else {
                0.0
            }
        } else {
            line
        };
        if line > 0.0 {
            self.eg[0].trigger(line);
        }
        if eg2 > 0.0 {
            self.eg[1].trigger(eg2);
        }
        // SEQ CVs.
        let ranges = [self.patch.seq1_cv_range, self.patch.seq2_cv_range];
        for k in 0..2 {
            self.seq_cv[k] = qtz::seq_cv(self.held[k], ranges[k], self.qtz_mode, self.transpose_v);
            let jack = if self.unipolar {
                qtz::unipolar(self.seq_cv[k])
            } else {
                self.seq_cv[k]
            };
            self.outs[jacks::OUT_SEQ_CV[k]] = jack;
            self.outs[jacks::OUT_SEQ_TRIG[k]] = pulse_v(self.seq_trig[k].is_high());
        }
        self.outs[jacks::OUT_CLOCK] = pulse_v(self.clock_out.is_high());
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
        let [cv1, cv2] = self.seq_cv;
        // The jacks (W4.1): inputs read last sample's outputs (kit::patchbay).
        let vco_cv = self.read(jacks::IN_VCO_1VOCT);
        let mvco_cv = self.read(jacks::IN_MVCO_1VOCT);
        let sync_v = self.read(jacks::IN_MVCO_SYNC);
        self.sync_in.edge(sync_v);
        let fold_cv = self.input(jacks::IN_FOLD, eg1);
        let cutoff_cv = self.input(jacks::IN_CUTOFF, eg1);
        let vcw_cv = self.input(jacks::IN_VCW_VCA, eg2);
        let vcf_cv = self.input(jacks::IN_VCF_VCA, eg2);
        let blend = t[BLEND] + self.read(jacks::IN_BLEND) * BLEND_PER_V;
        let vcw_in = self.patched_audio(jacks::IN_VCW);
        let vcf_in = self.patched_audio(jacks::IN_VCF);
        let umix1 = self.patched_audio(jacks::IN_UMIX[0]);
        let umix2 = self.read(jacks::IN_UMIX[1]);

        let ceiling = self.ceiling;
        // log2 Hz plus EG1 through its amount, the SEQ AMT sum and the 1V/OCT jack.
        let pitch = |log2: f32, amt: f32, cv: f32| libm::exp2f(log2 + amt * eg1 + cv).min(ceiling);
        let tri = self.modvco.step(
            pitch(t[MOD_LOG2], t[MOD_EG1], t[MOD_SEQ] * cv2 + mvco_cv),
            self.sync_in.is_high(),
        );
        let sine = self.vco.step(
            pitch(t[VCO_LOG2], t[VCO_EG1], t[VCO_SEQ] * cv1 + vco_cv),
            t[FM],
            tri / PEAK_V,
        );
        let ring = RING.process(sine, tri);
        let noise = soft_limit(self.noise.process(), NOISE_KNEE_V, NOISE_LIMIT_V);
        let mixer = MIX.mix(
            [sine, ring, tri, noise],
            [t[GAIN], t[GAIN + 1], t[GAIN + 2], t[GAIN + 3]],
        );
        // FOLD and CUTOFF: EG1 is the jacks' normal, through EG1/CV AMT (rows 12, 13).
        let fold = t[FOLD_KNOB] + t[FOLD_EG1] * fold_cv + t[FOLD_SEQ] * cv1;
        let gain = map::FOLD_GAIN.at(fold.clamp(0.0, 10.0));
        let bias = t[BIAS];
        let fc = libm::exp2f(t[CUTOFF_LOG2] + t[CUTOFF_EG1] * cutoff_cv + t[CUTOFF_SEQ] * cv2);
        let q = libm::exp2f(t[Q_LOG2]);
        let mode = t[MODE];
        let fold = &mut self.fold;
        let mut vcw = |x: f32| soft_limit(fold.process(x, gain, bias), VCW_KNEE_V, VCW_LIMIT_V);
        // The filter's output stage, bent as the VCW stage's (W4.1a, D-138).
        let filter = &mut self.vcf;
        let mut vcf = |x: f32| {
            soft_limit(
                filter.process(x, fc, q).morph(mode),
                VCF_KNEE_V,
                VCF_LIMIT_V,
            )
        };
        // VCW IN and VCF IN: a cable replaces the normal ORDER gives (SPEC §3).
        let (vcw, vcf) = match self.order {
            Order::VcwVcf => {
                let w = vcw(vcw_in.unwrap_or(mixer));
                (w, vcf(vcf_in.unwrap_or(w)))
            }
            Order::Parallel => (vcw(vcw_in.unwrap_or(mixer)), vcf(vcf_in.unwrap_or(mixer))),
            Order::VcfVcw => {
                let f = vcf(vcf_in.unwrap_or(mixer));
                (vcw(vcw_in.unwrap_or(f)), f)
            }
        };
        // Each path's VCA: EG2 is both VCA CV jacks' normal (row 16).
        let blended = crossfade(
            vca_linear(vcw, vcw_cv, VCA_UNITY_V),
            vca_linear(vcf, vcf_cv, VCA_UNITY_V),
            blend,
        );
        let vca = blended * t[VOLUME];
        // U MIX: channel 1 (normal: the ring modulator) at U MIX 1 LVL plus channel 2 at
        // unity (row 18), soft-limited as the mixer's sum (D-135).
        let umix = soft_limit(
            umix1.unwrap_or(ring) * t[UMIX_LVL] + umix2,
            UMIX_KNEE_V,
            UMIX_LIMIT_V,
        );
        self.outs[jacks::OUT_VCA] = vca;
        self.outs[jacks::OUT_MVCO] = tri;
        self.outs[jacks::OUT_NOISE] = noise;
        self.outs[jacks::OUT_MIXER] = mixer;
        self.outs[jacks::OUT_EG1] = eg1;
        self.outs[jacks::OUT_EG2] = eg2;
        self.outs[jacks::OUT_UMIX] = umix;
        vca
    }

    /// An audio input's cable value, or None while unpatched (its normal is internal).
    #[inline]
    fn patched_audio(&self, inp: usize) -> Option<f32> {
        self.patched(inp).then(|| self.read(inp))
    }

    /// Renders `out.len()` mono frames (full scale 1.0).
    pub fn process(&mut self, out: &mut [f32]) {
        let mut buf = [0.0f32; 4];
        let mut o = [0.0f32; 1];
        let os = self.os;
        for x in out.iter_mut() {
            self.control();
            let mut lanes = [[0.0f32; 4]; 4];
            for (b, l) in buf[..os].iter_mut().zip(lanes.iter_mut()) {
                *b = self.voice();
                *l = AUDIO_JACKS.map(|j| self.outs[j]);
                for ((v, lo), hi) in self
                    .outs
                    .iter()
                    .zip(&mut self.jack_lo)
                    .zip(&mut self.jack_hi)
                {
                    *lo = lo.min(*v);
                    *hi = hi.max(*v);
                }
            }
            self.down.downsample(&buf[..os], &mut o);
            self.frame_outs = self.outs;
            for (j, v) in AUDIO_JACKS
                .into_iter()
                .zip(self.down_jacks.downsample(&lanes))
            {
                self.frame_outs[j] = v;
            }
            self.dc += (o[0] - self.dc) * self.dc_a;
            self.pre = (o[0] - self.dc) * OUT_PER_V;
            *x = soft_limit(self.pre, OUT_KNEE, 1.0);
            // The VCA jack once per frame: the decimated output, as the audio out hears it.
            self.frame_outs[jacks::OUT_VCA] = o[0];
        }
    }
}

impl kit::Instrument for Engine {
    const ID: &'static str = "whisk";
    const PATCH: &'static [kit::params::ControlInfo] = &params::PATCH_CONTROLS;
    const PATCH_VERSION: u32 = params::PATCH_VERSION;
    /// MIDI channel (0 omni, the default [WM p.47], or 1..16); CV outs unipolar (0 off,
    /// the default, or 1) [WM p.46]; RESET IN also recalls the buffer (0 off, the
    /// default, or 1) [WM p.46].
    const SETTINGS: &'static [&'static str] = &["midi_channel", "cv_unipolar", "reset_recall"];
    /// Both EGs' volts; each row's bit lights (kit/ui/leds.ts "bits" code) and LENGTH;
    /// the quantizer mode and the MIDI division, 1-based as the panel counts them.
    const INDICATORS: &'static [&'static str] = &[
        "eg1_v",
        "eg2_v",
        "seq1_lights",
        "seq2_lights",
        "seq1_length",
        "seq2_length",
        "qtz_mode",
        "midi_division",
        "running",
        "transpose",
    ];
    /// Block 0 `sequencer`, block 1 `buffer` (D-134).
    const DATA: &'static [kit::params::DataBlock] = &params::DATA;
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

    fn data(&self, k: usize, out: &mut [f32]) {
        let n = SNAPSHOT_VALUES;
        let mode = |m: usize| m as f32 - qtz::DEFAULT_MODE as f32;
        match k {
            0 if out.len() >= n + 4 => {
                self.seqs.snapshot().write(&mut out[..n]);
                let rot = self.seqs.rotations();
                out[n] = mode(self.qtz_mode);
                out[n + 1] = f32::from(rot[0]);
                out[n + 2] = f32::from(rot[1]);
                out[n + 3] = f32::from(rot[2]);
            }
            1 if out.len() >= n + 2 => match self.buffer {
                Some((snap, m)) => {
                    out[0] = 1.0;
                    snap.write(&mut out[1..=n]);
                    out[n + 1] = mode(m);
                }
                None => out[..n + 2].fill(0.0),
            },
            _ => {}
        }
    }

    fn set_data(&mut self, k: usize, values: &[f32]) {
        let n = SNAPSHOT_VALUES;
        let mode = |v: f32| {
            if v.is_nan() {
                qtz::DEFAULT_MODE
            } else {
                (libm::roundf(v) + qtz::DEFAULT_MODE as f32)
                    .clamp(0.0, (qtz::MODES.len() - 1) as f32) as usize
            }
        };
        let rot = |v: f32| {
            if v.is_nan() {
                0
            } else {
                libm::roundf(v).clamp(0.0, 15.0) as u8
            }
        };
        match k {
            0 if values.len() >= n + 4 => {
                let snap = Snapshot::read(&values[..n]);
                self.seqs.load(
                    &snap,
                    [rot(values[n + 1]), rot(values[n + 2]), rot(values[n + 3])],
                );
                self.live.chain_seq = snap.chained;
                self.qtz_mode = mode(values[n]);
                self.held = [0.0; 2];
            }
            1 if values.len() >= n + 2 => {
                self.buffer = (values[0] >= 0.5)
                    .then(|| (Snapshot::read(&values[1..=n]), mode(values[n + 1])));
            }
            _ => {}
        }
    }

    fn midi_realtime(&mut self, status: u8) {
        Engine::midi_realtime(self, status);
    }

    fn midi_message(&mut self, status: u8, d1: u8, d2: u8) {
        Engine::midi_message(self, status, d1, d2);
    }

    fn set_settings(&mut self, values: &[f32]) {
        if let Some(c) = values.first().copied().filter(|c| c.is_finite()) {
            self.midi_channel = libm::roundf(c.clamp(0.0, 16.0));
        }
        if let Some(u) = values.get(1).copied().filter(|u| u.is_finite()) {
            self.unipolar = u >= 0.5;
        }
        if let Some(r) = values.get(2).copied().filter(|r| r.is_finite()) {
            self.reset_recalls = r >= 0.5;
        }
    }

    fn setting(&self, k: usize) -> f32 {
        match k {
            0 => self.midi_channel,
            1 => f32::from(u8::from(self.unipolar)),
            2 => f32::from(u8::from(self.reset_recalls)),
            _ => f32::NAN,
        }
    }

    fn setting_range(k: usize) -> Option<(f32, f32)> {
        match k {
            0 => Some((0.0, 16.0)),
            1 | 2 => Some((0.0, 1.0)),
            _ => None,
        }
    }

    fn setting_step(k: usize) -> Option<f32> {
        (k < 3).then_some(1.0)
    }

    fn jack_out(&self, k: usize) -> f32 {
        Engine::jack_out(self, k)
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
            2 | 3 => self.lights(k - 2),
            4 | 5 => self.seqs.rows[k - 4].length() as f32,
            6 => (self.qtz_mode + 1) as f32,
            7 => (self.midi_division + 1) as f32,
            8 => f32::from(u8::from(self.running)),
            9 => self.transpose_v,
            _ => f32::NAN,
        }
    }

    fn process(&mut self, out: &mut [f32]) {
        Engine::process(self, out);
    }
}

/// A pulse output's level.
#[inline]
fn pulse_v(high: bool) -> f32 {
    if high { PULSE_V } else { 0.0 }
}

/// The panel buttons' states in the live controls.
/// The panel's buttons by control id, in `to_array` order.
const BUTTON_IDS: [&str; 9] = [
    "length_1",
    "length_2",
    "bit_shift_1",
    "bit_shift_2",
    "bit_flip_1",
    "bit_flip_2",
    "reset",
    "advance",
    "buffer",
];

fn to_array(b: Buttons) -> [bool; 9] {
    [
        b.length[0],
        b.length[1],
        b.bit_shift[0],
        b.bit_shift[1],
        b.bit_flip[0],
        b.bit_flip[1],
        b.reset,
        b.advance,
        b.buffer,
    ]
}

fn from_array(d: [bool; 9]) -> Buttons {
    Buttons {
        length: [d[0], d[1]],
        bit_shift: [d[2], d[3]],
        bit_flip: [d[4], d[5]],
        reset: d[6],
        advance: d[7],
        buffer: d[8],
    }
}

fn buttons(l: &Live) -> Buttons {
    let on = |v: f32| v >= 0.5;
    Buttons {
        length: [on(l.length_1), on(l.length_2)],
        bit_shift: [on(l.bit_shift_1), on(l.bit_shift_2)],
        bit_flip: [on(l.bit_flip_1), on(l.bit_flip_2)],
        reset: on(l.reset),
        advance: on(l.advance),
        buffer: on(l.buffer),
    }
}
