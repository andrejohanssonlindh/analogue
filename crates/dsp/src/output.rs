//! Output stage (P7.3) [SD430; SPEC §5.5; D-033]: voice summer, VOLUME VCA, AC coupling,
//! level calibration and an optional hiss floor.
//!
//! Circuit (SD430):
//! - voice summer: each voice through 39 kΩ (R4565–R4569) into buffer U480: equal weights;
//! - VOLUME VCA U479 (3280, Id active through R4561 68 kΩ, inputs 15 kΩ): Iabc from the
//!   VOLUME CV (VOLUME pot fed by +5 V, or AMPLIFIER CV IN) through Q411 (2N4250) with
//!   4.7 kΩ on each side, the same converter as the final VCA (D-031), so the gain is
//!   linear in the CV above V_EB;
//! - output: OTA current into R4562 20 kΩ, C4189 2.2 µF non-polar into R4543 100 kΩ, so a
//!   one-pole high-pass at 1 / (2π · 120 kΩ · 2.2 µF) = 0.603 Hz; NE5534 follower U481,
//!   560 Ω series to the jack.
//!
//! Calibration (D-033): every voice is bounded by its final VCA (|v| ≤ HEADROOM_VU), so the
//! largest possible output, five voices at that bound in phase at VOLUME 10, is set to
//! −1 dBFS. The VOLUME VCA's own limit and the pot taper are not modelled (UNVERIFIED).

use crate::rng::WhiteNoise;
use crate::vca::{HEADROOM_VU, env_gain};

/// Output coupling high-pass corner, Hz: C4189 with R4562 + R4543.
pub const AC_HP_HZ: f32 = 1.0 / (2.0 * core::f32::consts::PI * 120.0e3 * 2.2e-6);
/// Reference voice count for the calibration (the instrument's five voices).
pub const CAL_VOICES: f32 = 5.0;
/// Largest possible output (five voices at the VCA bound, in phase, VOLUME 10), dBFS.
pub const CAL_MAX_DBFS: f32 = -1.0;
/// Hiss floor when enabled, dBFS RMS (UNVERIFIED placeholder, D-033).
pub const HISS_DBFS: f32 = -90.0;

/// Digital gain from the voice sum (voice units) to full scale.
#[inline]
pub fn output_gain() -> f32 {
    libm::powf(10.0, CAL_MAX_DBFS / 20.0) / (CAL_VOICES * HEADROOM_VU)
}

/// VOLUME knob (0..10, CV 0..5 V) to gain 0..1.
#[inline]
pub fn volume_gain(knob: f32) -> f32 {
    env_gain(knob.clamp(0.0, 10.0) / 10.0)
}

#[derive(Clone, Debug)]
pub struct OutputStage {
    // f64: at 0.6 Hz the f32 update 2·(x − s)·g falls below half an ulp of s while s is
    // still about 1e-3 short of x, so the state stalls and leaves a standing DC offset
    // (P7.3a).
    g: f64,
    s: f64,
    gain: f32,
    sample_rate: f32,
    hiss: Option<WhiteNoise>,
    hiss_amp: f32,
}

impl OutputStage {
    pub fn new(sample_rate: f32) -> Self {
        let g = libm::tan(core::f64::consts::PI * f64::from(AC_HP_HZ) / f64::from(sample_rate));
        Self {
            g: g / (1.0 + g),
            s: 0.0,
            gain: output_gain(),
            sample_rate,
            hiss: None,
            hiss_amp: 0.0,
        }
    }

    /// Optional hiss floor (seeded); off by default.
    pub fn set_hiss(&mut self, seed: Option<u64>) {
        self.hiss = seed.map(WhiteNoise::new);
        // Uniform [-1, 1) has RMS 1/sqrt(3). HISS_DBFS is the RMS at 48 kHz; the scale
        // keeps the power spectral density (so the in-band level) the same at any rate.
        self.hiss_amp = 1.732_050_8
            * libm::powf(10.0, HISS_DBFS / 20.0)
            * libm::sqrtf(self.sample_rate / 48_000.0);
    }

    pub fn reset(&mut self) {
        self.s = 0.0;
    }

