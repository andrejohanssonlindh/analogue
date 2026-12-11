//! CEM3310 ADSR envelope (P6.1, D-006).
//!
//! Segments are RC exponentials, computed per sample:
//! - attack: rise toward `ATTACK_TARGET` (1.5 x peak), cut off at the peak (1.0);
//! - decay: fall toward the sustain level;
//! - release: fall toward 0.
//!
//! Time definitions (D-006): attack = 0 -> peak; decay = 90 % of the drop to sustain;
//! release = fall to 10 % of the level at key-up. A new gate starts the attack from the
//! current level (no reset to zero; UNVERIFIED, D-006). Output 0..1.
//!
//! State and coefficients are f64: at the longest settings (47 s) the per-sample factor is
//! 1 - 5e-7, below f32 resolution near 1, and an f32 level stalls short of its target.
//!
//! Knob law (D-006): t(k) = 10^(-2.82 + 0.45 k) s for knob k in 0..10, the same for
//! attack, decay and release; spec/controls.json carries the same curve.

/// Attack aims at this multiple of the peak and is cut off at the peak (D-006).
pub const ATTACK_TARGET: f32 = 1.5;
/// Knob law: log10(t) = LAW_A + LAW_B * k (D-006).
pub const LAW_A: f32 = -2.82;
pub const LAW_B: f32 = 0.45;

