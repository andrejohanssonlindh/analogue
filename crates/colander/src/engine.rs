//! The Colander engine (C2.7, C3): the voice parts wired as SPEC §1 draws them, played
//! by the sequencers (crate::transport) and from MIDI notes while they are stopped
//! (D-112 row 27: both VCOs from C4, the note's gate on both EGs, last-note priority).
//!
//! The voice runs at 4x up to 50 kHz, 2x up to 100 kHz and 1x above, as Kettle's, and is
//! decimated by `dsp::oversample`. The transport runs once per host sample, before the
//! voice. Every jack of SPEC §3 works (C3, C4.1): the voice's inputs are read at the
//! oversampled rate, so audio-rate patches work; VCO 2's input is normalled to VCO 1's,
//! each PWM input to its sub saw in WAVE middle; the oscillator outputs are soft-limited
//! to ±5.2 V (D-122); MIDI IN takes no cable.
//!
//! Per host sample (C3):
//! - the transport's pulses; a played step moves its sequencer's VCO pitch (ASSIGN OSC)
//!   and sub divisors (ASSIGN SUB 1/2) by the step's volts, and with EG on triggers both
//!   EGs and the TRIGGER output;
//! - TRIGGER (button or input): EG on, a rising edge triggers; EG off, a gate while
//!   high; EG Held, ignored (SPEC §2, 1.1.0);
//! - SEQ 1/2 out: the step's volts, quantized alone (D-111 row 10), ±5 V span with the
//!   SEQ OCT hold, unquantized with the QUANTIZE hold.
//!
//! MIDI (C3.5, SPEC §4, D-112 rows 26–29, D-119): notes play both VCOs from C4 and gate
//! the EGs while stopped, and transpose the sequence while running; the CC table; START,
//! STOP and CONTINUE unless the transport setting is off; clock ticks (crate::transport).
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
use crate::pitch::{Pitch, Quantize, SEQ_OCT_SPAN, knob_v, quantize, step_v};
use crate::transport::{self, Controls, Transport};
use crate::vcf::{Vcf, cutoff_hz, mix};
use dsp::butter::ButterLp;
use dsp::oversample::{Factor, Oversampler};
use dsp::rng::Rng;
use dsp::softsat::soft_limit;
use kit::clockdiv::Merge;
use kit::gate::Gate;
use kit::midicc::Cc14;
use kit::midiclock::ClockEvent;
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
/// Gate and clock outputs, volts (SPEC §3).
pub const PULSE_V: f32 = 5.0;
/// VCO frequency CCs: ±2.5 octaves added to the knob [CM p.41].
pub const CC_FREQ_OCT: f32 = 2.5;
/// How long the MIDI IN light stays lit after MIDI data, s (as Skillet's, C4.2).
const MIDI_LED_S: f32 = 0.03;

/// Hold functions (controls.json `hold`): set by id like a control, not stored.
pub const HOLD_IDS: [&str; 2] = ["seq_out_wide", "seq_out_unquantized"];

