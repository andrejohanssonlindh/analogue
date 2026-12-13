//! Attack-decay envelope for percussion voices (D-060).
//!
//! A trigger starts an attack from the current level toward the step's peak, then the
//! envelope decays toward 0. There is no gate and no sustain. Segments are RC
//! exponentials, like the ADSR in `env`:
//! - attack aims at `ATTACK_TARGET` x peak and is cut off at the peak; attack time = 0 to
//!   peak;
//! - decay falls toward 0; decay time = fall to 10 % of the peak (the ADSR's definition,
//!   D-006).
//!
//! Velocity (0..1) sets the peak and lengthens the decay slightly: the decay time is
//! multiplied by `velocity_decay_scale(v)` (D-060). Velocity 0 gives a silent step.
//! A retrigger starts the attack from the current level (no reset to zero; D-060).
//!
//! Options ([`DecayOptions`], W2.5): without velocity scaling the decay time is the set
//! time at any velocity; with `jump_to_peak` a trigger sets the level to the new peak
//! at once from any level (with attack 0 the peak is the trigger's first sample). The
//! defaults are the behaviour above.
//!
//! State and coefficients are f64, as in `env`: at 10 s decays the per-sample factor is
//! within 1e-5 of 1, where f32 steps are too coarse.

/// Attack aims at this multiple of the peak and is cut off at the peak (as `env`).
pub const ATTACK_TARGET: f64 = 1.5;
/// Below this level the envelope is idle at exactly 0.
pub const FLOOR: f64 = 1.0e-6;
/// Decay-time multiplier at velocity 0 (1 at velocity 1): "slightly", value D-060.
pub const VELOCITY_DECAY_MIN: f32 = 0.8;

/// Decay-time multiplier for velocity `v` (0..1): linear from `VELOCITY_DECAY_MIN` to 1.
#[inline]
pub fn velocity_decay_scale(v: f32) -> f32 {
    VELOCITY_DECAY_MIN + (1.0 - VELOCITY_DECAY_MIN) * v.clamp(0.0, 1.0)
}

/// Behaviour switches; `Default` is the percussion envelope described above.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DecayOptions {
    /// Lower velocities shorten the decay (`velocity_decay_scale`).
    pub velocity_decay: bool,
    /// A trigger sets the level to the peak at once, from any level.
    pub jump_to_peak: bool,
}

