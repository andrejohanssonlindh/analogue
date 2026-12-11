//! LFO (P8.1) [SD354; SPEC §3.5; D-035].
//!
//! A CEM3340 (U376, 0.1 µF mylar) shared by all voices and free-running: keys do not
//! reset it [S2 2-8]. Rate: LFO FREQ 0..10 maps exponentially to 0.04..20 Hz
//! (`spec/controls.json`, from S3 2-9 and the 110 kΩ / 0.91 oct/V CV input of SD354).
//!
//! Shapes and their sum (SD354, read for D-035). Each shape has a 4016 switch and its own
//! resistor into one node, R3140 330 Ω to ground at the + input of the W-MOD source-mix
//! OTA U378; the switched shapes add:
//! - saw (pin 8) through R3133 160 kΩ: 0..10 V, unipolar;
//! - square (pin 4, R3127 10 kΩ pull-down, PW MOD held at 15 V · 2k/12k = 2.5 V = 50 %)
//!   through R3132 200 kΩ: 0..13.5 V, unipolar;
//! - triangle (pin 10) through the level shifter U380 (R3148 / R3147 100 kΩ, reference
//!   R3146 10 kΩ / R3145 5.1 kΩ from +15 V, annotated 4.97 V): 2·tri − V_ref, so ±5 V,
//!   then R3131 160 kΩ.
//!
//! The output is the voltage at that node, in units of the triangle's peak there
//! (5 V · 330 / 160 330), so the triangle swings ±1, the saw 0..2 and the square
//! 0..2.16. Saw and square therefore modulate one way only; the OTA that follows (the
//! source mix, P8.2) adds its own tanh.

use crate::osc::{PULSE_HIGH_V, SAW_PEAK_V, shapes};

pub const RATE_MIN_HZ: f32 = 0.04;
pub const RATE_MAX_HZ: f32 = 20.0;
/// Triangle level-shifter reference, volts (SD354 annotation 4.97 V).
pub const TRI_REF_V: f32 = 4.97;
/// PW MOD voltage: 15 V through R3110 10 kΩ / R3111 2 kΩ.
pub const PW_V: f32 = 15.0 * 2.0 / 12.0;
const DIV_160K: f32 = 330.0 / (160.0e3 + 330.0);
const DIV_200K: f32 = 330.0 / (200.0e3 + 330.0);
/// Node volts per output unit (triangle peak at the node).
const UNIT_V: f32 = 5.0 * DIV_160K;

/// LFO FREQ knob (0..10) to Hz.
#[inline]
pub fn rate_hz(knob: f32) -> f32 {
    RATE_MIN_HZ * libm::powf(RATE_MAX_HZ / RATE_MIN_HZ, knob.clamp(0.0, 10.0) / 10.0)
}

/// Shape switches.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Shapes {
    pub saw: bool,
    pub tri: bool,
    pub square: bool,
}

#[derive(Clone, Debug)]
pub struct Lfo {
    inv_fs: f64,
    phase: f64,
}

impl Lfo {
    /// `start_phase` in [0, 1) (seeded by the caller for reproducible renders).
    pub fn new(sample_rate: f32, start_phase: f32) -> Self {
        Self {
            inv_fs: 1.0 / f64::from(sample_rate),
            phase: f64::from(start_phase) - libm::floor(f64::from(start_phase)),
        }
    }

    /// Current phase in [0, 1) (the saw's normalised value).
    pub fn phase(&self) -> f32 {
        self.phase as f32
    }

    /// One sample: rate knob 0..10 and shape switches; output in triangle-peak units.
    #[inline]
    pub fn process(&mut self, knob: f32, sh: Shapes) -> f32 {
        let s = self.phase as f32;
        self.phase += f64::from(rate_hz(knob)) * self.inv_fs;
        if self.phase >= 1.0 {
            self.phase -= 1.0;
        }
        mix(s, sh)
    }
}

/// Output for a saw value `s` in [0, 1).
#[inline]
pub fn mix(s: f32, sh: Shapes) -> f32 {
    let o = shapes(s, PW_V);
    let mut v = 0.0;
    if sh.saw {
        v += o.saw * DIV_160K;
    }
    if sh.square {
        v += o.pulse * DIV_200K;
    }
    if sh.tri {
        v += (2.0 * o.tri - TRI_REF_V) * DIV_160K;
    }
    v / UNIT_V
}