/// Input and output jack indices used here (jacks::INPUT_IDS / OUTPUT_IDS order).
mod jack {
    pub const IN_VCO: [usize; 2] = [0, 4];
    pub const IN_SUB: [usize; 2] = [1, 5];
    pub const IN_PWM: [usize; 2] = [2, 6];
    pub const IN_VCA: usize = 3;
    pub const IN_CUTOFF: usize = 7;
    pub const IN_PLAY: usize = 8;
    pub const IN_RESET: usize = 9;
    pub const IN_TRIGGER: usize = 10;
    pub const IN_RHYTHM: [usize; 4] = [11, 12, 13, 14];
    pub const IN_MIDI: usize = 15;
    pub const IN_CLOCK: usize = 16;
    pub const OUT_VCA: usize = 0;
    /// Per VCO: [VCO, SUB 1, SUB 2].
    pub const OUT_OSC: [[usize; 3]; 2] = [[1, 2, 3], [5, 6, 7]];
    pub const OUT_VCA_EG: usize = 4;
    pub const OUT_VCF_EG: usize = 8;
    pub const OUT_SEQ: [usize; 2] = [9, 11];
    pub const OUT_SEQ_CLK: [usize; 2] = [10, 12];
    pub const OUT_CLOCK: usize = 13;
    pub const OUT_TRIGGER: usize = 14;
}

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
    /// Sequencer i's step knobs as volts over the SEQ OCT span, and the span.
    steps_v: [[f32; transport::STEPS]; 2],
    span_v: f32,
    /// ASSIGN: [OSC, SUB 1, SUB 2] per sequencer.
    assign: [[bool; 3]; 2],
    rhythm_index: [f32; transport::GENERATORS],
    /// Generators assigned to each sequencer.
    assigned: [u32; 2],
    tempo_hz: f32,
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
            steps_v: [
                [p.seq1_step1, p.seq1_step2, p.seq1_step3, p.seq1_step4],
                [p.seq2_step1, p.seq2_step2, p.seq2_step3, p.seq2_step4],
            ]
            .map(|r| r.map(|k| step_v(map::STEP_FRACTION.at(k), p.seq_oct))),
            span_v: SEQ_OCT_SPAN[(libm::roundf(p.seq_oct) as i32).clamp(0, 2) as usize],
            assign: [
                [p.seq1_assign_osc, p.seq1_assign_sub1, p.seq1_assign_sub2],
                [p.seq2_assign_osc, p.seq2_assign_sub1, p.seq2_assign_sub2],
            ],
            rhythm_index: [p.rhythm1, p.rhythm2, p.rhythm3, p.rhythm4],
            assigned: [
                [
                    p.rhythm1_seq1,
                    p.rhythm2_seq1,
                    p.rhythm3_seq1,
                    p.rhythm4_seq1,
                ],
                [
                    p.rhythm1_seq2,
                    p.rhythm2_seq2,
                    p.rhythm3_seq2,
                    p.rhythm4_seq2,
                ],
            ]
            .map(|r| {
                r.iter()
                    .enumerate()
                    .fold(0, |m, (k, &on)| m | (u32::from(on) << k))
            }),
            tempo_hz: map::TEMPO_HZ.at(p.tempo),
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
    /// Above a 100 kHz host rate the voice runs at 1x: this low-pass stands in for the
    /// decimation filter (C2.10).
    hi_lp: Option<ButterLp<4>>,
    dc: f32,
    dc_a: f32,
    notes: MonoNotes,
    note_v: f32,
    key_gate: bool,
    bay: Bay,
    transport: Transport,
    merge: Merge,
    /// Output jacks' volts at the last host sample (inputs read them through the bay).
    outs: [f32; jacks::OUTPUTS],
    play_in: Gate,
    reset_in: Gate,
    trigger_in: Gate,
    /// TRIGGER's level (button or input) and the gate it holds with EG off.
    trigger_high: bool,
    eg_gate: bool,
    /// The step each sequencer plays, volts over the SEQ OCT span.
    seq_v: [f32; 2],
    seq_out_wide: bool,
    seq_out_unquantized: bool,
    /// Host samples the MIDI IN light stays lit (C4.2).
    midi_led: u32,
    /// MIDI: the transport follows START/STOP/CONTINUE; the VCO frequency CCs (14-bit)
    /// and their volts; the EG time CCs.
    midi_transport: bool,
    cc_freq: [Cc14; 2],
    cc_freq_v: [f32; 2],
    cc_eg: [Cc14; 4],
    /// Each VCO's frequency and sub divisors at the last oversampled sample.
    last_hz: [f32; 2],
    last_div: [[u32; 2]; 2],
    last_fc: f32,
}

/// The oscillator jacks' soft limit, volts (C4.1a, D-122): ±5 V waves pass, their
/// band-limiting overshoot is held under the limit.
const JACK_KNEE_V: f32 = 4.8;
const JACK_LIMIT_V: f32 = 5.2;

