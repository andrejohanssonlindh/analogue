//! C2.6: envelopes and VCA against SPEC §1 (Envelopes, Amplifier), §2 (EG states) and
//! D-112 rows 15–17; D-115 (a gate rising in a trigger's attack).
use colander::env::{EG_PEAK_V, Envelopes, vca};
use colander::map::{ATTACK_S, DECAY_S};

const FS: f32 = 48_000.0;

fn envs(attack_s: f32, decay_s: f32) -> Envelopes {
    let mut e = Envelopes::new(FS);
    e.set_times(attack_s, decay_s, attack_s, decay_s);
    e
}

/// Attack (0 to peak) and decay (peak to 10 %) times of the VCA EG after one trigger, s.
fn times(attack_s: f32, decay_s: f32) -> (f32, f32) {
    let mut e = envs(attack_s, decay_s);
    e.trigger();
    let mut peak_at = None;
    let mut i = 0usize;
    loop {
        let (_, a) = e.process();
        i += 1;
        if peak_at.is_none() && a >= EG_PEAK_V {
            peak_at = Some(i);
        }
        if let Some(p) = peak_at
            && a <= 0.1 * EG_PEAK_V
        {
            return (p as f32 / FS, (i - p) as f32 / FS);
        }
        assert!(i < (40.0 * FS) as usize);
    }
}

#[test]
fn attack_and_decay_ends_within_10_percent() {
    for (k, want_a, want_d) in [(0.0, 0.001, 0.005), (10.0, 10.0, 10.0)] {
        let (a, d) = times(ATTACK_S.at(k), DECAY_S.at(k));
        eprintln!("knob {k}: attack {a:.4} s, decay {d:.4} s");
        assert!((a / want_a - 1.0).abs() < 0.1, "attack {a} vs {want_a}");
        assert!((d / want_d - 1.0).abs() < 0.1, "decay {d} vs {want_d}");
    }
}

#[test]
fn both_egs_run_to_8_volts_with_their_own_times() {
    let mut e = Envelopes::new(FS);
    e.set_times(0.002, 0.05, 0.02, 0.5);
    e.trigger();
    let run: Vec<(f32, f32)> = (0..(FS as usize)).map(|_| e.process()).collect();
    let peak_f = run.iter().position(|v| v.0 >= EG_PEAK_V).unwrap();
    let peak_a = run.iter().position(|v| v.1 >= EG_PEAK_V).unwrap();
    assert!(peak_f < peak_a);
    assert!(
        run.iter()
            .all(|v| (0.0..=EG_PEAK_V).contains(&v.0) && (0.0..=EG_PEAK_V).contains(&v.1))
    );
}

#[test]
fn a_trigger_during_the_attack_is_ignored_and_one_after_restarts() {
    let mut a = envs(0.05, 0.2);
    let mut b = envs(0.05, 0.2);
    a.trigger();
    b.trigger();
    for i in 0..(FS as usize / 2) {
        if i == 1000 {
            b.trigger(); // in the attack (50 ms = 2400 samples)
        }
        assert_eq!(a.process(), b.process(), "sample {i}");
    }
    // After the attack it restarts from the current level.
    let mut c = envs(0.05, 0.2);
    c.trigger();
    for _ in 0..4000 {
        c.process();
    }
    let before = c.process().1;
    c.trigger();
    assert!(c.process().1 > before);
}

#[test]
fn a_gate_holds_both_at_the_peak_and_one_rising_in_the_attack_holds_too() {
    let mut e = envs(0.01, 0.1);
    e.gate(true);
    for _ in 0..(FS as usize / 4) {
        e.process();
    }
    assert_eq!(e.process(), (EG_PEAK_V, EG_PEAK_V));
    e.gate(false);
    let (f, a) = (0..480).map(|_| e.process()).last().unwrap();
    assert!(f < EG_PEAK_V && a < EG_PEAK_V);
    // D-115: a gate rising in a trigger's attack restarts nothing but holds the peak.
    let mut g = envs(0.01, 0.1);
    g.trigger();
    for _ in 0..100 {
        g.process();
    }
    g.gate(true);
    for _ in 0..(FS as usize / 4) {
        g.process();
    }
    assert_eq!(g.process(), (EG_PEAK_V, EG_PEAK_V));
}

#[test]
fn held_takes_both_to_the_peak_ignores_triggers_and_decays_on_release() {
    let mut e = envs(0.01, 0.1);
    e.set_held(true);
    for i in 0..(FS as usize / 4) {
        if i % 1000 == 0 {
            e.trigger();
            e.gate(i % 2000 == 0);
        }
        e.process();
    }
    assert_eq!(e.process(), (EG_PEAK_V, EG_PEAK_V));
    e.set_held(false);
    e.gate(false);
    let (f, a) = (0..2400).map(|_| e.process()).last().unwrap();
    assert!(f < 0.5 * EG_PEAK_V && a < 0.5 * EG_PEAK_V, "{f} {a}");
}

#[test]
fn the_vca_sums_eg_and_input_clamped_to_8_volts_then_volume() {
    assert_eq!(vca(5.0, 8.0, 0.0, 1.0), 5.0);
    assert_eq!(vca(5.0, 4.0, 0.0, 1.0), 2.5);
    assert_eq!(vca(5.0, 4.0, 2.0, 1.0), 3.75);
    assert_eq!(vca(5.0, 8.0, 5.0, 1.0), 5.0, "clamped at 8 V");
    assert_eq!(vca(5.0, 0.0, -3.0, 1.0), 0.0, "clamped at 0");
    assert_eq!(vca(5.0, 0.0, 8.0, 0.5), 2.5, "the VCA input alone opens it");
    assert_eq!(vca(-4.0, 8.0, 0.0, 0.25), -1.0);
    assert_eq!(vca(5.0, 8.0, 0.0, 0.0), 0.0);
}