/// Peak-to-peak of each single shape, units (saw, square, triangle).
pub fn shape_pp() -> (f32, f32, f32) {
    (
        SAW_PEAK_V * DIV_160K / UNIT_V,
        PULSE_HIGH_V * DIV_200K / UNIT_V,
        2.0 * 5.0 * DIV_160K / UNIT_V,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    const FS: f32 = 48_000.0;
    const SAW: Shapes = Shapes {
        saw: true,
        tri: false,
        square: false,
    };
    const TRI: Shapes = Shapes {
        saw: false,
        tri: true,
        square: false,
    };
    const SQR: Shapes = Shapes {
        saw: false,
        tri: false,
        square: true,
    };

    /// Range test: 0.04 Hz at 0, 20 Hz at 10, exponential (equal ratio per knob step).
    #[test]
    fn rate_range() {
        assert!((rate_hz(0.0) - 0.04).abs() < 1e-6 && (rate_hz(10.0) - 20.0).abs() < 1e-4);
        let r = rate_hz(5.0) / rate_hz(4.0);
        for k in 0..10 {
            let rk = rate_hz(k as f32 + 1.0) / rate_hz(k as f32);
            assert!((rk - r).abs() < 1e-4);
        }
        // Measured: count rising zero crossings of the triangle over 10 s at knob 10.
        let mut l = Lfo::new(FS, 0.0);
        let (mut prev, mut n) = (l.process(10.0, TRI), 0);
        for _ in 0..(10.0 * FS) as usize {
            let y = l.process(10.0, TRI);
            if prev < 0.0 && y >= 0.0 {
                n += 1;
            }
            prev = y;
        }
        assert!((n - 200i32).abs() <= 1, "{n}");
    }

    /// Shape test: levels and polarity per SD354.
    #[test]
    fn shapes_per_schematic() {
        let (saw, sq, tri) = shape_pp();
        assert!((saw - 2.0).abs() < 1e-5 && (tri - 2.0).abs() < 1e-5);
        assert!((sq - 2.1609).abs() < 1e-3, "{sq}");
        // Saw and square are unipolar (one-way modulation); triangle centred (within the
        // reference offset 5 - 4.97 V).
        assert!(mix(0.0, SAW).abs() < 1e-6 && (mix(0.999, SAW) - 1.998).abs() < 1e-3);
        assert_eq!(mix(0.7, SQR), 0.0);
        assert!(mix(0.2, SQR) > 2.0);
        assert!((mix(0.0, TRI) - 1.006).abs() < 1e-3 && (mix(0.5, TRI) + 0.994).abs() < 1e-3);
        // Square is 50 %.
        let mut l = Lfo::new(FS, 0.0);
        let hi = (0..96_000).filter(|_| l.process(10.0, SQR) > 1.0).count();
        assert!((hi as f32 / 96_000.0 - 0.5).abs() < 0.002, "{hi}");
    }

    /// Combination test: switched shapes add at the summing node; none on = 0.
    #[test]
    fn combinations_sum() {
        for i in 0..8u8 {
            let sh = Shapes {
                saw: i & 1 != 0,
                tri: i & 2 != 0,
                square: i & 4 != 0,
            };
            for s in [0.0f32, 0.13, 0.49, 0.5, 0.77, 0.99] {
                let parts = [(sh.saw, SAW), (sh.tri, TRI), (sh.square, SQR)]
                    .iter()
                    .filter(|(on, _)| *on)
                    .map(|(_, x)| mix(s, *x))
                    .sum::<f32>();
                assert!((mix(s, sh) - parts).abs() < 1e-5);
            }
        }
        assert_eq!(mix(0.3, Shapes::default()), 0.0);
    }

    /// Free-running: the phase depends only on time, so two LFOs started together stay
    /// together whatever happens to the voices (no reset input exists).
    #[test]
    fn free_running_and_seeded_phase() {
        let (mut a, mut b) = (Lfo::new(FS, 0.25), Lfo::new(FS, 0.25));
        for _ in 0..100_000 {
            assert_eq!(a.process(6.0, TRI), b.process(6.0, TRI));
        }
        assert!((Lfo::new(FS, 1.25).phase() - 0.25).abs() < 1e-6);
    }
}