impl Default for DecayOptions {
    fn default() -> Self {
        Self {
            velocity_decay: true,
            jump_to_peak: false,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stage {
    Idle,
    Attack,
    Decay,
}

/// Per-sample factor for an RC segment that covers the fraction `1 - 1/ratio` of its
/// distance in `t` seconds.
#[inline]
fn rc_factor(t: f64, ratio: f64, fs: f64) -> f64 {
    let tau = (t / libm::log(ratio)).max(1.0e-9);
    libm::exp(-1.0 / (tau * fs))
}

/// One attack-decay envelope.
#[derive(Clone, Debug)]
pub struct DecayEnv {
    fs: f64,
    level: f64,
    peak: f64,
    stage: Stage,
    attack_s: f64,
    decay_s: f64,
    velocity_scale: f64,
    a_attack: f64,
    a_decay: f64,
    options: DecayOptions,
}

impl DecayEnv {
    pub fn new(sample_rate: f32) -> Self {
        let mut e = Self {
            fs: f64::from(sample_rate),
            level: 0.0,
            peak: 0.0,
            stage: Stage::Idle,
            attack_s: 0.001,
            decay_s: 0.1,
            velocity_scale: 1.0,
            a_attack: 0.0,
            a_decay: 0.0,
            options: DecayOptions::default(),
        };
        e.update();
        e
    }

    fn update(&mut self) {
        let r = ATTACK_TARGET / (ATTACK_TARGET - 1.0);
        self.a_attack = rc_factor(self.attack_s, r, self.fs);
        self.a_decay = rc_factor(self.decay_s * self.velocity_scale, 10.0, self.fs);
    }

    pub fn set_options(&mut self, o: DecayOptions) {
        self.options = o;
    }

    /// Attack time in seconds (0 to peak). Takes effect at once.
    pub fn set_attack(&mut self, seconds: f32) {
        self.attack_s = f64::from(seconds.max(0.0));
        self.update();
    }

    /// Decay time in seconds at velocity 1 (peak to 10 %). Takes effect at once, also in
    /// the middle of a decay.
    pub fn set_decay(&mut self, seconds: f32) {
        self.decay_s = f64::from(seconds.max(0.0));
        self.update();
    }

    /// Starts a hit with velocity `v` (0..1): peak = v; the decay time scales with
    /// `velocity_decay_scale(v)`.
    pub fn trigger(&mut self, velocity: f32) {
        let v = velocity.clamp(0.0, 1.0);
        self.peak = f64::from(v);
        self.velocity_scale = if self.options.velocity_decay {
            f64::from(velocity_decay_scale(v))
        } else {
            1.0
        };
        self.update();
        if self.options.jump_to_peak {
            // At the peak; the attack stage hands it to the decay on the next sample,
            // so that sample is exactly the peak.
            self.level = self.peak;
            self.stage = if self.peak > 0.0 {
                Stage::Attack
            } else {
                Stage::Idle
            };
            return;
        }
        self.stage = if self.level < self.peak {
            Stage::Attack
        } else {
            Stage::Decay
        };
    }

    pub fn level(&self) -> f32 {
        self.level as f32
    }

    pub fn stage(&self) -> Stage {
        self.stage
    }

    /// Advances one sample and returns the level (0..1).
    #[inline]
    pub fn process(&mut self) -> f32 {
        match self.stage {
            Stage::Idle => {}
            Stage::Attack => {
                let target = ATTACK_TARGET * self.peak;
                self.level = target + (self.level - target) * self.a_attack;
                if self.level >= self.peak {
                    self.level = self.peak;
                    self.stage = Stage::Decay;
                }
            }
            Stage::Decay => {
                self.level *= self.a_decay;
                if self.level < FLOOR {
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

    /// Seconds from the trigger to the peak, and from the peak to 10 % of it.
    fn measure(attack: f32, decay: f32, velocity: f32) -> (f64, f64, f32) {
        let mut e = DecayEnv::new(FS);
        e.set_attack(attack);
        e.set_decay(decay);
        e.trigger(velocity);
        let mut n = 0usize;
        let mut peak = 0.0f32;
        while e.stage() == Stage::Attack {
            peak = e.process();
            n += 1;
        }
        let rise = n as f64 / f64::from(FS);
        let mut m = 0usize;
        while e.process() > 0.1 * peak {
            m += 1;
            assert!(m < 20 * FS as usize, "decay never ends");
        }
        (rise, (m + 1) as f64 / f64::from(FS), peak)
    }

    /// Relative tolerance `tol`, plus 1.5 samples of counting granularity.
    fn within(x: f64, want: f64, tol: f64) -> bool {
        (x - want).abs() <= tol * want + 1.5 / f64::from(FS)
    }

    #[test]
    fn decay_times_over_the_spec_range() {
        // 1 ms to 10 s: the range the percussion voice needs (D-058).
        for &d in &[0.001f32, 0.01, 0.1, 1.0, 10.0] {
            let (_, t, _) = measure(0.0, d, 1.0);
            assert!(within(t, f64::from(d), 0.02), "decay {d}: {t}");
        }
    }

    #[test]
    fn vca_attack_fast_and_slow() {
        // Fast and slow attacks of a percussion VCA (D-060).
        for &a in &[0.001f32, 0.1] {
            let (rise, _, peak) = measure(a, 0.5, 1.0);
            assert!(within(rise, f64::from(a), 0.02), "attack {a}: {rise}");
            assert_eq!(peak, 1.0);
        }
    }

    #[test]
    fn velocity_scales_peak_and_slightly_the_decay() {
        let (_, t1, p1) = measure(0.001, 0.5, 1.0);
        let (_, th, ph) = measure(0.001, 0.5, 0.5);
        assert_eq!(p1, 1.0);
        assert!((ph - 0.5).abs() < 1e-6);
        assert!(within(th, t1 * f64::from(velocity_decay_scale(0.5)), 0.02));
        assert!(th < t1 && th > 0.85 * t1, "slightly: {th} vs {t1}");
    }

    #[test]
    fn velocity_zero_is_silent() {
        let mut e = DecayEnv::new(FS);
        e.set_decay(1.0);
        e.trigger(0.0);
        for _ in 0..48_000 {
            assert_eq!(e.process(), 0.0);
        }
    }

    #[test]
    fn retrigger_starts_from_the_current_level() {
        let mut e = DecayEnv::new(FS);
        e.set_attack(0.01);
        e.set_decay(0.2);
        e.trigger(1.0);
        for _ in 0..4_800 {
            e.process();
        }
        let before = e.level();
        e.trigger(1.0);
        let after = e.process();
        assert!(
            after >= before && after - before < 0.05,
            "{before} -> {after}"
        );
        // A softer hit during a loud decay decays from where it is, without a jump.
        e.trigger(0.1);
        let x = e.process();
        assert!(x <= after && after - x < 0.01, "{after} -> {x}");
    }

    #[test]
    fn ends_idle_at_exact_zero() {
        let mut e = DecayEnv::new(FS);
        e.set_decay(0.01);
        e.trigger(1.0);
        for _ in 0..48_000 {
            e.process();
        }
        assert_eq!(e.stage(), Stage::Idle);
        assert_eq!(e.level(), 0.0);
    }

    #[test]
    fn decay_change_takes_effect_mid_decay() {
        let mut e = DecayEnv::new(FS);
        e.set_attack(0.0);
        e.set_decay(10.0);
        e.trigger(1.0);
        for _ in 0..480 {
            e.process();
        }
        e.set_decay(0.01);
        for _ in 0..4_800 {
            e.process();
        }
        assert!(e.level() < 1e-3, "{}", e.level());
    }
}
