//! Modulation routing and performance (S2.5, SPEC §1.2, §1.6, §1.9, §1.10, D-083 rows
//! 4, 5, 14, 19, 20).
//!
//! - VCO MOD: the source is the EG (or the VCO MOD jack, which replaces it, at the up
//!   position) or the selected LFO wave. AMOUNT has a squared taper; at full the source
//!   moves the pitch 1 oct per volt, or the pulse duty ±50 % per 5 V (0.1 per volt).
//! - VCF MOD: EG or LFO; AMOUNT linear, full = 1 oct per volt of the source; POLARITY −
//!   inverts it.
//! - Glide: an RC lag on the KB CV with time constant τ: knob exponential 1 ms–3 s,
//!   fully left = off (the CV jumps).
//! - Accent: a 0..1 pulse over the step's gate through a 2 ms one-pole; it adds 1 V to
//!   the cutoff (one octave) and multiplies the VCA gain by up to 1.4 (+2.9 dB).

/// Pulse duty per volt of source at full VCO MOD AMOUNT (row 5).
pub const PW_PER_V: f32 = 0.1;
pub const GLIDE_MIN_S: f32 = 0.001;
pub const GLIDE_MAX_S: f32 = 3.0;
pub const ACCENT_CUTOFF_V: f32 = 1.0;
pub const ACCENT_GAIN: f32 = 1.4;
pub const ACCENT_SMOOTH_S: f32 = 0.002;

/// VCO MOD AMOUNT (0..10) as a depth (0..1, squared taper).
#[inline]
pub fn vco_mod_depth(knob: f32) -> f32 {
    let t = (knob / 10.0).clamp(0.0, 1.0);
    t * t
}

/// What VCO MOD adds: (pitch volts, duty) for `src_v` at `knob`, to PW or to frequency.
#[inline]
pub fn vco_mod(src_v: f32, knob: f32, to_pw: bool) -> (f32, f32) {
    let m = src_v * vco_mod_depth(knob);
    if to_pw { (0.0, m * PW_PER_V) } else { (m, 0.0) }
}

/// What VCF MOD adds to the cutoff, volts (1 V = 1 octave).
#[inline]
pub fn vcf_mod(src_v: f32, knob: f32, invert: bool) -> f32 {
    let m = src_v * (knob / 10.0).clamp(0.0, 1.0);
    if invert { -m } else { m }
}

/// Glide time constant for the knob (0..10), seconds; None = off.
#[inline]
pub fn glide_s(knob: f32) -> Option<f32> {
    (knob > 0.0).then(|| GLIDE_MIN_S * libm::powf(GLIDE_MAX_S / GLIDE_MIN_S, knob.min(10.0) / 10.0))
}

/// An RC lag on the KB CV (glide), or a straight pass when off.
#[derive(Clone, Copy, Debug)]
pub struct Glide {
    rate: f32,
    v: f32,
    pole: Option<f32>,
}

impl Glide {
    pub fn new(rate: f32) -> Self {
        Self {
            rate,
            v: 0.0,
            pole: None,
        }
    }

    pub fn set(&mut self, knob: f32) {
        self.pole = glide_s(knob).map(|tau| libm::expf(-1.0 / (tau * self.rate)));
    }

    /// Jump to `v` at once (the first note, or a step without its glide flag).
    pub fn jump(&mut self, v: f32) {
        self.v = v;
    }

    #[inline]
    pub fn step(&mut self, target: f32) -> f32 {
        self.v = match self.pole {
            Some(p) => target + (self.v - target) * p,
            None => target,
        };
        self.v
    }
}

/// The accent pulse, smoothed.
#[derive(Clone, Copy, Debug)]
pub struct Accent {
    pole: f32,
    a: f32,
}

impl Accent {
    pub fn new(rate: f32) -> Self {
        Self {
            pole: libm::expf(-1.0 / (ACCENT_SMOOTH_S * rate)),
            a: 0.0,
        }
    }

    /// One sample with the accent `on` (the accented step's gate); returns 0..1.
    #[inline]
    pub fn step(&mut self, on: bool) -> f32 {
        let t = if on { 1.0 } else { 0.0 };
        self.a = t + (self.a - t) * self.pole;
        self.a
    }

    /// Cutoff volts and VCA gain factor for the accent level `a`.
    #[inline]
    pub fn amounts(a: f32) -> (f32, f32) {
        (ACCENT_CUTOFF_V * a, 1.0 + (ACCENT_GAIN - 1.0) * a)
    }
}
