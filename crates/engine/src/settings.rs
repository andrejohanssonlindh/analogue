//! Global settings (P9.3, PLAN §5 Phase 9, D-041): not part of a patch, not on the rev3
//! panel. Applied with `Engine::set_settings`.

use dsp::oversample::Factor;

/// Filter oversampling quality.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Quality {
    /// 2x: the low-CPU mode and the automatic overload fallback (D-028, P13.4).
    Standard,
    /// 4x: meets the filter thresholds (D-029). Default.
    High,
}

impl Quality {
    pub fn factor(self) -> Factor {
        match self {
            Quality::Standard => Factor::X2,
            Quality::High => Factor::X4,
        }
    }
}

/// Lowest and highest tuning reference (A4), Hz: about ±1 semitone around 440.
pub const A4_MIN_HZ: f32 = 415.0;
pub const A4_MAX_HZ: f32 = 466.0;
/// Highest slop (2 = worn instrument, PLAN §7).
pub const SLOP_MAX: f32 = 2.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Settings {
    /// Analog imperfection scale: 0 = ideal, 1 = typical rev3, 2 = worn.
    pub slop: f32,
    /// "rev3 stepped" knobs: programmable knobs snap to their stored codes (D-007). Off:
    /// smooth (PLAN §7: the default is smooth). OSC FREQ is semitone-stepped either way.
    pub stepped: bool,
    pub quality: Quality,
    /// Voice count, 1..=10 (5 = the instrument).
    pub voices: usize,
    /// Tuning reference: the frequency of A4 after TUNE, Hz (440 = the instrument).
    pub a4_hz: f32,
    /// MIDI channel 1..=16, or 0 for all channels (omni).
    pub midi_channel: u8,
    /// Key velocity scales the voice level (rev3 has none [S2 2-15]; off by default).
    pub velocity: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            slop: 1.0,
            stepped: false,
            quality: Quality::High,
            voices: crate::DEFAULT_VOICES,
            a4_hz: 440.0,
            midi_channel: 0,
            velocity: false,
        }
    }
}

impl Settings {
    /// The same settings with every value in its range.
    pub fn clamped(mut self) -> Self {
        self.slop = if self.slop.is_finite() {
            self.slop.clamp(0.0, SLOP_MAX)
        } else {
            1.0
        };
        self.voices = self.voices.clamp(1, crate::alloc::MAX_VOICES);
        self.a4_hz = if self.a4_hz.is_finite() {
            self.a4_hz.clamp(A4_MIN_HZ, A4_MAX_HZ)
        } else {
            440.0
        };
        self.midi_channel = self.midi_channel.min(16);
        self
    }

    /// Whether a MIDI message on channel `ch` (1..=16) is for this instrument.
    pub fn accepts_channel(&self, ch: u8) -> bool {
        self.midi_channel == 0 || self.midi_channel == ch
    }

    /// Pitch offset of the tuning reference, volts (1 V/octave).
    pub fn tuning_v(&self) -> f32 {
        libm::log2f(self.a4_hz / 440.0)
    }

    /// Voice level for a key velocity (D-041): v / 127 with velocity on, else 1.
    pub fn velocity_gain(&self, velocity: u8) -> f32 {
        if self.velocity {
            f32::from(velocity.min(127)) / 127.0
        } else {
            1.0
        }
    }
}
