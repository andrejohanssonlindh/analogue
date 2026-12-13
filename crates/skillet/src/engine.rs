//! The Skillet engine (S2.6): the voice parts wired as SPEC §1 draws them, played live
//! from notes (kit::mono, last-note priority, D-084 row 33) and MIDI.
//!
//! The voice runs at 4x up to 50 kHz, 2x up to 100 kHz and 1x above, as Kettle's, and is
//! decimated by `dsp::oversample`. Jack inputs read the outputs of the previous
//! oversampled sample (kit::patchbay). The sequencer (crate::seq) plays the active
//! pattern on the internal clock or MIDI clock (S3.3); its jacks (TEMPO, RUN/STOP,
//! RESET, HOLD) and ASSIGN are S3.4/S4: until then those inputs take cables and do
//! nothing, and ASSIGN is 0 V.
//!
//! Signal flow per oversampled sample:
//! - KB CV = glide(note volts) + pitch bend; the gate is the held key OR the GATE jack OR
//!   the sequencer's gate. The first note jumps; a sequencer step glides only with its
//!   glide flag.
//! - LFO (rate knob + jack), EG (gate).
//! - VCO MOD source: the EG (replaced by the VCO MOD jack) or the selected LFO wave; to
//!   pitch or pulse width. VCF MOD source: the EG or the LFO wave, polarity.
//! - VCO: FREQUENCY + KB + 1V/OCT + mod; LIN FM; the selected wave crossfades into noise
//!   (or EXT. AUDIO) by MIX + MIX CV, AC coupled, through the mixer's limit into the
//!   ladder (LP, or HP with input taps, D-088).
//! - VCA: EG or ON, + VCA CV, × accent, × VOLUME; the output is `OUT_PER_V` full scale
//!   per volt, AC coupled at `OUT_COUPLING_HZ` and soft-limited.

use crate::assign::Assign;
use crate::editor::{BLACK_KEYS, Editor, Mode as PanelMode, WHITE_KEYS, octave_note};
use crate::eg::{Eg, vca_gain, volume_gain};
use crate::jacks::{self, Gate};
use crate::leds::{self, Flash};
use crate::map;
use crate::mods::{Accent, Glide, vcf_mod, vco_mod};
use crate::modsrc::{AcCouple, Lfo, MIX2_NORMAL_V, Noise, crossfade, lfo_hz, travel};
use crate::params::{self, Live, Patch, SetResult};
use crate::pattern::{BANK_LEN, BANKS, Memory, PATTERN_LEN, Pattern, division_quarters};
use crate::seq::{Action, Actions, Sequencer, Source, TempoMode, divider_division, snap_ppqn};
use crate::vco::{Vco, hz};
use dsp::butter::ButterLp;
use dsp::ladder_bjt::{HpResonance, LadderBjt, LadderConfig, Mode};
use dsp::oversample::{Factor, Oversampler};
use dsp::rng::Rng;
use dsp::softsat::{MIXER_LIMIT_V, saturate, soft_limit};
use kit::mono::{MonoEvent, MonoNotes, Priority};
use kit::patchbay::PatchBay;

/// Block size of `settle` and the render tools.
pub const BLOCK_FRAMES: usize = 128;
/// Full-scale output per volt at the VCA output (D-091): the HP self-oscillating at
/// full resonance (about 14 V at the VCF) stays below the output's knee.
pub const OUT_PER_V: f32 = 0.08;
/// Output stage: linear to `OUT_KNEE`, then a soft bend below full scale (D-068).
pub const OUT_KNEE: f32 = 0.9;
/// MIDI out (S5.6): an unaccented note's velocity, 0..1 (an accented one is 1, D-136).
pub const NOTE_VELOCITY: f32 = 0.75;
/// The VCF output stage: linear to `VCF_KNEE_V`, then a soft bend toward `VCF_LIMIT_V`:
/// "maximum output is approximately ±5 V" [SM p.49] (S2.9, D-103; the bend's shape is
/// UNVERIFIED, SPEC §5 row 44).
pub const VCF_KNEE_V: f32 = 4.5;
pub const VCF_LIMIT_V: f32 = 5.5;
/// Output coupling high-pass, Hz.
pub const OUT_COUPLING_HZ: f32 = 5.0;
/// Control smoothing time constant, seconds.
pub const SMOOTH_S: f32 = 0.002;
/// MIDI note that is 0 V (note 0 = −5 V, note 120 = +5 V, SPEC §4.1).
pub const MIDI_ZERO_NOTE: u8 = 60;
/// Pitch-bend depth at power-up, semitones; RPN 0 sets 0..12 (SPEC §4.1).
pub const BEND_DEFAULT_ST: u8 = 12;
/// The ladder's highest cutoff as a fraction of the voice rate.
const MAX_CUTOFF_FRAC: f32 = 0.45;

/// The note that does not transpose a running pattern: the low C of octave 4, −1 V
/// (row 32).
pub const TRANSPOSE_REF_NOTE: u8 = 48;

/// MIDI note to KB volts: 1 V/oct from note 60; 121–127 play as 109–115 (SPEC §4.1).
#[inline]
pub fn note_volts(note: u8) -> f32 {
    let n = if note > 120 { note - 12 } else { note };
    (f32::from(n) - f32::from(MIDI_ZERO_NOTE)) / 12.0
}

/// True for the panel's momentary buttons.
fn is_button(id: &str) -> bool {
    params::LIVE_CONTROLS
        .iter()
        .any(|c| c.id == id && c.kind == kit::params::Kind::Button)
}

/// Smoothed continuous controls, in physical units.
#[derive(Clone, Copy, Debug, Default)]
struct Targets {
    freq_v: f32,
    duty: f32,
    mix: f32,
    cutoff_v: f32,
    res: f32,
    volume: f32,
    vco_mod: f32,
    vcf_mod: f32,
    vc_mix: f32,
}

const N_SMOOTH: usize = 9;

impl Targets {
    fn of(p: &Patch) -> Self {
        Self {
            freq_v: map::VCO_FREQ_OCT.at(p.vco_frequency),
            duty: map::PULSE_WIDTH_PCT.at(p.vco_pulse_width) / 100.0,
            mix: p.mix,
            cutoff_v: libm::log2f(map::CUTOFF_HZ.at(p.vcf_cutoff)),
            res: p.vcf_resonance / 10.0,
            volume: volume_gain(p.volume),
            vco_mod: p.vco_mod_amount,
            vcf_mod: p.vcf_mod_amount,
            vc_mix: p.vc_mix,
        }
    }
    fn arr(&self) -> [f32; N_SMOOTH] {
        [
            self.freq_v,
            self.duty,
            self.mix,
            self.cutoff_v,
            self.res,
            self.volume,
            self.vco_mod,
            self.vcf_mod,
            self.vc_mix,
        ]
    }
    fn from_arr(a: [f32; N_SMOOTH]) -> Self {
        Self {
            freq_v: a[0],
            duty: a[1],
            mix: a[2],
            cutoff_v: a[3],
            res: a[4],
            volume: a[5],
            vco_mod: a[6],
            vcf_mod: a[7],
            vc_mix: a[8],
        }
    }
}

