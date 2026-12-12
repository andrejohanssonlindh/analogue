//! The interface between an instrument's engine and everything around it (WASM exports,
//! web host, render tools). An engine owns all its memory after `new`; `process` must not
//! allocate, lock, log or do I/O (CLAUDE.md).
//!
//! Controls are addressed by index, in the order of the instrument's generated control
//! table: programmable controls first (`PATCH_COUNT` of them, stored in programs), then
//! live controls (global, performance, extended), then actions (buttons such as retune).
//! Ids are the instrument's `controls.json` ids.

pub trait Instrument: Sized {
    /// Controls stored in a program (the first `PATCH_COUNT` indices).
    const PATCH_COUNT: usize;
    /// Global settings in index order (e.g. "voices", "slop"): the host sends them as
    /// one array of numbers, see [`Instrument::set_settings`].
    const SETTINGS: &'static [&'static str];

    /// Build the engine at `sample_rate` with every random element from `seed`. `None`
    /// for a rate the engine does not support.
    fn new(sample_rate: f32, seed: u64) -> Option<Self>;
    /// Number of controls (patch + live + actions).
    fn param_count() -> usize;
    /// Id of control `i`, `None` past the end.
    fn param_id(i: usize) -> Option<&'static str>;
    /// Power-on warm-up: run for `seconds` with the output discarded.
    fn settle(&mut self, seconds: f32);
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
    /// Global settings, `SETTINGS.len()` values in `SETTINGS` order; clamped by the engine.
    fn set_settings(&mut self, values: &[f32]);
    /// Setting `k` after clamping; NaN past the end.
    fn setting(&self, k: usize) -> f32;
    /// Render mono frames into `out`.
    fn process(&mut self, out: &mut [f32]);
}