    /// Sum of the voice outputs (voice units) and the VOLUME knob to one output sample
    /// (full scale 1.0).
    #[inline]
    pub fn process(&mut self, voice_sum: f32, volume_knob: f32) -> f32 {
        let x = f64::from(voice_sum * volume_gain(volume_knob) * self.gain);
        // TPT one-pole: high-pass = input − low-pass.
        let v = (x - self.s) * self.g;
        let lp = v + self.s;
        self.s = lp + v;
        let y = (x - lp) as f32;
        match &mut self.hiss {
            Some(n) => y + self.hiss_amp * n.uniform(),
            None => y,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FS: f32 = 48_000.0;

    #[test]
    fn coupling_corner_from_component_values() {
        assert!((AC_HP_HZ - 0.6029).abs() < 1e-3, "{AC_HP_HZ}");
    }

    /// DC test: a DC offset on the voice sum (e.g. a mis-trimmed BALANCE) leaves the
    /// output as a decaying transient, not a standing offset, at every rate and level
    /// (P7.3a/b: the f32 state used to stall at about 1e-3 of the step).
    #[test]
    fn dc_is_blocked() {
        for fs in [44_100.0f32, 48_000.0, 96_000.0] {
            for amp in [0.1f32, 1.0, 3.0, 4.7, 7.0] {
                let mut o = OutputStage::new(fs);
                let (mut y3, mut y10) = (0.0f32, 0.0f32);
                for n in 0..(10.0 * fs) as usize {
                    let y = o.process(amp, 10.0);
                    if n + 1 == (3.0 * fs) as usize {
                        y3 = y;
                    }
                    y10 = y;
                }
                let step = amp * output_gain();
                assert!(y10.abs() < 1e-6 * step, "{fs} {amp} {y10}");
                assert!(y10.abs() < y3.abs(), "{fs} {amp} {y3} {y10}");
            }
        }
        // Corner: a 0.603 Hz sine comes out 3 dB down (steady state).
        let mut o = OutputStage::new(FS);
        let w = 2.0 * core::f32::consts::PI * AC_HP_HZ / FS;
        let mut peak: f32 = 0.0;
        for n in 0..(40.0 * FS) as usize {
            let y = o.process(libm::sinf(w * n as f32), 10.0);
            if n > (30.0 * FS) as usize {
                peak = peak.max(y.abs());
            }
        }
        let db = 20.0 * (peak / output_gain()).log10();
        assert!((db + 3.01).abs() < 0.05, "{db}");
    }

    /// Level test: five voices at the VCA bound, in phase, VOLUME 10 → −1 dBFS peak
    /// (1 kHz, after the coupling settles); one nominal voice (peak 1) about −17.8 dBFS.
    #[test]
    fn level_calibration() {
        let mut o = OutputStage::new(FS);
        let w = 2.0 * core::f32::consts::PI * 1000.0 / FS;
        let mut peak: f32 = 0.0;
        for n in 0..(2.0 * FS) as usize {
            let y = o.process(5.0 * HEADROOM_VU * libm::sinf(w * n as f32), 10.0);
            if n > FS as usize {
                peak = peak.max(y.abs());
            }
        }
        let db = 20.0 * peak.log10();
        assert!((db - CAL_MAX_DBFS).abs() < 0.02, "{db}");
        let one = 20.0 * (output_gain() * volume_gain(10.0)).log10();
        assert!((one + 17.8).abs() < 0.1, "{one}");
        // VOLUME 0: closed (same converter dead zone as the final VCA).
        assert!(volume_gain(0.0) < 1e-6 && (volume_gain(10.0) - 1.0).abs() < 1e-6);
    }

    #[test]
    fn hiss_is_off_by_default_and_seeded() {
        let mut a = OutputStage::new(FS);
        assert_eq!(a.process(0.0, 10.0), 0.0);
        let (mut b, mut c) = (OutputStage::new(FS), OutputStage::new(FS));
        b.set_hiss(Some(3));
        c.set_hiss(Some(3));
        let mut sq = 0.0f64;
        for _ in 0..48_000 {
            let (x, y) = (b.process(0.0, 0.0), c.process(0.0, 0.0));
            assert_eq!(x, y);
            sq += f64::from(x) * f64::from(x);
        }
        let db = 10.0 * (sq / 48_000.0).log10();
        assert!((db - f64::from(HISS_DBFS)).abs() < 0.2, "{db}");
        // Same PSD at 96 kHz: per-sample RMS 3 dB higher, in-band level unchanged.
        let mut d = OutputStage::new(96_000.0);
        d.set_hiss(Some(3));
        let sq: f64 = (0..96_000)
            .map(|_| f64::from(d.process(0.0, 0.0)).powi(2))
            .sum();
        let db96 = 10.0 * (sq / 96_000.0).log10();
        assert!((db96 - db - 3.01).abs() < 0.1, "{db96} {db}");
    }
}