/// The Skillet engine.
pub struct Engine {
    fs: f32,
    os: usize,
    fs_os: f32,
    patch: Patch,
    live: Live,
    midi_channel: f32,
    targets: Targets,
    smooth: [f32; N_SMOOTH],
    smooth_a: f32,
    vco: Vco,
    lfo: Lfo,
    noise: Noise,
    ac: AcCouple,
    ladder: LadderBjt,
    eg: Eg,
    glide: Glide,
    accent: Accent,
    accent_on: bool,
    down: Oversampler,
    /// Above a 100 kHz host rate the voice runs at 1x: this low-pass stands in for the
    /// decimation filter (S5.1b, D-120).
    hi_lp: Option<ButterLp<4>>,
    dc: f32,
    dc_a: f32,
    notes: MonoNotes,
    /// The held key's gate and its KB volts (before glide and bend).
    key_gate: bool,
    kb_target: f32,
    /// MIDI out (S5.6, D-136): notes so far (a gate rising or a new pitch under a held
    /// gate), the last note's pitch and velocity, and the gate at the last frame.
    out_notes: u32,
    note_v: f32,
    note_velocity: f32,
    note_gate: bool,
    /// The GATE jack's state.
    gate_in: Gate,
    ext_gate: bool,
    /// Pitch bend, volts, and its depth in semitones (RPN 0).
    bend_v: f32,
    bend_st: u8,
    rpn: (u8, u8),
    bay: PatchBay<{ jacks::INPUTS }, { jacks::OUTPUTS }>,
    outs: [f32; jacks::OUTPUTS],
    /// Pattern memory and the active pattern (S3.1); data blocks `pattern` and `memory`.
    memory: Memory,
    /// The sequencer (S3.3), the actions it has due, and its gate.
    seq: Sequencer,
    actions: Actions,
    seq_gate: bool,
    seq_rest: bool,
    /// False until the first note: it jumps rather than glides from 0 V.
    glide_primed: bool,
    /// The TEMPO jack (S3.4): its logic state and last level (for the slope rule), and
    /// the 0..+5 V range option.
    tempo_in: Gate,
    tempo_prev: f32,
    tempo_unipolar: bool,
    /// RUN/STOP, RESET and HOLD jacks (logic levels) and the RESET and HOLD buttons
    /// (S3.5): RESET and HOLD act while button or jack is high.
    run_in: Gate,
    reset_in: Gate,
    hold_in: Gate,
    reset_jack: bool,
    hold_jack: bool,
    reset_btn: bool,
    hold_btn: bool,
    /// Live functions while SHIFT is held (accent, mute) and the live transpose, volts.
    live_accent: bool,
    live_mute: bool,
    transpose_v: f32,
    /// Setup: delay pattern change and load saved timing (page 8, default on).
    delay_change: bool,
    load_timing: bool,
    /// Panel editing (S3.6): KB/STEP mode, record, the edited step; the notes the 13 keys
    /// sent (released as sent, whatever the octave is by then); a stopped step's note
    /// sounding while SHIFT + step is held; KB and STEP pressed together.
    editor: Editor,
    key_notes: [Option<u8>; 13],
    audition: bool,
    arrow_combo: bool,
    /// SHIFT + RUN/STOP: host samples left until the save function; the save mode (setup
    /// page 6) [SM p.38].
    save_hold: Option<u32>,
    save_mode: SaveMode,
    /// MIDI (S3.9): CC 64 held and the notes it holds (bit per note); CC 5's glide knob
    /// position until GLIDE moves; CC 65; the ASSIGN mode from program changes 71–86; the
    /// values ASSIGN can output; host samples the MIDI LED stays lit [SM p.56–57].
    sustain: bool,
    sustained: u128,
    glide_cc: Option<f32>,
    portamento: bool,
    assign_mode: u8,
    /// Setup pages 5, 8.3 and 8.4, for the ASSIGN output (S4.2) [SM p.60–61].
    clock_out_ppqn: u8,
    clock_out_swing: bool,
    accent_cv_only: bool,
    midi_cv: MidiCv,
    midi_led: u32,
    /// The last output sample before the output limiter (full scale), for tests.
    pre_limit: f32,
    /// The ASSIGN output (S4.2); the ASSIGN setting as last sent, so an unchanged
    /// settings sheet does not undo a program change (D-104); running last sample.
    assign: Assign,
    assign_setting: u8,
    was_running: bool,
    /// Lights (S5.1): a temporary OCTAVE / LOCATION display and samples left of it; the
    /// tempo light's samples left from the last step.
    led_flash: Option<(Flash, u32)>,
    tempo_led: u32,
}

/// MIDI values the ASSIGN output can carry, each as −5..+5 V (S4.2) [SM p.57].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MidiCv {
    pub velocity: f32,
    pub pressure: f32,
    pub bend: f32,
    /// CC 1, 2, 4 and 7.
    pub cc: [f32; 4],
}

impl MidiCv {
    const INIT: Self = Self {
        velocity: -5.0,
        pressure: -5.0,
        bend: 0.0,
        cc: [-5.0; 4],
    };

    /// A 7-bit value as −5..+5 V.
    fn volts(v: u8) -> f32 {
        f32::from(v.min(127)) / 127.0 * 10.0 - 5.0
    }
}

/// How long the MIDI LED flashes per message, seconds.
const MIDI_LED_S: f32 = 0.03;

/// Save modes [SM p.38].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SaveMode {
    Manual,
    Auto,
    WriteProtect,
}

