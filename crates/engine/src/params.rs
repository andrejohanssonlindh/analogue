//! Parameters of one patch, the global controls and the performance controls (P9.1), by
//! `spec/controls.json` id. Knobs are in panel units (0..10, master tune −5..5); stored
//! programmable knobs are quantised to their 121 codes (D-007) where the DSP takes codes.
//! The patch model (P9.2) is generated from controls.json and replaces the hand-written
//! id table here; tests/python/test_p9_engine.py checks this table covers every id.

/// Patch (programmable) parameters. Defaults are controls.json's.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Patch {
    pub pmod_filt_env: f32,
    pub pmod_osc_b: f32,
    pub pmod_freq_a: bool,
    pub pmod_pw_a: bool,
    pub pmod_filter: bool,
    pub lfo_freq: f32,
    pub lfo_saw: bool,
    pub lfo_tri: bool,
    pub lfo_square: bool,
    pub wmod_source_mix: f32,
    pub wmod_freq_a: bool,
    pub wmod_freq_b: bool,
    pub wmod_pw_a: bool,
    pub wmod_pw_b: bool,
    pub wmod_filter: bool,
    pub osc_a_freq: f32,
    pub osc_a_sync: bool,
    pub osc_a_saw: bool,
    pub osc_a_pulse: bool,
    pub osc_a_pw: f32,
    pub osc_b_freq: f32,
    pub osc_b_fine: f32,
    pub osc_b_saw: bool,
    pub osc_b_tri: bool,
    pub osc_b_pulse: bool,
    pub osc_b_pw: f32,
    pub osc_b_lo_freq: bool,
    pub osc_b_kbd: bool,
    pub mix_osc_a: f32,
    pub mix_osc_b: f32,
    pub mix_noise: f32,
    pub filter_cutoff: f32,
    pub filter_resonance: f32,
    pub filter_env_amount: f32,
    pub filter_kbd: bool,
    pub filter_attack: f32,
    pub filter_decay: f32,
    pub filter_sustain: f32,
    pub filter_release: f32,
    pub amp_attack: f32,
    pub amp_decay: f32,
    pub amp_sustain: f32,
    pub amp_release: f32,
    pub glide: f32,
    pub unison: bool,
    pub release: bool,
}

impl Default for Patch {
    fn default() -> Self {
        Self {
            pmod_filt_env: 0.0,
            pmod_osc_b: 0.0,
            pmod_freq_a: false,
            pmod_pw_a: false,
            pmod_filter: false,
            lfo_freq: 5.0,
            lfo_saw: false,
            lfo_tri: true,
            lfo_square: false,
            wmod_source_mix: 0.0,
            wmod_freq_a: false,
            wmod_freq_b: false,
            wmod_pw_a: false,
            wmod_pw_b: false,
            wmod_filter: false,
            osc_a_freq: 5.0,
            osc_a_sync: false,
            osc_a_saw: true,
            osc_a_pulse: false,
            osc_a_pw: 5.0,
            osc_b_freq: 5.0,
            osc_b_fine: 0.0,
            osc_b_saw: false,
            osc_b_tri: false,
            osc_b_pulse: false,
            osc_b_pw: 5.0,
            osc_b_lo_freq: false,
            osc_b_kbd: true,
            mix_osc_a: 10.0,
            mix_osc_b: 0.0,
            mix_noise: 0.0,
            filter_cutoff: 10.0,
            filter_resonance: 0.0,
            filter_env_amount: 0.0,
            filter_kbd: false,
            filter_attack: 0.0,
            filter_decay: 0.0,
            filter_sustain: 10.0,
            filter_release: 0.0,
            amp_attack: 0.0,
            amp_decay: 0.0,
            amp_sustain: 10.0,
            amp_release: 0.0,
            glide: 0.0,
            unison: false,
            release: false,
        }
    }
}

/// Global (not programmable) controls and performance controls.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Live {
    /// Semitones, −5..5 knob.
    pub master_tune: f32,
    pub volume: f32,
    pub a440: bool,
    /// −1..1.
    pub pitch_wheel: f32,
    /// 0..1.
    pub mod_wheel: f32,
    pub release_pedal: bool,
}

impl Default for Live {
    fn default() -> Self {
        Self {
            master_tune: 0.0,
            volume: 7.0,
            a440: false,
            pitch_wheel: 0.0,
            mod_wheel: 0.0,
            release_pedal: false,
        }
    }
}

