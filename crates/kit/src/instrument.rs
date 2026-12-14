//! The interface between an instrument's engine and everything around it (WASM exports,
//! web host, render tools). An engine owns all its memory after `new`; `process` must not
//! allocate, lock, log or do I/O (CLAUDE.md).
//!
//! Controls are addressed by index, in the order of the instrument's generated control
//! table: programmable controls first (`PATCH_COUNT` of them, stored in programs), then
//! live controls (global, performance, extended), then actions (buttons such as retune).
//! Ids are the instrument's `controls.json` ids.

use crate::params::{ControlInfo, DataBlock};

pub trait Instrument: Sized {
    /// Short id: the patch format is `<ID>-patch` (tools/instruments.py).
    const ID: &'static str;
    /// Programmable controls in patch order (the generated `params::PATCH_CONTROLS`).
    const PATCH: &'static [ControlInfo];
    /// Patch file format version (the generated `params::PATCH_VERSION`).
    const PATCH_VERSION: u32;
    /// Controls stored in a program (the first `PATCH_COUNT` indices).
    const PATCH_COUNT: usize = Self::PATCH.len();
    /// Default power-on warm-up for offline renders, seconds (render `--settle-s`).
    const SETTLE_S: f64 = 0.0;
    /// Seed of offline renders when none is given (render `--seed`).
    const DEFAULT_SEED: u64 = 0;
    /// Global settings in index order (e.g. "voices", "slop"): the host sends them as
    /// one array of numbers, see [`Instrument::set_settings`].
    const SETTINGS: &'static [&'static str];
    /// Read-only states the page shows (e.g. "step", "running"), in index order; see
    /// [`Instrument::indicator`]. Default: none.
    const INDICATORS: &'static [&'static str] = &[];
    /// Patch bay jacks (controls.json `jacks` ids, inputs and outputs in order). Default:
    /// none. Cables are part of a patch (format version 2, D-070) but not of
    /// `load_patch`'s values: hosts set them with [`Instrument::set_cable`].
    const JACKS_IN: &'static [&'static str] = &[];
    const JACKS_OUT: &'static [&'static str] = &[];
    /// Audio inputs (ABI 10, DK0.1): 0 for an instrument, 2 for an engine that takes
    /// stereo audio in (a pedal), or 2 × ports for one with several stereo inputs (DK7.1,
    /// at most [`MAX_PORTS`](crate::instrument_wasm::MAX_PORTS) ports). Hosts that patch
    /// audio between engines (the desk) fill them; elsewhere they are silent.
    const AUDIO_IN: usize = 0;
    /// Audio outputs: 1 (mono; hosts play it on both sides) or 2 (stereo).
    const AUDIO_OUT: usize = 1;

    /// Build the engine at `sample_rate` with every random element from `seed`. `None`
    /// for a rate the engine does not support.
    fn new(sample_rate: f32, seed: u64) -> Option<Self>;
    /// Build with global settings applied from the start (offline renders). The default
    /// builds, then applies them; an engine whose construction depends on a setting
    /// (e.g. random start values drawn only when slop > 0) overrides it.
    fn with_settings(sample_rate: f32, seed: u64, settings: &[f32]) -> Option<Self> {
        let mut e = Self::new(sample_rate, seed)?;
        e.set_settings(settings);
        Some(e)
    }
    /// Number of controls (patch + live + actions).
    fn param_count() -> usize;
    /// Id of control `i`, `None` past the end.
    fn param_id(i: usize) -> Option<&'static str>;
    /// True for an action control (a button: setting it runs it).
    fn is_action(i: usize) -> bool;
    /// Index of a control id.
    fn index_of(id: &str) -> Option<usize> {
        (0..Self::param_count()).find(|&i| Self::param_id(i) == Some(id))
    }
    /// Power-on warm-up: run for `seconds` with the output discarded.
    fn settle(&mut self, seconds: f64);
    /// Set control `i` (an action runs; its value is ignored). `value` is finite.
    /// Returns false for an unknown index.
    fn set(&mut self, i: usize, value: f32) -> bool;
    /// Current (target) value of control `i`; NaN for an action or unknown index.
    fn get(&self, i: usize) -> f32;
    /// Program change: `values` holds `PATCH_COUNT` finite values in patch order, applied
    /// without smoothing at their stored resolution.
    fn load_patch(&mut self, values: &[f32]);
    fn note_on(&mut self, note: u8, velocity: u8);
    fn note_off(&mut self, note: u8);
    /// A MIDI system real-time message: 0xF8 clock, 0xFA start, 0xFB continue, 0xFC stop
    /// (others ignored). Default: ignored.
    fn midi_realtime(&mut self, _status: u8) {}
    /// A MIDI channel message other than notes (0xA0 poly pressure, 0xB0 control change,
    /// 0xC0 program change, 0xD0 channel pressure, 0xE0 pitch bend; the channel nibble is
    /// 0, the host has filtered the channel) or 0xF2 song position (`d1` LSB, `d2` MSB).
    /// Data bytes are 0..127; unused ones are 0. Default: ignored (J4, ABI 8).
    fn midi_message(&mut self, _status: u8, _d1: u8, _d2: u8) {}
    /// The host's transport at the start of the next block (DK0.3, ABI 10): tempo, beat
    /// position and running state, the same for every engine of a host. Hosts without a
    /// transport never call it. Default: ignored.
    fn transport(&mut self, _t: &crate::transport::Transport) {}

    /// Data blocks saved with a patch (format v3, J5): sequencer memory, engine state.
    /// The generated `params::DATA`; empty for an instrument without any.
    const DATA: &'static [DataBlock] = &[];
    /// Length of data block `k` (0 for an unknown block).
    fn data_len(k: usize) -> usize {
        Self::DATA.get(k).map_or(0, |b| b.len)
    }
    /// Copy data block `k` into `out` (`data_len(k)` values). Default: the block's default.
    fn data(&self, k: usize, out: &mut [f32]) {
        if let Some(b) = Self::DATA.get(k) {
            out.iter_mut().take(b.len).for_each(|v| *v = b.default);
        }
    }
    /// Replace data block `k` with `values` (`data_len(k)` finite values inside the
    /// block's range; callers check). Default: ignored.
    fn set_data(&mut self, _k: usize, _values: &[f32]) {}

    /// Sample slots (DK4.2, ABI 11): stereo audio from the page's sample library (a
    /// sampler's sample) or for it (a recorder's take). Never part of a patch: the page
    /// keeps samples in its library and saves their ids.
    const SAMPLES: &'static [&'static str] = &[];
    /// Room for `frames` frames in slot `k`: its left and right buffers, the engine's own
    /// storage made in `new()`, for the host to write a sample into (nothing allocates, and
    /// the slot may be playing: the host calls this between blocks). `None` for an unknown
    /// slot or a sample longer than the slot holds.
    fn sample_room(&mut self, _k: usize, _frames: usize) -> Option<[&mut [f32]; 2]> {
        None
    }
    /// Slot `k` now holds `frames` frames (written through `sample_room`, all finite),
    /// recorded at `rate` Hz.
    fn sample_loaded(&mut self, _k: usize, _frames: usize, _rate: f32) {}
    /// Slot `k` as it stands, and its rate; `None` when empty.
    fn sample(&self, _k: usize) -> Option<([&[f32]; 2], f32)> {
        None
    }
    /// Patch output `out` into input `inp`, or remove the cable at `inp` (`None`).
    /// `out == JACKS_OUT.len()` is a dummy plug (kit::patchbay, S4.3).
    /// Indices out of range are ignored.
    fn set_cable(&mut self, _inp: usize, _out: Option<usize>) {}
    /// The output patched into input `inp`.
    /// Output jack `k`'s value now, volts (R2a: read by a host that patches between
    /// instruments). NaN for a jack that does not exist. Default: NaN.
    fn jack_out(&self, _k: usize) -> f32 {
        f32::NAN
    }
    /// Drive input jack `inp` from outside (`Some(volts)`, e.g. another instrument's output
    /// held for a block): it reads as patched with that value. `None` stops. Default: ignored.
    fn set_jack_external(&mut self, _inp: usize, _v: Option<f32>) {}
    fn cable(&self, _inp: usize) -> Option<usize> {
        None
    }
    /// Indicator `k` now (`INDICATORS` order); NaN past the end.
    fn indicator(&self, _k: usize) -> f32 {
        f32::NAN
    }
    /// Global settings, `SETTINGS.len()` values in `SETTINGS` order; clamped by the engine.
    fn set_settings(&mut self, values: &[f32]);
    /// Setting `k` after clamping; NaN past the end.
    fn setting(&self, k: usize) -> f32;
    /// Accepted range of setting `k` (tools reject values outside it); `None` if any
    /// finite value is accepted.
    fn setting_range(_k: usize) -> Option<(f32, f32)> {
        None
    }
    /// Step of setting `k` inside its range, counted from the range's low end: `Some(1.0)`
    /// for a count or on/off, `Some(2.0)` for a choice of 2 or 4; `None` if continuous.
    fn setting_step(_k: usize) -> Option<f32> {
        None
    }
    /// Whether `x` (in range and on the steps) is one of setting `k`'s values, for a
    /// setting whose values are a list with gaps (tools reject the others); default all.
    fn setting_ok(_k: usize, _x: f32) -> bool {
        true
    }
    /// Delay from an event to its effect at the output (oversampling filters), seconds;
    /// `None` if the engine does not state it. Measurement tools align to it.
    fn latency_s(&self) -> Option<f64> {
        None
    }
    /// Render mono frames into `out`.
    fn process(&mut self, out: &mut [f32]);
    /// Render with audio in and out (ABI 10): `inp` holds the left and right input
    /// (`AUDIO_IN` = 2; empty slices when 0), `out` the left (or mono) and right output
    /// (the right one is used only when `AUDIO_OUT` = 2). Every non-empty slice has the
    /// same length. Default: [`Instrument::process`] into the left output, so an
    /// instrument without audio in renders exactly as before.
    fn process_audio(&mut self, inp: [&[f32]; 2], out: [&mut [f32]; 2]) {
        let _ = inp;
        let [l, _] = out;
        self.process(l);
    }
    /// Render with every audio port (DK7.1): `inp` holds one left and right pair per port
    /// (`AUDIO_IN` / 2 of them; none when 0). Default: [`Instrument::process_audio`] with
    /// the first port, so an engine with one port or none renders exactly as before.
    fn process_ports(&mut self, inp: &[[&[f32]; 2]], out: [&mut [f32]; 2]) {
        let first = inp.first().copied().unwrap_or([&[], &[]]);
        self.process_audio(first, out);
    }
}