/// Corner of the output low-pass at host rates above 100 kHz, Hz (D-120).
const HI_LP_HZ: f32 = 24_000.0;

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
            fs_os,
            patch,
            live: Live::default(),
            midi_channel: 1.0,
            targets,
            smooth: targets.arr(),
            smooth_a: 1.0 - libm::expf(-1.0 / (SMOOTH_S * fs_os)),
            vco: Vco::new(fs_os, rng.next_f32()),
            lfo: Lfo::new(fs_os, rng.next_f32()),
            noise: Noise::new(u64::from(Rng::stream(seed, 2).next_u32())),
            ac: AcCouple::new(crate::modsrc::AC_COUPLING_HZ, fs_os),
            ladder: LadderBjt::with_config(LadderConfig {
                hp: HpResonance::InputTaps,
                ..LadderConfig::default()
            }),
            eg: Eg::new(fs_os),
            glide: Glide::new(fs_os),
            accent: Accent::new(fs_os),
            accent_on: false,
            down: Oversampler::new(factor),
            hi_lp: (os == 1).then(|| ButterLp::new(sample_rate, HI_LP_HZ)),
            dc: 0.0,
            dc_a: 1.0 - libm::expf(-2.0 * core::f32::consts::PI * OUT_COUPLING_HZ / sample_rate),
            notes: MonoNotes::new(Priority::Last),
            key_gate: false,
            kb_target: 0.0,
            out_notes: 0,
            note_v: 0.0,
            note_velocity: 0.0,
            note_gate: false,
            gate_in: jacks::gate(),
            ext_gate: false,
            bend_v: 0.0,
            bend_st: BEND_DEFAULT_ST,
            rpn: (127, 127),
            bay: PatchBay::new(),
            outs: [0.0; jacks::OUTPUTS],
            memory: Memory::new(),
            seq: Sequencer::new(sample_rate, seed),
            actions: Actions::default(),
            seq_gate: false,
            seq_rest: false,
            glide_primed: false,
            tempo_in: jacks::logic(),
            tempo_prev: 0.0,
            tempo_unipolar: false,
            run_in: jacks::logic(),
            reset_in: jacks::logic(),
            hold_in: jacks::logic(),
            reset_jack: false,
            hold_jack: false,
            reset_btn: false,
            hold_btn: false,
            live_accent: false,
            live_mute: false,
            transpose_v: 0.0,
            delay_change: true,
            load_timing: true,
            editor: Editor::default(),
            key_notes: [None; 13],
            audition: false,
            arrow_combo: false,
            save_hold: None,
            save_mode: SaveMode::Manual,
            sustain: false,
            sustained: 0,
            glide_cc: None,
            portamento: true,
            assign_mode: 1,
            clock_out_ppqn: 4,
            clock_out_swing: true,
            accent_cv_only: false,
            midi_cv: MidiCv::INIT,
            midi_led: 0,
            pre_limit: 0.0,
            assign: Assign::new(sample_rate, seed),
            assign_setting: 1,
            was_running: false,
            led_flash: None,
            tempo_led: 0,
        };
        e.apply_patch();
        e
    }

    pub fn patch(&self) -> &Patch {
        &self.patch
    }

    /// Pattern memory and the active pattern.
    pub fn memory(&self) -> &Memory {
        &self.memory
    }

    pub fn memory_mut(&mut self) -> &mut Memory {
        &mut self.memory
    }

    /// The sequencer (transport state, playhead, clock source).
    pub fn sequencer(&self) -> &Sequencer {
        &self.seq
    }

    pub fn sequencer_mut(&mut self) -> &mut Sequencer {
        &mut self.seq
    }

    /// EG level, volts (for tests and measurement taps).
    pub fn eg_level(&self) -> f32 {
        self.eg.level()
    }

    /// Counts a note for MIDI out (S5.6, D-136): the gate rising, or a new pitch while it
    /// is held (a step tied into another pitch, legato keys). Velocity 1 accented, else
    /// 0.75.
    fn count_notes(&mut self) {
        let g = self.gate();
        if g && (!self.note_gate || self.kb_target != self.note_v) {
            self.out_notes = (self.out_notes + 1) & 0xff_ffff;
            self.note_v = self.kb_target;
            self.note_velocity = if self.accent_on { 1.0 } else { NOTE_VELOCITY };
        }
        self.note_gate = g;
    }

    /// True while the gate (key, GATE jack, sequencer or a step heard while selected) is
    /// high.
    pub fn gate(&self) -> bool {
        self.key_gate || self.ext_gate || self.seq_gate || self.audition
    }

    /// A control's value by id (patch or live), NaN for an unknown id.
    pub fn get_live(&self, id: &str) -> f32 {
        params::get(&self.patch, &self.live, id).unwrap_or(f32::NAN)
    }

    /// The panel's editing state (mode, record, edited step, page).
    pub fn editor(&self) -> &Editor {
        &self.editor
    }

    fn apply_patch(&mut self) {
        let p = &self.patch;
        self.eg.set(p.eg_attack, p.eg_decay, p.eg_sustain);
        // CC 65 off: no glide; CC 5's time until GLIDE moves (row 34, D-100).
        let glide = match (self.portamento, self.glide_cc) {
            (false, _) => 0.0,
            (true, Some(g)) => g,
            (true, None) => p.glide,
        };
        self.glide.set(glide);
        self.targets = Targets::of(p);
    }

    /// Sets a control by id.
    pub fn set(&mut self, id: &str, v: f32) -> SetResult {
        let before = params::get(&self.patch, &self.live, id).unwrap_or(0.0);
        if id == "glide" {
            self.glide_cc = None; // the knob takes over from CC 5 (row 34)
        }
        let pressed = |old: f32| old < 0.5 && v >= 0.5;
        let run_press = id == "run_stop" && pressed(self.live.run_stop);
        let shift = self.live.shift >= 0.5;
        let tempo_moved = id == "tempo" && v != self.patch.tempo;
        let r = params::set(&mut self.patch, &mut self.live, id, v);
        if r == SetResult::Patch {
            self.apply_patch();
        }
        if r == SetResult::Unknown {
            return r;
        }
        // Buttons with an editing or keyboard function first (S3.6).
        let (was, down) = (before >= 0.5, v >= 0.5);
        if is_button(id) && was != down && self.panel_button(id, down, shift) {
            return r;
        }
        if tempo_moved && self.seq.tempo_mode == TempoMode::SingleClockAdvance {
            self.seq.tempo_turned();
        }
        let pat = &mut self.memory.active;
        match id {
            "run_stop" if run_press => {
                // KB + STEP + RUN/STOP pre-arms in the clock modes [SM p.41].
                let combo = self.live.kb >= 0.5 && self.live.step >= 0.5;
                if !(combo && self.seq.arm()) {
                    self.seq.run_stop(&self.memory.active, &mut self.actions);
                }
            }
            // Setting the division also resets the swing interval [SM p.22].
            "clock_division" => {
                // Turned with KB / STEP held: no octave on their release. Set with no
                // arrow held (a page restoring its controls), it leaves the arrows alone.
                self.arrow_combo |= self.live.kb >= 0.5 || self.live.step >= 0.5;
                pat.division = self.live.clock_division as u8;
                pat.swing_interval = pat.division;
                self.live.swing_interval = self.live.clock_division;
                self.led_flash = Some((
                    Flash::Division(pat.division),
                    (leds::FLASH_S * self.fs) as u32,
                ));
            }
            // RESET/ACCENT and HOLD/REST [SM p.19]: the transport while held, or with
            // SHIFT the live accent and mute [SM p.30].
            "reset_accent" => {
                let down = v >= 0.5;
                if down && shift {
                    self.live_accent = true;
                } else {
                    self.live_accent = false;
                    self.reset_btn = down;
                    self.transport_levels();
                }
            }
            "hold_rest" => {
                let down = v >= 0.5;
                if down && shift {
                    self.live_mute = true;
                } else {
                    self.live_mute = false;
                    self.hold_btn = down;
                    self.transport_levels();
                }
            }
            // SHIFT released: the live functions end [SM p.30].
            "shift" if v < 0.5 => {
                self.live_accent = false;
                self.live_mute = false;
                self.seq.live_ratchet = None;
            }
            // The knobs' functions while a step is edited [SM p.25–28].
            "step_gate" => {
                let g = libm::roundf(self.live.step_gate).clamp(1.0, 8.0) as u8;
                if self.editor.with_step(pat, |s| s.gate = g) {
                    self.led_flash = Some((Flash::Gate(g), (leds::FLASH_S * self.fs) as u32));
                }
            }
            "step_glide" => {
                let on = self.live.step_glide > 0.0;
                self.editor.with_step(pat, |s| s.glide = on);
            }
            "live_ratchet" if shift && self.editor.cursor.is_some() => {
                let n = libm::roundf(self.live.live_ratchet).clamp(1.0, 4.0) as u8;
                if self.editor.with_step(pat, |s| s.ratchet = n) {
                    self.led_flash = Some((Flash::Ratchet(n), (leds::FLASH_S * self.fs) as u32));
                }
            }
            "live_ratchet" if shift => {
                self.seq.live_ratchet = Some(libm::roundf(self.live.live_ratchet) as u8);
            }
            "swing_interval" => {
                pat.swing_interval = self.live.swing_interval as u8;
                // KB / STEP held for it: no octave on release.
                self.arrow_combo |= self.live.kb >= 0.5 || self.live.step >= 0.5;
            }
            "swing_amount" => pat.swing = self.live.swing_amount / 100.0,
            // On an external clock TEMPO is a divider over the straight note values (row
            // 37).
            // (Single Clock Advance ignores TEMPO [SM p.56].)
            "tempo"
                if self.seq.source() == Source::Midi
                    || (self.seq.source() == Source::Jack
                        && self.seq.tempo_mode == TempoMode::AnalogClock) =>
            {
                pat.division = divider_division(self.patch.tempo);
                pat.swing_interval = pat.division;
                self.live.clock_division = f32::from(pat.division);
                self.live.swing_interval = self.live.clock_division;
            }
            _ => {}
        }
        r
    }

    /// The lights' view of the engine (S5.1).
    fn led_view(&self) -> leds::View<'_> {
        leds::View {
            editor: &self.editor,
            pattern: &self.memory.active,
            octave: self.live.octave as u8,
            running: self.seq.running(),
            playing: self.seq.step(),
            flash: self.led_flash.map(|(f, _)| f),
        }
    }

    /// A button's editing and keyboard functions (S3.6, S3.7); false when the button
    /// keeps its transport function.
    fn panel_button(&mut self, id: &str, down: bool, shift: bool) -> bool {
        let (kb, st) = (self.live.kb >= 0.5, self.live.step >= 0.5);
        let mode = self.editor.mode;
        let step_k = id
            .strip_prefix("step_")
            .and_then(|k| k.parse::<usize>().ok());
        let page_k = match id {
            "page_1_8" => Some(0),
            "page_9_16" => Some(1),
            "page_17_24" => Some(2),
            "page_25_32" => Some(3),
            _ => None,
        };
        let held_pattern = self.live.pattern_bank >= 0.5;
        if self.editor.saving.is_some() {
            return self.save_button(id, down, shift, held_pattern, step_k);
        }
        match id {
            // SHIFT + RUN/STOP: held a second, the save function (in `process`); let go
            // sooner in KB mode, the record function (D-099) [SM p.24][SM p.38].
            "run_stop" if down && shift => {
                self.save_hold = Some(self.fs as u32);
                true
            }
            "run_stop" if !down && self.save_hold.take().is_some() => {
                if mode == PanelMode::Kb {
                    // SHIFT + REC: record, with the clock paused [SM p.24].
                    if self.seq.running() {
                        self.seq.run(false, &self.memory.active, &mut self.actions);
                    }
                    self.editor.start_recording();
                }
                true
            }
            // PATTERN (+ SHIFT) held: the step buttons and arrows select a pattern (bank)
            // [SM p.37].
            _ if held_pattern && (step_k.is_some() || id == "kb" || id == "step") => {
                if down {
                    let loc = self.memory.location();
                    let (bank, pat) = (loc / 8, loc % 8);
                    let pick = |cur: usize| match step_k {
                        Some(k) => k.clamp(1, 8) - 1,
                        None if id == "kb" => cur.saturating_sub(1),
                        None => (cur + 1).min(7),
                    };
                    let loc = if shift {
                        pick(bank) * 8 + pat
                    } else {
                        bank * 8 + pick(pat)
                    };
                    self.select_pattern(loc);
                    self.arrow_combo |= id == "kb" || id == "step";
                } else if (id == "kb" || id == "step") && !kb && !st {
                    self.arrow_combo = false;
                }
                true
            }
            // PATTERN + RESET restores; SHIFT + RESET + PATTERN initializes [SM p.39].
            "pattern_bank" | "reset_accent"
                if down
                    && (if id == "pattern_bank" {
                        self.live.reset_accent >= 0.5
                    } else {
                        held_pattern
                    }) =>
            {
                if shift {
                    self.memory.active.initialize();
                } else {
                    self.memory.restore();
                }
                self.sync_timing();
                true
            }
            "pattern_bank" => true,
            "run_stop" if down && self.editor.recording => {
                self.editor.stop_recording(); // RUN/STOP ends recording [SM p.28]
                true
            }
            "kb" | "step" => {
                if down {
                    if shift {
                        // SHIFT + KB / STEP: the mode [SM p.24][SM p.37].
                        self.editor.set_mode(if id == "kb" {
                            PanelMode::Kb
                        } else {
                            PanelMode::Step
                        });
                        self.arrow_combo = true;
                    } else if kb && st {
                        self.arrow_combo = true; // both held: a combination follows
                    }
                } else {
                    if !self.arrow_combo {
                        if mode == PanelMode::Kb || self.editor.cursor.is_some() {
                            // A lone arrow, on release: the octave [SM p.18][SM p.45].
                            let d = if id == "kb" { -1.0 } else { 1.0 };
                            self.live.octave = (self.live.octave + d).clamp(1.0, 8.0);
                        } else {
                            // STEP mode: rotate the pattern, KB to the left [SM p.35].
                            self.memory.active.rotate(id == "kb");
                        }
                    }
                    if !kb && !st {
                        self.arrow_combo = false;
                    }
                }
                true
            }
            _ if step_k.is_some() => {
                let k = step_k.unwrap_or(1).clamp(1, 8) - 1;
                if kb && st {
                    // KB + STEP + step 1–4: the playback order [SM p.41].
                    if down && k < 4 {
                        self.seq.playhead.order = [
                            crate::pattern::Order::Forward,
                            crate::pattern::Order::Reverse,
                            crate::pattern::Order::Pendulum,
                            crate::pattern::Order::Random,
                        ][k];
                        self.arrow_combo = true;
                    }
                    return true;
                }
                if shift && down {
                    let sel = self.editor.shift_step(&mut self.memory.active, k);
                    // Stopped, a selected step's note is heard [SM p.31][SM p.44].
                    if let (Some(i), false) = (sel, self.seq.running()) {
                        self.hear_step(i);
                    }
                    return true;
                }
                if !down && self.audition {
                    self.audition = false;
                    if !self.gate() {
                        self.eg.gate(false, false);
                    }
                }
                if mode == PanelMode::Kb || self.editor.cursor.is_some() {
                    self.key(WHITE_KEYS[k], k, down);
                } else if down {
                    // STEP mode: the step on or off, or the end after SET END [SM p.33].
                    self.editor.step_button(&mut self.memory.active, k);
                }
                true
            }
            _ if page_k.is_some() || id == "set_end" => {
                if shift && down {
                    match page_k {
                        Some(k) => self.editor.shift_page(k),
                        None => self.editor.setting_end = true,
                    }
                    return true;
                }
                if mode == PanelMode::Kb || self.editor.cursor.is_some() {
                    let b = page_k.unwrap_or(4);
                    self.key(BLACK_KEYS[b], 8 + b, down);
                } else if down {
                    // STEP mode: the page, or SET END [SM p.33][SM p.37].
                    match page_k {
                        Some(k) => self.editor.shift_page(k),
                        None => self.editor.setting_end = true,
                    }
                }
                true
            }
            // While a step is edited: ACCENT toggles its accent [SM p.25].
            "reset_accent" if !shift && self.editor.cursor.is_some() => {
                if down {
                    self.editor
                        .with_step(&mut self.memory.active, |s| s.accent = !s.accent);
                }
                true
            }
            // REST: a rest step (step-write) or a toggle (a selected step) [SM p.26].
            "hold_rest" if !shift && (self.editor.step_write || self.editor.cursor.is_some()) => {
                if down {
                    self.editor
                        .enter(&mut self.memory.active, None, false, None);
                }
                true
            }
            _ => false,
        }
    }

    /// The buttons while the save function is on: arrows and SHIFT + step choose the
    /// pattern, BANK (PATTERN) held with them the bank; SHIFT + RUN/STOP saves, RUN/STOP
    /// cancels [SM p.31][SM p.38].
    fn save_button(
        &mut self,
        id: &str,
        down: bool,
        shift: bool,
        bank: bool,
        step_k: Option<usize>,
    ) -> bool {
        let Some(dest) = self.editor.saving else {
            return false;
        };
        let (b, pat) = (dest / 8, dest % 8);
        let pick = |cur: usize, d: Option<bool>| match (step_k, d) {
            (Some(k), _) => k.clamp(1, 8) - 1,
            (None, Some(true)) => (cur + 1).min(7),
            (None, _) => cur.saturating_sub(1),
        };
        match id {
            "run_stop" if down => {
                if shift && self.save_mode != SaveMode::WriteProtect {
                    self.memory.save(dest);
                }
                self.editor.saving = None;
            }
            "kb" | "step" if down => {
                let d = Some(id == "step");
                self.editor.saving = Some(if bank {
                    pick(b, d) * 8 + pat
                } else {
                    b * 8 + pick(pat, d)
                });
            }
            _ if down && step_k.is_some() && (bank || shift) => {
                self.editor.saving = Some(if bank {
                    pick(b, None) * 8 + pat
                } else {
                    b * 8 + pick(pat, None)
                });
            }
            _ => {}
        }
        true
    }

    /// The one-second SHIFT + RUN/STOP hold: the save function begins with the current
    /// location as the destination; recording ends [SM p.38].
    fn save_timer(&mut self, n: usize) {
        let Some(left) = self.save_hold else {
            return;
        };
        if self.live.run_stop < 0.5 {
            self.save_hold = None;
        } else if left as usize <= n {
            self.save_hold = None;
            self.editor.stop_recording();
            self.editor.saving = Some(self.memory.location());
        } else {
            self.save_hold = Some(left - n as u32);
        }
    }

    /// The live timing controls follow the active pattern's.
    fn sync_timing(&mut self) {
        let p = &self.memory.active;
        self.live.clock_division = f32::from(p.division);
        self.live.swing_interval = f32::from(p.swing_interval);
        self.live.swing_amount = p.swing * 100.0;
    }

    /// One of the 13 keys (`semi` above the octave's low C; `slot` 0..13 remembers the
    /// note sent).
    fn key(&mut self, semi: u8, slot: usize, down: bool) {
        if down {
            let n = octave_note(self.live.octave as u8) + semi;
            self.key_notes[slot] = Some(n);
            self.note_in(n, 100, None);
        } else if let Some(n) = self.key_notes[slot].take() {
            self.note_release(n);
        }
    }

    /// A selected step's note sounds while its button is held (sequencer stopped).
    fn hear_step(&mut self, i: usize) {
        let s = self.memory.active.steps[i];
        self.kb_target = s.note_v + self.transpose_v;
        if !self.glide_primed {
            self.glide.jump(self.kb_target);
            self.glide_primed = true;
        }
        self.eg.gate(true, self.gate());
        self.audition = true;
    }

    /// RESET and HOLD from their buttons and jacks: RESET's rise returns to the first
    /// step; while held it repeats, as HOLD repeats the current step [SM p.29][SM p.57].
    fn transport_levels(&mut self) {
        let reset = self.reset_btn || self.reset_jack;
        if reset && !self.seq.reset_held {
            self.seq.reset(&self.memory.active, &mut self.actions);
        }
        self.seq.reset_held = reset;
        self.seq.hold = self.hold_btn || self.hold_jack;
    }

    /// The RUN/STOP, RESET and HOLD jacks, once per host sample while patched: RUN/STOP
    /// runs while high and stops when low (each edge acts as the button does, the last
    /// action wins) [SM p.57].
    fn transport_jacks(&mut self) {
        if self.bay.is_patched(jacks::IN_RUN_STOP) {
            let v = self.input(jacks::IN_RUN_STOP, 0.0);
            if let Some(on) = self.run_in.edge(v) {
                self.seq.run(on, &self.memory.active, &mut self.actions);
            }
        }
        let mut changed = false;
        if self.bay.is_patched(jacks::IN_RESET) {
            let v = self.input(jacks::IN_RESET, 0.0);
            if let Some(on) = self.reset_in.edge(v) {
                self.reset_jack = on;
                changed = true;
            }
        }
        if self.bay.is_patched(jacks::IN_HOLD) {
            let v = self.input(jacks::IN_HOLD, 0.0);
            if let Some(on) = self.hold_in.edge(v) {
                self.hold_jack = on;
                changed = true;
            }
        }
        if changed {
            self.transport_levels();
        }
    }

    /// Selects pattern location `loc`: while running with delay pattern change on, at
    /// the end of the current pattern's pass, otherwise now [SM p.38].
    pub fn select_pattern(&mut self, loc: usize) {
        if self.seq.running() && self.delay_change {
            self.seq.queue(loc);
        } else {
            self.take_pattern(loc);
            self.seq.switch_now(&self.memory.active, &mut self.actions);
        }
    }

    /// Location `loc` becomes the active pattern; without load saved timing the division
    /// and swing stay as they were [SM p.38][SM p.62].
    fn take_pattern(&mut self, loc: usize) {
        let old = self.memory.active;
        // Auto save: the changes become permanent when the pattern changes [SM p.38].
        if self.save_mode == SaveMode::Auto {
            self.memory.save(self.memory.location());
        }
        self.memory.select(loc);
        let p = &mut self.memory.active;
        if !self.load_timing {
            p.division = old.division;
            p.swing = old.swing;
            p.swing_interval = old.swing_interval;
        }
        self.sync_timing();
    }

    /// Live transpose, volts (0 until a key or MIDI note transposes) [SM p.30][SM p.43].
    pub fn transpose_v(&self) -> f32 {
        self.transpose_v
    }

    /// Whether the voice's accent is on (a step's, or the live accent).
    pub fn accent(&self) -> bool {
        self.accent_on
    }

    /// A MIDI real-time byte (clock, START, CONTINUE, STOP) for the sequencer.
    pub fn midi_realtime(&mut self, status: u8) {
        self.midi_flash();
        self.seq
            .midi_realtime(status, &self.memory.active, &mut self.actions);
    }

    /// Does what the sequencer has due.
    fn act(&mut self, a: Action) {
        match a {
            Action::Play { step } => {
                self.editor.chase(step);
                self.tempo_led = (leds::TEMPO_S * self.fs) as u32;
                let s = self.memory.active.steps[step.min(crate::pattern::STEPS - 1)];
                // ASSIGN counts every step, rests too; only pattern accents (S4.2).
                let p = &self.memory.active;
                let pps = f64::from(self.clock_out_ppqn) * division_quarters(p.division);
                let accented = s.accent && !s.rest && !self.live_mute;
                self.assign
                    .play(step, p.len(), pps, self.clock_out_swing, accented);
                // Live mute: the sequencer moves on silently [SM p.30].
                self.seq_rest = s.rest || self.live_mute;
                if self.seq_rest {
                    self.seq_off(); // a rest ends a tie
                    return;
                }
                let v = s.note_v + self.transpose_v;
                self.kb_target = v;
                if !s.glide || !self.glide_primed {
                    self.glide.jump(v);
                }
                self.glide_primed = true;
                self.accent_on = s.accent || self.live_accent;
                // A tied previous step still holds the gate: legato.
                let legato = self.seq_gate || self.key_gate || self.ext_gate;
                self.eg.gate(true, legato);
                self.seq_gate = true;
            }
            Action::Retrigger => {
                if !self.seq_rest {
                    self.eg.gate(true, false);
                    self.seq_gate = true;
                }
            }
            Action::Off => self.seq_off(),
        }
    }

    fn seq_off(&mut self) {
        if self.seq_gate {
            self.seq_gate = false;
            if !self.key_gate && !self.ext_gate {
                self.eg.gate(false, false);
            }
        }
    }

    pub fn set_patch(&mut self, p: &Patch) {
        self.patch = *p;
        self.apply_patch();
    }

    pub fn connect(&mut self, inp: usize, out: usize) -> bool {
        self.bay.connect(inp, out)
    }

    /// Removes the cable at `inp`; an unplugged GATE reads 0 V (a high gate falls).
    pub fn disconnect(&mut self, inp: usize) {
        self.bay.disconnect(inp);
        self.unplugged(inp);
    }

    /// An input lost its cable (or its external value): it reads 0 V again.
    fn unplugged(&mut self, inp: usize) {
        match inp {
            jacks::IN_GATE => {
                self.ext_gate_edge(false);
                self.gate_in = jacks::gate();
            }
            jacks::IN_TEMPO => {
                self.tempo_in = jacks::logic();
                self.tempo_prev = 0.0;
                self.seq.jack_unplugged();
            }
            // A logic input reads 0 V: a high level falls.
            jacks::IN_RUN_STOP => {
                if self.run_in.edge(0.0) == Some(false) {
                    self.seq.run(false, &self.memory.active, &mut self.actions);
                }
            }
            jacks::IN_RESET => {
                self.reset_in = jacks::logic();
                self.reset_jack = false;
                self.transport_levels();
            }
            jacks::IN_HOLD => {
                self.hold_in = jacks::logic();
                self.hold_jack = false;
                self.transport_levels();
            }
            _ => {}
        }
    }

    /// The TEMPO jack, once per host sample while patched: the tempo CV (as knob
    /// travel), or pulses and the step address for the sequencer.
    fn tempo_jack(&mut self) -> f32 {
        if !self.bay.is_patched(jacks::IN_TEMPO) {
            return 0.0;
        }
        let v = self.input(jacks::IN_TEMPO, 0.0);
        let slope_v_per_ms = (v - self.tempo_prev) * self.fs / 1000.0;
        self.tempo_prev = v;
        let pat = &self.memory.active;
        match self.seq.tempo_mode {
            // ±5 V (or 0..5 V) spans the whole knob from its centre [SM p.56].
            TempoMode::Cv => (jacks::tempo_frac(v, self.tempo_unipolar) - 0.5) * 10.0,
            TempoMode::SingleClockAdvance | TempoMode::AnalogClock => {
                if self.tempo_in.edge(v) == Some(true)
                    && slope_v_per_ms >= jacks::TEMPO_EDGE_V_PER_MS
                {
                    self.seq.jack_pulse(pat, &mut self.actions);
                }
                0.0
            }
            TempoMode::StepAddress => {
                let f = jacks::tempo_frac(v, self.tempo_unipolar);
                self.seq.jack_address(f, pat, &mut self.actions);
                0.0
            }
        }
    }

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

    /// The accent for the notes that follow (the sequencer's accented steps, S3).
    pub fn set_accent(&mut self, on: bool) {
        self.accent_on = on;
    }

    fn play(&mut self, ev: MonoEvent) {
        match ev {
            MonoEvent::Play { note, legato, .. } => {
                self.kb_target = note_volts(note);
                if !self.glide_primed {
                    self.glide.jump(self.kb_target);
                    self.glide_primed = true;
                }
                // A new key while the GATE jack holds the gate high is legato too (OR).
                self.eg.gate(true, legato || self.ext_gate);
                self.key_gate = true;
            }
            MonoEvent::Release => {
                self.key_gate = false;
                if !self.ext_gate && !self.seq_gate {
                    self.eg.gate(false, false);
                }
            }
            MonoEvent::None => {}
        }
    }

    /// A MIDI (or host) note: its velocity is kept for ASSIGN and, in the record and
    /// step edit functions, ≥ 96 turns the step's accent on, lower off [SM p.57].
    pub fn note_on(&mut self, note: u8, velocity: u8) {
        self.midi_flash();
        if velocity == 0 {
            return self.note_off(note);
        }
        self.midi_cv.velocity = MidiCv::volts(velocity);
        self.note_in(note, velocity, Some(velocity >= 96));
    }

    pub fn note_off(&mut self, note: u8) {
        self.midi_flash();
        self.note_release(note);
    }

    /// A note from MIDI or the panel's keys (`accent` None: the step's accent stays).
    fn note_in(&mut self, note: u8, velocity: u8, accent: Option<bool>) {
        let note = note.min(127);
        self.sustained &= !(1u128 << note);
        // Recording or a step edited (KB mode): the note goes into the pattern, and is
        // heard while the sequencer is stopped [SM p.24][SM p.31].
        let e = self.editor;
        if e.step_write || e.cursor.is_some() {
            let held = self.notes.held() > 0;
            let v = note_volts(note.min(127));
            self.editor
                .enter(&mut self.memory.active, Some(v), held, accent);
            if self.seq.running() {
                return;
            }
        } else if self.seq.running() {
            // While the sequencer runs, a key transposes the pattern from its next step:
            // the low C of octave 4 (note 48, −1 V) is no transposition (row 32)
            // [SM p.30].
            self.transpose_v = note_volts(note.min(127)) - note_volts(TRANSPOSE_REF_NOTE);
            return;
        }
        let ev = self.notes.press(note, velocity);
        self.play(ev);
    }

    /// A key let go; with CC 64 held the note stays until the pedal is released.
    fn note_release(&mut self, note: u8) {
        let note = note.min(127);
        if self.sustain {
            self.sustained |= 1u128 << note;
            return;
        }
        let ev = self.notes.release(note);
        self.play(ev);
    }

    /// The MIDI LED lights for a moment.
    fn midi_flash(&mut self) {
        self.midi_led = (MIDI_LED_S * self.fs) as u32;
    }

    /// The last output sample before the output limiter, full scale (S2.9).
    pub fn pre_limit(&self) -> f32 {
        self.pre_limit
    }

    /// The ASSIGN output's mode (0..16; program changes 71–86) [SM p.57].
    pub fn assign_mode(&self) -> u8 {
        self.assign_mode
    }

    /// The MIDI values ASSIGN can output.
    pub fn midi_cv(&self) -> MidiCv {
        self.midi_cv
    }

    /// The GATE jack crosses its thresholds: OR-ed with the key gate (D-084 row 22).
    fn ext_gate_edge(&mut self, on: bool) {
        if on == self.ext_gate {
            return;
        }
        self.ext_gate = on;
        if !self.key_gate && !self.seq_gate {
            self.eg.gate(on, false);
        }
    }

    /// MIDI channel messages (the host has filtered the channel): pitch bend, RPN 0 for
    /// its depth, all notes off.
    pub fn midi_message(&mut self, status: u8, d1: u8, d2: u8) {
        self.midi_flash();
        match status & 0xF0 {
            0xE0 => {
                let v = (i32::from(d2) << 7 | i32::from(d1)) - 8192;
                self.bend_v = v as f32 / 8192.0 * f32::from(self.bend_st) / 12.0;
                self.midi_cv.bend = v as f32 / 8192.0 * 5.0;
            }
            // Program changes 1–64: the pattern location; 71–86: the ASSIGN mode [SM p.57].
            0xC0 => match d1 {
                0..=63 => self.select_pattern(usize::from(d1)),
                70..=85 => self.assign_mode = d1 - 70,
                _ => {}
            },
            0xD0 => self.midi_cv.pressure = MidiCv::volts(d1),
            0xB0 => match d1 {
                1 => self.midi_cv.cc[0] = MidiCv::volts(d2),
                2 => self.midi_cv.cc[1] = MidiCv::volts(d2),
                4 => self.midi_cv.cc[2] = MidiCv::volts(d2),
                7 => self.midi_cv.cc[3] = MidiCv::volts(d2),
                // CC 5: the glide time on the knob's law, until GLIDE moves (row 34).
                5 => {
                    self.glide_cc = Some(f32::from(d2.min(127)) / 127.0 * 10.0);
                    self.apply_patch();
                }
                // CC 64: sustain (row 34).
                64 => {
                    self.sustain = d2 >= 64;
                    if !self.sustain {
                        let held = core::mem::take(&mut self.sustained);
                        for n in (0..128u8).filter(|&n| held & (1u128 << n) != 0) {
                            let ev = self.notes.release(n);
                            self.play(ev);
                        }
                    }
                }
                // CC 65: portamento on/off (D-100).
                65 => {
                    self.portamento = d2 >= 64;
                    self.apply_patch();
                }
                101 => self.rpn.0 = d2,
                100 => self.rpn.1 = d2,
                6 if self.rpn == (0, 0) => self.bend_st = d2.min(12),
                120 | 123 => {
                    self.sustained = 0;
                    let ev = self.notes.clear();
                    self.play(ev);
                }
                _ => {}
            },
            _ => {}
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
        if self.bay.is_patched(jacks::IN_GATE) {
            let v = self.input(jacks::IN_GATE, 0.0);
            if let Some(on) = self.gate_in.edge(v) {
                self.ext_gate_edge(on);
            }
        }
        let goal = self.targets.arr();
        for (s, g) in self.smooth.iter_mut().zip(goal) {
            *s += (g - *s) * self.smooth_a;
        }
        let t = Targets::from_arr(self.smooth);
        let p = self.patch;

        let kb = self.glide.step(self.kb_target) + self.bend_v;
        let lfo = self
            .lfo
            .step(lfo_hz(p.lfo_rate, self.input(jacks::IN_LFO_RATE, 0.0)));
        let lfo_wave = if p.lfo_square { lfo.square } else { lfo.tri };
        let eg = self.eg.step();
        let acc = self.accent.step(self.accent_on && self.gate());
        // Accent Out CV Only: with ASSIGN on Accent the voice's accent is off [SM p.61].
        let (acc_cut, acc_gain) = if self.accent_cv_only && self.assign_mode == 0 {
            (0.0, 1.0)
        } else {
            Accent::amounts(acc)
        };
        let assign = self.assign.value(self.assign_mode, &self.midi_cv, acc);

        let vco_src = if p.vco_mod_eg {
            self.input(jacks::IN_VCO_MOD, eg)
        } else {
            lfo_wave
        };
        let (mod_v, mod_duty) = vco_mod(vco_src, t.vco_mod, p.vco_mod_pw);
        let pitch = t.freq_v + kb + self.input(jacks::IN_VCO_1V_OCT, 0.0) + mod_v;
        let f = hz(pitch, self.input(jacks::IN_VCO_LIN_FM, 0.0));
        let o = self.vco.step(f, t.duty + mod_duty);
        let wave = if p.vco_pulse { o.pulse } else { o.saw };
        let n = self.noise.step();

        let b = self.input(jacks::IN_EXT_AUDIO, n);
        let m = crossfade(wave, b, travel(t.mix, self.input(jacks::IN_MIX_CV, 0.0)));
        let mix = saturate(self.ac.step(m), MIXER_LIMIT_V);

        let vcf_src = if p.vcf_mod_eg { eg } else { lfo_wave };
        let cutoff_oct = t.cutoff_v
            + self.input(jacks::IN_VCF_CUTOFF, 0.0)
            + vcf_mod(vcf_src, t.vcf_mod, p.vcf_mod_invert)
            + acc_cut;
        let res =
            (t.res + jacks::RES_TRAVEL_PER_V * self.input(jacks::IN_VCF_RES, 0.0)).clamp(0.0, 1.0);
        let mode = if p.vcf_highpass {
            Mode::HighPass
        } else {
            Mode::LowPass
        };
        let fc = libm::exp2f(cutoff_oct).clamp(10.0, MAX_CUTOFF_FRAC * self.fs_os);
        self.ladder.set(fc, self.fs_os, res, mode);
        let y = soft_limit(self.ladder.process(mix), VCF_KNEE_V, VCF_LIMIT_V);

        let gain = vca_gain(p.vca_on, eg, self.input(jacks::IN_VCA_CV, 0.0)) * acc_gain;
        let vca = y * gain * t.volume;

        let vc_mix = crossfade(
            self.input(jacks::IN_MIX_1, 0.0),
            self.input(jacks::IN_MIX_2, MIX2_NORMAL_V),
            travel(t.vc_mix, self.input(jacks::IN_VC_MIX_CTRL, 0.0)),
        );
        let mult = self.input(jacks::IN_MULT, 0.0);
        self.outs = [
            vca,
            n,
            y,
            o.saw,
            o.pulse,
            lfo.tri,
            lfo.square,
            vc_mix,
            mult,
            mult,
            assign,
            eg,
            kb,
            if self.gate() { jacks::GATE_OUT_V } else { 0.0 },
        ];
        vca
    }

    /// Renders `out.len()` mono frames (full scale 1.0).
    pub fn process(&mut self, out: &mut [f32]) {
        let mut buf = [0.0f32; 4];
        let mut o = [0.0f32; 1];
        let os = self.os;
        self.save_timer(out.len());
        self.midi_led = self.midi_led.saturating_sub(out.len() as u32);
        for x in out.iter_mut() {
            self.transport_jacks();
            let knob = (self.patch.tempo + self.tempo_jack()).clamp(0.0, 10.0);
            let bpm = f64::from(map::TEMPO_BPM.at(knob));
            self.tempo_led = self.tempo_led.saturating_sub(1);
            if let Some((_, n)) = &mut self.led_flash {
                *n = n.saturating_sub(1);
                if *n == 0 {
                    self.led_flash = None;
                }
            }
            let running = self.seq.running();
            if running && !self.was_running {
                self.assign.start(); // the clock counts from the first step
            }
            self.was_running = running;
            let pending = self.seq.pending();
            let next = pending.map(|l| self.memory.saved(l));
            let switched = self
                .seq
                .tick(bpm, &self.memory.active, next, os, &mut self.actions);
            if let (true, Some(l)) = (switched, pending) {
                self.take_pattern(l);
            }
            // Stopped with a change still queued: it takes effect now, as a selection
            // made while stopped does (row 39, S3.12).
            if let (false, Some(l)) = (self.seq.running(), self.seq.pending()) {
                self.take_pattern(l);
                self.seq.switch_now(&self.memory.active, &mut self.actions);
            }
            let due = self.actions;
            self.actions.clear();
            for (j, b) in buf[..os].iter_mut().enumerate() {
                for &(at, a) in due.as_slice() {
                    if at == j {
                        self.act(a);
                    }
                }
                *b = self.voice();
            }
            let p = &self.memory.active;
            let pps = f64::from(self.clock_out_ppqn) * division_quarters(p.division);
            self.assign.tick(
                self.seq.running(),
                self.seq.rate(),
                pps,
                self.clock_out_swing,
            );
            self.down.downsample(&buf[..os], &mut o);
            if let Some(lp) = self.hi_lp.as_mut() {
                o[0] = lp.process(o[0]);
            }
            self.dc += (o[0] - self.dc) * self.dc_a;
            self.pre_limit = (o[0] - self.dc) * OUT_PER_V;
            *x = soft_limit(self.pre_limit, OUT_KNEE, 1.0);
            self.count_notes();
        }
    }
}