/// Segment time in seconds for knob position `k` (0..10).
#[inline]
pub fn time_from_knob(k: f32) -> f32 {
    libm::powf(10.0, LAW_A + LAW_B * k.clamp(0.0, 10.0))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stage {
    Idle,
    Attack,
    Decay,
    Release,
}

/// One ADSR envelope.
#[derive(Clone, Debug)]
pub struct Adsr {
    fs: f64,
    level: f64,
    stage: Stage,
    gate: bool,
    sustain: f64,
    // Per-sample RC factors: (level - target) *= a.
    a_attack: f64,
    a_decay: f64,
    a_release: f64,
}

/// Per-sample factor for an RC segment that covers the fraction `1 - 1/ratio` of its
/// distance in `t` seconds (time constant t / ln(ratio)).
#[inline]
fn rc_factor(t: f32, ratio: f64, fs: f64) -> f64 {
    let tau = (f64::from(t) / libm::log(ratio)).max(1.0e-9);
    libm::exp(-1.0 / (tau * fs))
}

impl Adsr {
    pub fn new(sample_rate: f32) -> Self {
        let mut e = Self {
            fs: f64::from(sample_rate),
            level: 0.0,
            stage: Stage::Idle,
            gate: false,
            sustain: 1.0,
            a_attack: 0.0,
            a_decay: 0.0,
            a_release: 0.0,
        };
        e.set_times(0.01, 0.1, 1.0, 0.1);
        e
    }

    /// Segment times in seconds (D-006 definitions) and sustain level 0..1.
    pub fn set_times(&mut self, attack_s: f32, decay_s: f32, sustain: f32, release_s: f32) {
        // Attack: 0 -> 1 toward 1.5 covers 1/1.5 of the distance: ratio 1.5 / 0.5 = 3.
        let target = f64::from(ATTACK_TARGET);
        self.a_attack = rc_factor(attack_s, target / (target - 1.0), self.fs);
        self.a_decay = rc_factor(decay_s, 10.0, self.fs);
        self.a_release = rc_factor(release_s, 10.0, self.fs);
        self.sustain = f64::from(sustain.clamp(0.0, 1.0));
    }

    /// Panel knobs 0..10 (spec/controls.json): ATTACK, DECAY, RELEASE through the D-006
    /// law; SUSTAIN linear, 10 = full level.
    pub fn set_knobs(&mut self, attack: f32, decay: f32, sustain: f32, release: f32) {
        self.set_times(
            time_from_knob(attack),
            time_from_knob(decay),
            sustain.clamp(0.0, 10.0) / 10.0,
            time_from_knob(release),
        );
    }

    /// Gate edge or level change. A rising edge starts the attack from the current level.
    pub fn gate(&mut self, on: bool) {
        if on && !self.gate {
            self.stage = Stage::Attack;
        } else if !on && self.gate {
            self.stage = Stage::Release;
        }
        self.gate = on;
    }

    pub fn level(&self) -> f32 {
        self.level as f32
    }

    pub fn stage(&self) -> Stage {
        self.stage
    }

    /// Advances one sample and returns the level.
    #[inline]
    pub fn process(&mut self) -> f32 {
        match self.stage {
            Stage::Idle => {}
            Stage::Attack => {
                let target = f64::from(ATTACK_TARGET);
                self.level = target + (self.level - target) * self.a_attack;
                if self.level >= 1.0 {
                    self.level = 1.0;
                    self.stage = Stage::Decay;
                }
            }
            Stage::Decay => {
                self.level = self.sustain + (self.level - self.sustain) * self.a_decay;
            }
            Stage::Release => {
                self.level *= self.a_release;
                if self.level < 1.0e-6 {
                    self.level = 0.0;
                    self.stage = Stage::Idle;
                }
            }
        }
        self.level as f32
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FS: f32 = 48_000.0;

    fn samples_until(e: &mut Adsr, cond: impl Fn(f32) -> bool) -> usize {
        for n in 1..10_000_000 {
            if cond(e.process()) {
                return n;
            }
        }
        panic!("never reached");
    }

    #[test]
    fn knob_law_end_points() {
        assert!((time_from_knob(0.0) - 0.0015136).abs() < 1e-6);
        assert!((time_from_knob(10.0) / 47.863 - 1.0).abs() < 1e-4);
    }

    #[test]
    fn segment_times_match_their_definitions() {
        let mut e = Adsr::new(FS);
        e.set_times(0.1, 0.2, 0.5, 0.3);
        e.gate(true);
        let na = samples_until(&mut e, |l| l >= 1.0);
        assert!((na as f32 / FS - 0.1).abs() < 2.0 / FS, "{na}");
        // Decay: 90 % of the drop from 1 to 0.5, i.e. down to 0.55.
        let nd = samples_until(&mut e, |l| l <= 0.55);
        assert!((nd as f32 / FS - 0.2).abs() < 2.0 / FS, "{nd}");
        for _ in 0..200_000 {
            e.process();
        }
        assert!((e.level() - 0.5).abs() < 1e-4);
        e.gate(false);
        let nr = samples_until(&mut e, |l| l <= 0.05);
        assert!((nr as f32 / FS - 0.3).abs() < 2.0 / FS, "{nr}");
    }

    #[test]
    fn retrigger_starts_from_the_current_level() {
        let mut e = Adsr::new(FS);
        e.set_times(0.1, 0.2, 0.0, 1.0);
        e.gate(true);
        samples_until(&mut e, |l| l >= 1.0);
        e.gate(false);
        for _ in 0..2400 {
            e.process();
        }
        let before = e.level();
        assert!(before > 0.1);
        e.gate(true);
        let after = e.process();
        assert!(after >= before && after - before < 0.01, "{before} {after}");
        // Reaches the peak sooner than from zero.
        let n = samples_until(&mut e, |l| l >= 1.0);
        assert!((n as f32) < 0.1 * FS);
    }

    /// The longest settings still reach their targets (f32 state stalled short of them).
    #[test]
    fn longest_segments_settle() {
        let mut e = Adsr::new(FS);
        e.set_knobs(0.0, 10.0, 5.0, 10.0);
        e.gate(true);
        for _ in 0..(600.0 * FS) as usize {
            e.process();
        }
        assert!((e.level() - 0.5).abs() < 1e-6, "{}", e.level());
    }

    #[test]
    fn full_sustain_makes_decay_irrelevant() {
        let mut e = Adsr::new(FS);
        e.set_times(0.01, 5.0, 1.0, 0.1);
        e.gate(true);
        for _ in 0..48_000 {
            e.process();
        }
        assert_eq!(e.level(), 1.0);
    }
}
