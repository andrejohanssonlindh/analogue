//! Attack-decay envelope with a gate hold, an attack lockout and a held state (C0.4).
//! A sibling of `decay_env`, whose behaviour is unchanged.
//!
//! Segments are RC exponentials, as in `decay_env`: the attack aims at `ATTACK_TARGET` x
//! the peak (1) and is cut off there (attack time = 0 to peak); the decay falls toward 0
//! (decay time = peak to 10 %). Output 0..1.
//!
//! Options (`AdOptions`):
//! - `lockout`: a trigger or gate edge during the attack is ignored. Without it an edge
//!   restarts the attack from the current level, as `decay_env` does.
//! - `gate_hold`: a gate holds the level at the peak until it ends, then decays (attack,
//!   hold, decay). A gate that ends during the attack lets the attack finish and then
//!   decays (no hold). Without it a gate's rising edge is a trigger.
//!
//! The held state (`set_held`) runs the attack and then holds at the peak until it is
//! released, whatever the options; triggers and gates are ignored while held. Released
//! during the attack, the attack finishes and the decay follows.
//!
//! State and coefficients are f64, as in `decay_env`.

pub use crate::decay_env::{ATTACK_TARGET, FLOOR};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stage {
    Idle,
    Attack,
    Hold,
    Decay,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct AdOptions {
    pub lockout: bool,
    pub gate_hold: bool,
}

#[inline]
fn rc_factor(t: f64, ratio: f64, fs: f64) -> f64 {
    let tau = (t / libm::log(ratio)).max(1.0e-9);
    libm::exp(-1.0 / (tau * fs))
}

#[derive(Clone, Debug)]
pub struct AdEnv {
    fs: f64,
    level: f64,
    stage: Stage,
    opts: AdOptions,
    attack_s: f64,
    decay_s: f64,
    a_attack: f64,
    a_decay: f64,
    /// The gate input's level, and whether it holds the envelope (gate hold on).
    gate: bool,
    /// The held state.
    held: bool,
}

impl AdEnv {
    pub fn new(sample_rate: f32) -> Self {
        let mut e = Self {
            fs: f64::from(sample_rate),
            level: 0.0,
            stage: Stage::Idle,
            opts: AdOptions::default(),
            attack_s: 0.001,
            decay_s: 0.1,
            a_attack: 0.0,
            a_decay: 0.0,
            gate: false,
            held: false,
        };
        e.update();
        e
    }

    fn update(&mut self) {
        let r = ATTACK_TARGET / (ATTACK_TARGET - 1.0);
        self.a_attack = rc_factor(self.attack_s, r, self.fs);
        self.a_decay = rc_factor(self.decay_s, 10.0, self.fs);
    }

    /// Takes effect at once: turning `gate_hold` off during a gate's hold starts the decay.
    pub fn set_options(&mut self, o: AdOptions) {
        self.opts = o;
        if self.stage == Stage::Hold && !self.held && !o.gate_hold {
            self.stage = Stage::Decay;
        }
    }

    /// Attack time in seconds (0 to peak). Takes effect at once.
    pub fn set_attack(&mut self, seconds: f32) {
        self.attack_s = f64::from(seconds.max(0.0));
        self.update();
    }

    /// Decay time in seconds (peak to 10 %). Takes effect at once.
    pub fn set_decay(&mut self, seconds: f32) {
        self.decay_s = f64::from(seconds.max(0.0));
        self.update();
    }

    /// Starts the attack from the current level, unless locked out or held.
    fn start(&mut self) {
        if self.held || (self.opts.lockout && self.stage == Stage::Attack) {
            return;
        }
        self.stage = if self.level < 1.0 {
            Stage::Attack
        } else {
            self.after_attack()
        };
    }

    /// Where the attack goes at the peak.
    fn after_attack(&self) -> Stage {
        if self.held || (self.opts.gate_hold && self.gate) {
            Stage::Hold
        } else {
            Stage::Decay
        }
    }

    /// A trigger: attack, then decay (or hold while held).
    pub fn trigger(&mut self) {
        self.start();
    }

    /// The gate input. Its rising edge triggers; with `gate_hold` it holds the peak until
    /// it ends.
    pub fn gate(&mut self, on: bool) {
        let rising = on && !self.gate;
        self.gate = on;
        if rising {
            self.start();
        } else if !on && self.stage == Stage::Hold && !self.held {
            self.stage = Stage::Decay;
        }
    }

    /// The held state: attack, then hold at the peak until released.
    pub fn set_held(&mut self, held: bool) {
        if held == self.held {
            return;
        }
        if held {
            // Entered from any stage: rise from the current level and hold.
            self.held = true;
            self.stage = if self.level < 1.0 {
                Stage::Attack
            } else {
                Stage::Hold
            };
        } else {
            self.held = false;
            if self.stage == Stage::Hold {
                self.stage = self.after_attack();
            }
        }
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
            Stage::Idle | Stage::Hold => {}
            Stage::Attack => {
                self.level = ATTACK_TARGET + (self.level - ATTACK_TARGET) * self.a_attack;
                if self.level >= 1.0 {
                    self.level = 1.0;
                    self.stage = self.after_attack();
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
    use crate::decay_env::DecayEnv;

    const FS: f32 = 48_000.0;

    fn env(lockout: bool, gate_hold: bool) -> AdEnv {
        let mut e = AdEnv::new(FS);
        e.set_attack(0.01);
        e.set_decay(0.1);
        e.set_options(AdOptions { lockout, gate_hold });
        e
    }

    fn run(e: &mut AdEnv, secs: f32) -> Vec<f32> {
        (0..(secs * FS) as usize).map(|_| e.process()).collect()
    }

    /// Samples until the level first reaches 1.
    fn to_peak(x: &[f32]) -> Option<usize> {
        x.iter().position(|&v| v >= 1.0)
    }

    #[test]
    fn without_options_it_matches_decay_env_at_full_velocity() {
        let mut a = env(false, false);
        let mut d = DecayEnv::new(FS);
        d.set_attack(0.01);
        d.set_decay(0.1);
        a.trigger();
        d.trigger(1.0);
        for i in 0..48_000 {
            let (x, y) = (a.process(), d.process());
            assert!((x - y).abs() < 1e-6, "sample {i}: {x} vs {y}");
            if i == 200 {
                a.trigger(); // a retrigger from the current level, as decay_env
                d.trigger(1.0);
            }
        }
    }

    #[test]
    fn attack_and_decay_times_hold_their_definitions() {
        let mut e = env(false, false);
        e.trigger();
        let x = run(&mut e, 1.0);
        let p = to_peak(&x).unwrap();
        assert!(
            (p as f32 / FS - 0.01).abs() < 0.0005,
            "attack {} s",
            p as f32 / FS
        );
        let tenth = x[p..].iter().position(|&v| v <= 0.1).unwrap();
        assert!(
            (tenth as f32 / FS - 0.1).abs() < 0.002,
            "decay {} s",
            tenth as f32 / FS
        );
    }

    #[test]
    fn lockout_ignores_an_edge_during_the_attack_but_not_after() {
        // Without lockout a second trigger mid-attack restarts from the current level
        // (still rising); with it the attack goes on untouched. Compare against a lone
        // trigger.
        let lone = {
            let mut e = env(true, false);
            e.trigger();
            run(&mut e, 0.05)
        };
        let mut e = env(true, false);
        e.trigger();
        let mut x = run(&mut e, 0.004);
        assert_eq!(e.stage(), Stage::Attack);
        e.trigger();
        e.gate(true);
        x.extend(run(&mut e, 0.046));
        assert_eq!(x, lone, "edges during the attack are ignored");
        // In the decay an edge restarts the attack.
        e.gate(false);
        assert_eq!(e.stage(), Stage::Decay);
        e.trigger();
        assert_eq!(e.stage(), Stage::Attack);
    }

    #[test]
    fn gate_hold_holds_the_peak_until_the_gate_ends() {
        let mut e = env(false, true);
        e.gate(true);
        let x = run(&mut e, 0.2);
        assert!(to_peak(&x).is_some());
        assert_eq!(e.stage(), Stage::Hold);
        assert!(x[x.len() - 1] == 1.0, "held at the peak");
        e.gate(false);
        assert_eq!(e.stage(), Stage::Decay);
        let y = run(&mut e, 0.1);
        assert!(
            (y[y.len() - 1] - 0.1).abs() < 0.01,
            "decays from the release: {}",
            y[y.len() - 1]
        );
        // Without gate hold a gate is a trigger: it decays while still high.
        let mut t = env(false, false);
        t.gate(true);
        let z = run(&mut t, 0.2);
        assert!(z[z.len() - 1] < 0.5);
    }

    #[test]
    fn a_gate_that_ends_during_the_attack_finishes_it_then_decays() {
        for lockout in [false, true] {
            let mut e = env(lockout, true);
            e.gate(true);
            let mut x = run(&mut e, 0.003);
            e.gate(false);
            assert_eq!(e.stage(), Stage::Attack, "the attack goes on");
            x.extend(run(&mut e, 0.2));
            let p = to_peak(&x).expect("reaches the peak");
            assert!((p as f32 / FS - 0.01).abs() < 0.0005);
            assert!(x[p + 1] < 1.0, "no hold: the decay starts at the peak");
        }
    }

    #[test]
    fn turning_gate_hold_off_during_a_hold_starts_the_decay() {
        let mut e = env(false, true);
        e.gate(true);
        run(&mut e, 0.05);
        assert_eq!(e.stage(), Stage::Hold);
        e.set_options(AdOptions::default());
        assert_eq!(e.stage(), Stage::Decay);
    }

    #[test]
    fn held_rises_and_holds_ignoring_triggers_then_decays_on_release() {
        let mut e = env(true, false);
        // Entered mid-decay: rises from where it is.
        e.trigger();
        run(&mut e, 0.06);
        let from = e.level();
        assert!(from < 1.0 && e.stage() == Stage::Decay);
        e.set_held(true);
        assert_eq!(e.stage(), Stage::Attack);
        let x = run(&mut e, 0.1);
        assert!(x[0] >= from);
        assert_eq!(e.stage(), Stage::Hold);
        e.trigger();
        e.gate(true);
        e.gate(false);
        assert_eq!(
            e.stage(),
            Stage::Hold,
            "triggers and gates ignored while held"
        );
        e.set_held(false);
        assert_eq!(e.stage(), Stage::Decay);
        // Released during the attack: the attack finishes, then the decay.
        let mut f = env(false, false);
        f.set_held(true);
        run(&mut f, 0.003);
        f.set_held(false);
        assert_eq!(f.stage(), Stage::Attack);
        let y = run(&mut f, 0.05);
        let p = to_peak(&y).unwrap();
        assert!(y[p + 1] < 1.0);
        // Released while a gate holds (gate hold on): the gate keeps it at the peak.
        let mut g = env(false, true);
        g.gate(true);
        g.set_held(true);
        run(&mut g, 0.05);
        g.set_held(false);
        assert_eq!(g.stage(), Stage::Hold);
        g.gate(false);
        assert_eq!(g.stage(), Stage::Decay);
    }

    #[test]
    fn a_gate_rising_in_a_triggers_attack_is_no_edge_but_holds_the_peak() {
        // Lockout and gate hold (verifier C0, D-115): the gate does not restart the
        // attack, but it is high when the attack ends, so the level holds until it falls.
        let mut e = env(true, true);
        e.trigger();
        let a = run(&mut e, 0.004);
        e.gate(true);
        let b = run(&mut e, 0.05);
        // The attack ran on from where it was: the same curve as an undisturbed one.
        let mut u = env(true, true);
        u.trigger();
        let ua = run(&mut u, 0.004 + 0.05);
        assert_eq!(a[..], ua[..a.len()]);
        let peak = to_peak(&b).expect("reaches the peak");
        assert_eq!(peak, to_peak(&ua[a.len()..]).unwrap(), "no restart");
        assert!(
            b[peak..].iter().all(|&v| v == 1.0),
            "holds while the gate is high"
        );
        assert_eq!(e.stage(), Stage::Hold);
        e.gate(false);
        assert_eq!(e.stage(), Stage::Decay);
        // A gate that ends inside the attack: no hold.
        let mut f = env(true, true);
        f.trigger();
        run(&mut f, 0.002);
        f.gate(true);
        run(&mut f, 0.002);
        f.gate(false);
        let c = run(&mut f, 0.05);
        let k = to_peak(&c).unwrap();
        assert!(c[k + 1] < 1.0, "decays at the peak");
    }
}