impl kit::Instrument for Engine {
    const ID: &'static str = "skillet";
    const PATCH: &'static [kit::params::ControlInfo] = &params::PATCH_CONTROLS;
    const PATCH_VERSION: u32 = params::PATCH_VERSION;
    /// MIDI channel (0 omni); follow MIDI clock and follow MIDI start/stop (setup page 8,
    /// on/off, default on); the TEMPO jack's mode (0 CV, 1 Single Clock Advance (default),
    /// 2 Analog Clock, 3 Step Address), clock input PPQN (1–14, 24, 48; default 4) and
    /// 0..+5 V range (default off); delay pattern change and load saved timing (page 8,
    /// default on); save mode (page 6: 0 manual (default), 1 auto, 2 write protect); the
    /// ASSIGN source (page 1: 0..15 in the manual's order, default 1, the sequencer
    /// clock), clock output PPQN (page 5, as page 4), clock output swing (8.3, default
    /// on) and accent out CV only (8.4, default off) [SM p.38][SM p.56][SM p.59–62].
    const SETTINGS: &'static [&'static str] = &[
        "midi_channel",
        "follow_midi_clock",
        "follow_midi_start_stop",
        "tempo_jack_mode",
        "clock_in_ppqn",
        "tempo_jack_unipolar",
        "delay_pattern_change",
        "load_saved_timing",
        "save_mode",
        "assign_source",
        "clock_out_ppqn",
        "clock_out_swing",
        "accent_out_cv_only",
    ];
    /// `gate` (0/1), `kb_v` (the KB output), `eg_v` (the EG output) and `editing` (1 while
    /// a step is edited: TEMPO and GLIDE set its gate and glide, S3.8) and `midi` (the MIDI
    /// LED, S3.9).
    /// The voice's gate, KB and EG volts, a step edited, the MIDI light; the playing step
    /// (−1 stopped), running, and the lights in the kit's LED bits code: OCTAVE /
    /// LOCATION, the 8 step lights, the tempo light (S5.1, crate::leds).
    const INDICATORS: &'static [&'static str] = &[
        "gate", "kb_v", "eg_v", "editing", "midi", "step", "running", "location", "steps", "tempo",
        "memory", "notes", "note_v", "velocity",
    ];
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

    const DATA: &'static [kit::params::DataBlock] = &params::DATA;

    /// Block 0 `pattern`: the active pattern; blocks 1..=8 `bank_1` … `bank_8`.
    fn data(&self, k: usize, out: &mut [f32]) {
        match k {
            0 if out.len() >= PATTERN_LEN => self.memory.active.write_data(out),
            1..=BANKS if out.len() >= BANK_LEN => self.memory.write_bank(k - 1, out),
            _ => {}
        }
    }

    fn set_data(&mut self, k: usize, values: &[f32]) {
        match k {
            0 => {
                if let Some(p) = Pattern::read_data(values) {
                    self.memory.active = p;
                }
            }
            1..=BANKS => {
                self.memory.read_bank(k - 1, values);
            }
            _ => {}
        }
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
            self.seq.follow_clock = c >= 0.5;
        }
        if let Some(c) = ok(2) {
            self.seq.follow_start_stop = c >= 0.5;
        }
        if let Some(c) = ok(3) {
            let m = TempoMode::from_index(c.clamp(0.0, 3.0));
            if m != self.seq.tempo_mode {
                self.seq.jack_unplugged(); // a new mode starts from the other clocks
                self.seq.tempo_mode = m;
            }
        }
        if let Some(c) = ok(4) {
            self.seq.ppqn = snap_ppqn(c);
        }
        if let Some(c) = ok(5) {
            self.tempo_unipolar = c >= 0.5;
        }
        if let Some(c) = ok(6) {
            self.delay_change = c >= 0.5;
        }
        if let Some(c) = ok(7) {
            self.load_timing = c >= 0.5;
        }
        if let Some(c) = ok(9) {
            let a = libm::roundf(c.clamp(0.0, 15.0)) as u8;
            if a != self.assign_setting {
                self.assign_setting = a;
                self.assign_mode = a;
            }
        }
        if let Some(c) = ok(10) {
            self.clock_out_ppqn = snap_ppqn(c);
        }
        if let Some(c) = ok(11) {
            self.clock_out_swing = c >= 0.5;
        }
        if let Some(c) = ok(12) {
            self.accent_cv_only = c >= 0.5;
        }
        if let Some(c) = ok(8) {
            self.save_mode = match libm::roundf(c.clamp(0.0, 2.0)) as u8 {
                0 => SaveMode::Manual,
                1 => SaveMode::Auto,
                _ => SaveMode::WriteProtect,
            };
        }
    }

    fn setting(&self, k: usize) -> f32 {
        match k {
            0 => self.midi_channel,
            1 => f32::from(u8::from(self.seq.follow_clock)),
            2 => f32::from(u8::from(self.seq.follow_start_stop)),
            3 => self.seq.tempo_mode.index(),
            4 => f32::from(self.seq.ppqn),
            5 => f32::from(u8::from(self.tempo_unipolar)),
            6 => f32::from(u8::from(self.delay_change)),
            7 => f32::from(u8::from(self.load_timing)),
            8 => self.save_mode as u8 as f32,
            9 => f32::from(self.assign_mode),
            10 => f32::from(self.clock_out_ppqn),
            11 => f32::from(u8::from(self.clock_out_swing)),
            12 => f32::from(u8::from(self.accent_cv_only)),
            _ => f32::NAN,
        }
    }

    fn setting_range(k: usize) -> Option<(f32, f32)> {
        match k {
            0 => Some((0.0, 16.0)),
            1 | 2 | 5 | 6 | 7 | 11 | 12 => Some((0.0, 1.0)),
            3 => Some((0.0, 3.0)),
            4 | 10 => Some((1.0, 48.0)),
            8 => Some((0.0, 2.0)),
            9 => Some((0.0, 15.0)),
            _ => None,
        }
    }

    fn setting_step(k: usize) -> Option<f32> {
        (k < Self::SETTINGS.len()).then_some(1.0)
    }

    /// The PPQN pages list 1–14, 24 and 48 [SM p.59–60].
    fn setting_ok(k: usize, x: f32) -> bool {
        !matches!(k, 4 | 10) || snap_ppqn(x) as f32 == x
    }

    fn midi_realtime(&mut self, status: u8) {
        Engine::midi_realtime(self, status);
    }

    fn latency_s(&self) -> Option<f64> {
        Some(f64::from(self.down.down_latency()) / f64::from(self.fs))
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
        if v.is_none() && !self.bay.is_patched(inp) {
            self.unplugged(inp);
        }
    }

    fn indicator(&self, k: usize) -> f32 {
        match k {
            0 => f32::from(u8::from(self.gate())),
            1 => self.outs[jacks::OUT_KB],
            2 => self.eg.level(),
            3 => f32::from(u8::from(self.editor.cursor.is_some())),
            4 => f32::from(u8::from(self.midi_led > 0)),
            5 if self.seq.running() => self.seq.step() as f32,
            5 => -1.0,
            6 => f32::from(u8::from(self.seq.running())),
            7 => self.led_view().location() as f32,
            8 => self.led_view().steps() as f32,
            9 => {
                let external = self.seq.source() != Source::Internal;
                self.led_view().tempo(self.tempo_led > 0, external) as f32
            }
            // Saves so far, below 2^24 so the f32 is exact.
            10 => (self.memory.saves() & 0xff_ffff) as f32,
            // MIDI out (S5.6): below 2^24, so the f32 is exact.
            11 => self.out_notes as f32,
            12 => self.note_v,
            13 => self.note_velocity,
            _ => f32::NAN,
        }
    }

    fn process(&mut self, out: &mut [f32]) {
        Engine::process(self, out);
    }
}