/// Corner of the output low-pass at host rates above 100 kHz, Hz (C2.10).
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
            hi_lp: (os == 1).then(|| ButterLp::new(sample_rate, HI_LP_HZ)),
            dc: 0.0,
            dc_a: 1.0 - libm::expf(-2.0 * core::f32::consts::PI * OUT_COUPLING_HZ / sample_rate),
            notes: MonoNotes::new(Priority::Last),
            note_v: 0.0,
            key_gate: false,
            bay: Bay::new(),
            transport: Transport::new(sample_rate),
            merge: Merge::Or,
            outs: [0.0; jacks::OUTPUTS],
            play_in: Gate::default(),
            reset_in: Gate::default(),
            trigger_in: Gate::default(),
            trigger_high: false,
            eg_gate: false,
            seq_v: [0.0; 2],
            seq_out_wide: false,
            seq_out_unquantized: false,
            midi_led: 0,
            midi_transport: true,
            cc_freq: [Cc14::new(4), Cc14::new(12)],
            cc_freq_v: [0.0; 2],
            cc_eg: [Cc14::new(23), Cc14::new(24), Cc14::new(28), Cc14::new(29)],
            last_hz: [0.0; 2],
            last_div: [[16; 2]; 2],
            last_fc: 0.0,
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

    /// A control's value by id (NaN if unknown).
    pub fn get_value(&self, id: &str) -> f32 {
        match id {
            "seq_out_wide" => f32::from(u8::from(self.seq_out_wide)),
            "seq_out_unquantized" => f32::from(u8::from(self.seq_out_unquantized)),
            _ => params::get(&self.patch, &self.live, id).unwrap_or(f32::NAN),
        }
    }

    /// Each VCO's frequency, Hz, at the last sample.
    pub fn vco_hz(&self) -> [f32; 2] {
        self.last_hz
    }

    /// Each VCO's sub divisors [SUB 1, SUB 2] at the last sample.
    pub fn sub_divs(&self) -> [[u32; 2]; 2] {
        self.last_div
    }

    /// The filter's cutoff at the last sample, Hz.
    pub fn vcf_hz(&self) -> f32 {
        self.last_fc
    }

    /// Sequencers and clock.
    pub fn transport(&self) -> &Transport {
        &self.transport
    }

    /// An output jack's volts at the last sample (jacks::OUTPUT_IDS order).
    pub fn jack_out(&self, k: usize) -> f32 {
        self.outs.get(k).copied().unwrap_or(0.0)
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
        self.update_gate();
    }

    /// Sets a control by id, or a hold function (`HOLD_IDS`).
    pub fn set(&mut self, id: &str, v: f32) -> SetResult {
        let on = v >= 0.5;
        match id {
            "seq_out_wide" => {
                self.seq_out_wide = on;
                return SetResult::Live;
            }
            "seq_out_unquantized" => {
                self.seq_out_unquantized = on;
                return SetResult::Live;
            }
            _ => {}
        }
        let was = self.live;
        let r = params::set(&mut self.patch, &mut self.live, id, v);
        match r {
            SetResult::Patch => self.apply_patch(),
            SetResult::Live => self.live_changed(was),
            SetResult::Unknown => {}
        }
        r
    }

    /// The transport buttons: PLAY, RESET, NEXT, TRIGGER.
    fn live_changed(&mut self, was: Live) {
        let l = self.live;
        if l.play != was.play {
            self.transport.set_playing(l.play);
        }
        if (l.reset >= 0.5) != (was.reset >= 0.5) {
            self.update_reset();
        }
        if l.next >= 0.5 && was.next < 0.5 && self.transport.next_step() {
            self.step_trigger();
        }
        if (l.trigger >= 0.5) != (was.trigger >= 0.5) {
            self.update_trigger();
        }
    }

    fn update_reset(&mut self) {
        let high = self.live.reset >= 0.5 || self.reset_in.is_high();
        self.transport.set_reset(high);
    }

    /// TRIGGER's level from the button and the input: EG on, a rising level triggers;
    /// EG off, it holds the gate; EG Held, nothing.
    fn update_trigger(&mut self) {
        let high = self.live.trigger >= 0.5 || self.trigger_in.is_high();
        let rose = high && !self.trigger_high;
        self.trigger_high = high;
        match self.sw.eg {
            EgMode::On if rose => {
                self.env.trigger();
                self.transport.fire_trigger_out();
            }
            EgMode::Off if rose => self.transport.fire_trigger_out(),
            _ => {}
        }
        self.update_gate();
    }

    /// The EGs' gate: a key, or TRIGGER held with EG off.
    fn update_gate(&mut self) {
        let g = self.key_gate || (self.sw.eg == EgMode::Off && self.trigger_high);
        if g != self.eg_gate {
            self.eg_gate = g;
            self.env.gate(g);
        }
    }

    /// A sequencer step reaching the EGs: with EG on, both EGs and TRIGGER out.
    fn step_trigger(&mut self) {
        if self.sw.eg == EgMode::On {
            self.env.trigger();
            self.transport.fire_trigger_out();
        }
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
                // Running: the note transposes the sequence and gates nothing (1.1.0).
                if !legato && !self.transport.playing() {
                    self.key_gate = true;
                    self.update_gate();
                }
            }
            MonoEvent::Release => {
                self.key_gate = false;
                self.update_gate();
            }
        }
    }

    /// Channel messages (channel nibble ignored: the host filters): the CC table of
    /// SPEC §4, CC 120 and 123 (all sound / notes off).
    pub fn midi_message(&mut self, status: u8, d1: u8, d2: u8) {
        self.midi_flash();
        if status & 0xF0 != 0xB0 {
            return;
        }
        let v = d2 & 0x7F;
        for i in 0..2 {
            if let Some(x) = self.cc_freq[i].control(d1, v) {
                self.cc_freq_v[i] = cc_freq_v(x);
            }
        }
        const EG_IDS: [&str; 4] = ["vcf_attack", "vcf_decay", "vca_attack", "vca_decay"];
        for (k, id) in EG_IDS.iter().enumerate() {
            if self.cc_eg[k].control(d1, v).is_some() {
                let knob = 10.0 * self.cc_eg[k].unit();
                self.set(id, knob);
            }
        }
        match d1 {
            103..=106 => {
                const SUB_IDS: [&str; 4] = [
                    "vco1_sub1_freq",
                    "vco1_sub2_freq",
                    "vco2_sub1_freq",
                    "vco2_sub2_freq",
                ];
                self.set(SUB_IDS[usize::from(d1 - 103)], f32::from(v / 8));
            }
            113 => self.merge = if v >= 64 { Merge::Xor } else { Merge::Or },
            91 => self.notes.set_priority(cc_priority(v)),
            120 | 123 => {
                let ev = self.notes.clear();
                self.play(ev);
            }
            _ => {}
        }
    }

    /// MIDI real-time bytes: clock ticks drive the transport while they come (C3.1).
    /// The MIDI light lights for a moment on MIDI-only data, CCs and real-time bytes
    /// [CM p.36] (notes also come from computer keys, D-125).
    fn midi_flash(&mut self) {
        self.midi_led = (MIDI_LED_S * self.fs) as u32;
    }

    pub fn midi_realtime(&mut self, status: u8) {
        self.midi_flash();
        let e = self.transport.midi_realtime(status);
        if !self.midi_transport {
            return;
        }
        match e {
            ClockEvent::Start => {
                self.transport.midi_start();
                self.live.play = true;
            }
            ClockEvent::Continue => {
                self.transport.midi_continue();
                self.live.play = true;
            }
            ClockEvent::Stop => {
                self.transport.set_playing(false);
                self.live.play = false;
            }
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
        let goal = self.targets.arr();
        for (s, g) in self.smooth.iter_mut().zip(goal) {
            *s += (g - *s) * self.smooth_a;
        }
        let t = Targets::from_arr(self.smooth);
        let sw = self.sw;
        // The voice's jacks (C4.1), read at the oversampled rate so audio patches work.
        // VCO 2's input is normalled to VCO 1's; both clamp to ±5 V (SPEC §3).
        let vco1_in = self.bay.read(jack::IN_VCO[0], &self.outs, 0.0);
        let vco2_in = self.bay.read(jack::IN_VCO[1], &self.outs, vco1_in);
        let cv = crate::pitch::cv_inputs(Some(vco1_in), Some(vco2_in));
        let mut src = [0.0f32; 6];
        for i in 0..2 {
            let a = sw.assign[i];
            let seq = self.seq_v[i];
            let sub_v = self.bay.read(jack::IN_SUB[i], &self.outs, 0.0);
            let pwm = self.patched(jack::IN_PWM[i]);
            let hz = Pitch {
                knob_v: t.freq_v[i] + self.cc_freq_v[i],
                step_v: if a[0] { seq } else { 0.0 },
                transpose_v: self.note_v,
                fine_cents: self.fine_cents,
                cv_v: cv[i],
            }
            .hz(sw.quantize);
            let div = [
                sub_div(sw.sub_index[i][0], sub_v + if a[1] { seq } else { 0.0 }),
                sub_div(sw.sub_index[i][1], sub_v + if a[2] { seq } else { 0.0 }),
            ];
            self.last_hz[i] = hz;
            self.last_div[i] = div;
            let o = self.osc[i].step(hz, sw.wave[i], pwm, div);
            src[3 * i] = o.vco;
            src[3 * i + 1] = o.sub1;
            src[3 * i + 2] = o.sub2;
            // The jacks keep their 10 Vpp range (C4.1a, D-122); the mix keeps the waves.
            let [j0, j1, j2] = jack::OUT_OSC[i];
            let lim = |v: f32| soft_limit(v, JACK_KNEE_V, JACK_LIMIT_V);
            self.outs[j0] = lim(o.vco);
            self.outs[j1] = lim(o.sub1);
            self.outs[j2] = lim(o.sub2);
        }
        let (vcf_eg, vca_eg) = self.env.process();
        self.eg_v = (vcf_eg, vca_eg);
        let cut_v = self.bay.read(jack::IN_CUTOFF, &self.outs, 0.0);
        let fc = cutoff_hz(libm::exp2f(t.cutoff_oct), vcf_eg, t.eg_oct, cut_v);
        self.last_fc = fc;
        let y = self.vcf.process(mix(src, t.levels), fc, t.res);
        let vca_v = self.bay.read(jack::IN_VCA, &self.outs, 0.0);
        let out = vca(y, vca_eg, vca_v, t.volume);
        self.outs[jack::OUT_VCA] = out;
        out
    }

    /// An input's volts when something is plugged in (a cable, a dummy plug or an
    /// outside value), else None: the input's normal applies.
    #[inline]
    fn patched(&self, inp: usize) -> Option<f32> {
        (self.bay.is_patched(inp) || self.bay.external(inp).is_some())
            .then(|| self.bay.read(inp, &self.outs, 0.0))
    }

    /// Renders `out.len()` mono frames (full scale 1.0).
    pub fn process(&mut self, out: &mut [f32]) {
        let mut buf = [0.0f32; 4];
        let mut o = [0.0f32; 1];
        let os = self.os;
        self.midi_led = self.midi_led.saturating_sub(out.len() as u32);
        for x in out.iter_mut() {
            self.control();
            for b in buf[..os].iter_mut() {
                *b = self.voice();
            }
            self.down.downsample(&buf[..os], &mut o);
            if let Some(lp) = self.hi_lp.as_mut() {
                o[0] = lp.process(o[0]);
            }
            self.dc += (o[0] - self.dc) * self.dc_a;
            *x = soft_limit((o[0] - self.dc) * OUT_PER_V, OUT_KNEE, 1.0);
            self.outs[jack::OUT_VCF_EG] = self.eg_v.0;
            self.outs[jack::OUT_VCA_EG] = self.eg_v.1;
        }
        self.transport.elapse(out.len() as u32);
    }

    /// One host sample of the transport and its jacks.
    fn control(&mut self) {
        let read = |e: &Self, k: usize| e.bay.read(k, &e.outs, 0.0);
        // PLAY input: a rising edge plays, a falling edge stops [CM p.33]; the button
        // still sets it either way between edges.
        if let Some(high) = self.play_in.edge(read(self, jack::IN_PLAY)) {
            self.live.play = high;
            self.transport.set_playing(high);
        }
        if self.reset_in.edge(read(self, jack::IN_RESET)).is_some() {
            self.update_reset();
        }
        if self.trigger_in.edge(read(self, jack::IN_TRIGGER)).is_some() {
            self.update_trigger();
        }
        let sw = self.sw;
        let mut div = [1u8; transport::GENERATORS];
        for (k, d) in div.iter_mut().enumerate() {
            let v = read(self, jack::IN_RHYTHM[k]);
            *d = sub_div(sw.rhythm_index[k], v) as u8;
        }
        let clock_in = self
            .bay
            .is_patched(jack::IN_CLOCK)
            .then(|| read(self, jack::IN_CLOCK));
        let c = Controls {
            tempo_hz: sw.tempo_hz,
            div,
            assigned: sw.assigned,
            merge: self.merge,
            clock_in,
        };
        let t = self.transport.tick(&c);
        if t.played[0] || t.played[1] {
            self.step_trigger();
        }
        let span = if self.seq_out_wide { 5.0 } else { sw.span_v };
        for i in 0..2 {
            let v = sw.steps_v[i][self.transport.step(i)];
            self.seq_v[i] = v;
            let out = v / sw.span_v * span;
            self.outs[jack::OUT_SEQ[i]] = if self.seq_out_unquantized {
                out
            } else {
                quantize(sw.quantize, out)
            };
            self.outs[jack::OUT_SEQ_CLK[i]] = pulse_v(self.transport.seq_clk_out(i));
        }
        self.outs[jack::OUT_CLOCK] = pulse_v(self.transport.clock_out());
        self.outs[jack::OUT_TRIGGER] = pulse_v(self.transport.trigger_out());
    }
}