/// Stored code (0..=120) of a 0..10 knob (D-007).
#[inline]
pub fn code(knob: f32) -> u8 {
    libm::roundf(knob.clamp(0.0, 10.0) * 12.0) as u8
}

/// Result of setting a value by id.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SetResult {
    Patch,
    Live,
    /// The `retune` action (handled by the engine).
    Retune,
    Unknown,
}

/// Set one value by controls.json id. Switches take any value > 0.5 as on. Values are
/// clamped to the control's panel range. Not for the audio thread's inner loop (string
/// matching), but it does not allocate.
pub fn set(patch: &mut Patch, live: &mut Live, id: &str, v: f32) -> SetResult {
    let k = v.clamp(0.0, 10.0);
    let b = v > 0.5;
    macro_rules! p {
        ($f:ident, $x:expr) => {{
            patch.$f = $x;
            SetResult::Patch
        }};
    }
    match id {
        "pmod_filt_env" => p!(pmod_filt_env, k),
        "pmod_osc_b" => p!(pmod_osc_b, k),
        "pmod_freq_a" => p!(pmod_freq_a, b),
        "pmod_pw_a" => p!(pmod_pw_a, b),
        "pmod_filter" => p!(pmod_filter, b),
        "lfo_freq" => p!(lfo_freq, k),
        "lfo_saw" => p!(lfo_saw, b),
        "lfo_tri" => p!(lfo_tri, b),
        "lfo_square" => p!(lfo_square, b),
        "wmod_source_mix" => p!(wmod_source_mix, k),
        "wmod_freq_a" => p!(wmod_freq_a, b),
        "wmod_freq_b" => p!(wmod_freq_b, b),
        "wmod_pw_a" => p!(wmod_pw_a, b),
        "wmod_pw_b" => p!(wmod_pw_b, b),
        "wmod_filter" => p!(wmod_filter, b),
        "osc_a_freq" => p!(osc_a_freq, k),
        "osc_a_sync" => p!(osc_a_sync, b),
        "osc_a_saw" => p!(osc_a_saw, b),
        "osc_a_pulse" => p!(osc_a_pulse, b),
        "osc_a_pw" => p!(osc_a_pw, k),
        "osc_b_freq" => p!(osc_b_freq, k),
        "osc_b_fine" => p!(osc_b_fine, k),
        "osc_b_saw" => p!(osc_b_saw, b),
        "osc_b_tri" => p!(osc_b_tri, b),
        "osc_b_pulse" => p!(osc_b_pulse, b),
        "osc_b_pw" => p!(osc_b_pw, k),
        "osc_b_lo_freq" => p!(osc_b_lo_freq, b),
        "osc_b_kbd" => p!(osc_b_kbd, b),
        "mix_osc_a" => p!(mix_osc_a, k),
        "mix_osc_b" => p!(mix_osc_b, k),
        "mix_noise" => p!(mix_noise, k),
        "filter_cutoff" => p!(filter_cutoff, k),
        "filter_resonance" => p!(filter_resonance, k),
        "filter_env_amount" => p!(filter_env_amount, k),
        "filter_kbd" => p!(filter_kbd, b),
        "filter_attack" => p!(filter_attack, k),
        "filter_decay" => p!(filter_decay, k),
        "filter_sustain" => p!(filter_sustain, k),
        "filter_release" => p!(filter_release, k),
        "amp_attack" => p!(amp_attack, k),
        "amp_decay" => p!(amp_decay, k),
        "amp_sustain" => p!(amp_sustain, k),
        "amp_release" => p!(amp_release, k),
        "glide" => p!(glide, k),
        "unison" => p!(unison, b),
        "release" => p!(release, b),
        "master_tune" => {
            live.master_tune = v.clamp(-5.0, 5.0);
            SetResult::Live
        }
        "volume" => {
            live.volume = k;
            SetResult::Live
        }
        "a440" => {
            live.a440 = b;
            SetResult::Live
        }
        "pitch_wheel" => {
            live.pitch_wheel = v.clamp(-1.0, 1.0);
            SetResult::Live
        }
        "mod_wheel" => {
            live.mod_wheel = v.clamp(0.0, 1.0);
            SetResult::Live
        }
        "release_pedal" => {
            live.release_pedal = b;
            SetResult::Live
        }
        "retune" => SetResult::Retune,
        _ => SetResult::Unknown,
    }
}