/// A VCO frequency CC's volts: 8192 adds 0, 0 and 16383 add ∓2.5 (D-112 row 29).
pub fn cc_freq_v(x: u16) -> f32 {
    let d = f32::from(x) - 8192.0;
    CC_FREQ_OCT * if d < 0.0 { d / 8192.0 } else { d / 8191.0 }
}

/// CC 91: low, high or last note priority in three equal bands (D-119).
pub fn cc_priority(v: u8) -> Priority {
    match v {
        0..=42 => Priority::Low,
        43..=85 => Priority::High,
        _ => Priority::Last,
    }
}

fn priority_index(p: Priority) -> f32 {
    match p {
        Priority::Last => 0.0,
        Priority::Low => 1.0,
        Priority::High => 2.0,
    }
}

#[inline]
fn pulse_v(high: bool) -> f32 {
    if high { PULSE_V } else { 0.0 }
}

impl kit::Instrument for Engine {
    const ID: &'static str = "colander";
    const PATCH: &'static [kit::params::ControlInfo] = &params::PATCH_CONTROLS;
    const PATCH_VERSION: u32 = params::PATCH_VERSION;
    /// MIDI channel (0 omni, default 1) and fine tune (±50 cents, default 0; kept across
    /// power cycles on the original [CM p.40]). Transport, note priority and rhythm logic
    /// follow with C3.5.
    /// Rhythm logic (0 OR, default; 1 XOR; MIDI CC 113 sets it too [CM p.43]); note
    /// priority (0 last, default; 1 low; 2 high; CC 91 [CF]); MIDI transport (1 follow
    /// START/STOP/CONTINUE, default; 0 ignore [CM p.43]).
    const SETTINGS: &'static [&'static str] = &[
        "midi_channel",
        "fine_tune",
        "rhythm_logic",
        "note_priority",
        "midi_transport",
    ];
    /// Both EGs' volts, the key gate, each sequencer's step (0..3), the CLOCK out light.
    const INDICATORS: &'static [&'static str] = &[
        "vcf_eg_v",
        "vca_eg_v",
        "gate",
        "seq1_step",
        "seq2_step",
        "clock",
        "playing",
        "midi",
    ];
    const JACKS_IN: &'static [&'static str] = &jacks::INPUT_IDS;
    const JACKS_OUT: &'static [&'static str] = &jacks::OUTPUT_IDS;

    fn new(sample_rate: f32, seed: u64) -> Option<Self> {
        (8_000.0..=384_000.0)
            .contains(&sample_rate)
            .then(|| Engine::new(sample_rate, seed))
    }

    /// Patch controls, live controls, actions, then the hold functions (`HOLD_IDS`).
    fn param_count() -> usize {
        params::PATCH_CONTROLS.len()
            + params::LIVE_CONTROLS.len()
            + params::ACTION_IDS.len()
            + HOLD_IDS.len()
    }

    fn param_id(i: usize) -> Option<&'static str> {
        let (np, nl) = (params::PATCH_CONTROLS.len(), params::LIVE_CONTROLS.len());
        if i < np {
            Some(params::PATCH_CONTROLS[i].id)
        } else if i < np + nl {
            Some(params::LIVE_CONTROLS[i - np].id)
        } else if i < np + nl + params::ACTION_IDS.len() {
            params::ACTION_IDS.get(i - np - nl).copied()
        } else {
            HOLD_IDS
                .get(i - np - nl - params::ACTION_IDS.len())
                .copied()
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
        <Self as kit::Instrument>::param_id(i).map_or(f32::NAN, |id| self.get_value(id))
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

    fn midi_realtime(&mut self, status: u8) {
        Engine::midi_realtime(self, status);
    }

    fn jack_out(&self, k: usize) -> f32 {
        Engine::jack_out(self, k)
    }

    fn set_settings(&mut self, values: &[f32]) {
        let ok = |k: usize| values.get(k).copied().filter(|c| c.is_finite());
        if let Some(c) = ok(0) {
            self.midi_channel = libm::roundf(c.clamp(0.0, 16.0));
        }
        if let Some(c) = ok(1) {
            self.fine_cents = c.clamp(-FINE_TUNE_CENTS, FINE_TUNE_CENTS);
        }
        if let Some(c) = ok(2) {
            self.merge = if c >= 0.5 { Merge::Xor } else { Merge::Or };
        }
        if let Some(c) = ok(3) {
            self.notes.set_priority(match libm::roundf(c) as i32 {
                1 => Priority::Low,
                2 => Priority::High,
                _ => Priority::Last,
            });
        }
        if let Some(c) = ok(4) {
            self.midi_transport = c >= 0.5;
        }
    }

    fn setting(&self, k: usize) -> f32 {
        match k {
            0 => self.midi_channel,
            1 => self.fine_cents,
            2 => f32::from(u8::from(self.merge == Merge::Xor)),
            3 => priority_index(self.notes.priority()),
            4 => f32::from(u8::from(self.midi_transport)),
            _ => f32::NAN,
        }
    }

    fn setting_range(k: usize) -> Option<(f32, f32)> {
        match k {
            0 => Some((0.0, 16.0)),
            1 => Some((-FINE_TUNE_CENTS, FINE_TUNE_CENTS)),
            2 | 4 => Some((0.0, 1.0)),
            3 => Some((0.0, 2.0)),
            _ => None,
        }
    }

    fn setting_step(k: usize) -> Option<f32> {
        match k {
            0 | 2 | 3 | 4 => Some(1.0),
            _ => None,
        }
    }

    fn latency_s(&self) -> Option<f64> {
        Some(f64::from(self.down.down_latency()) / f64::from(self.fs))
    }

    fn set_cable(&mut self, inp: usize, out: Option<usize>) {
        if inp == jack::IN_MIDI {
            return; // takes no cable (J8)
        }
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
            3 => self.transport.step(0) as f32,
            4 => self.transport.step(1) as f32,
            5 => f32::from(u8::from(self.transport.clock_out())),
            6 => f32::from(u8::from(self.transport.playing())),
            7 => f32::from(u8::from(self.midi_led > 0)),
            _ => f32::NAN,
        }
    }

    fn process(&mut self, out: &mut [f32]) {
        Engine::process(self, out);
    }
}
