//! S2.4: EG and VCA against SPEC §1.7–1.8 and D-083 rows 15–18.
use skillet::eg::{EG_PEAK_V, Eg, attack_s, decay_s, vca_gain, volume_gain};

const RATE: f32 = 96_000.0;

/// Samples from the gate until the EG reaches the peak, seconds.
fn attack_time(knob: f32) -> f64 {
    let mut e = Eg::new(RATE);
    e.set(knob, 5.0, true);
    e.gate(true, false);
    let mut n = 0u64;
    while e.step() < EG_PEAK_V {
        n += 1;
    }
    (n + 1) as f64 / f64::from(RATE)
}

/// Time from the gate's fall at the peak to −40 dB, seconds.
fn decay_time(knob: f32) -> f64 {
    let mut e = Eg::new(RATE);
    e.set(0.0, knob, true);
    e.gate(true, false);
    while e.step() < EG_PEAK_V {}
    e.gate(false, false);
    let mut n = 0u64;
    while e.step() > 0.01 * EG_PEAK_V {
        n += 1;
    }
    (n + 1) as f64 / f64::from(RATE)
}

#[test]
fn attack_and_decay_ends_and_taper() {
    for (knob, want) in [(0.0, 0.001_25), (10.0, 3.0)] {
        let t = attack_time(knob);
        eprintln!("attack {knob}: {t:.5} s");
        assert!((t / want - 1.0).abs() < 0.10, "attack {knob}: {t}");
    }
    for (knob, want) in [(0.0, 0.001_25), (10.0, 7.0)] {
        let t = decay_time(knob);
        eprintln!("decay {knob}: {t:.5} s");
        assert!((t / want - 1.0).abs() < 0.10, "decay {knob}: {t}");
    }
    // Exponential taper: the middle is the geometric mean.
    assert!((attack_s(5.0) / (0.001_25f32 * 3.0).sqrt() - 1.0).abs() < 1e-4);
    assert!((decay_s(5.0) / (0.001_25f32 * 7.0).sqrt() - 1.0).abs() < 1e-4);
}

#[test]
fn sustain_on_holds_and_is_legato_sustain_off_decays_and_retriggers() {
    // ON: holds at the peak while the gate is high.
    let mut e = Eg::new(RATE);
    e.set(0.0, 3.0, true);
    e.gate(true, false);
    for _ in 0..9600 {
        e.step();
    }
    assert_eq!(e.level(), EG_PEAK_V);
    // An overlapping note does not retrigger: the level stays at the peak, no dip.
    e.gate(true, true);
    assert_eq!(e.step(), EG_PEAK_V);
    // Release, then a new note after a short decay starts from the current level.
    e.gate(false, false);
    for _ in 0..200 {
        e.step();
    }
    let before = e.level();
    assert!(before < EG_PEAK_V && before > 0.0);
    e.gate(true, false);
    assert!(
        e.step() >= before,
        "the attack starts from the current level"
    );

    // OFF: decays at the attack's end with the gate still high.
    let mut e = Eg::new(RATE);
    e.set(2.0, 3.0, false);
    e.gate(true, false);
    let mut top = 0.0f32;
    for _ in 0..(RATE as usize / 2) {
        top = top.max(e.step());
    }
    assert_eq!(top, EG_PEAK_V);
    assert!(e.level() < 0.5 * EG_PEAK_V, "OFF holds: {}", e.level());
    // OFF: an overlapping note retriggers.
    let mut e = Eg::new(RATE);
    e.set(5.0, 5.0, false);
    e.gate(true, false);
    for _ in 0..2000 {
        e.step();
    }
    let mid = e.level();
    e.gate(true, true);
    for _ in 0..2000 {
        e.step();
    }
    assert!(e.level() > mid, "OFF retriggers on legato notes");
    // OFF: a gate that falls during the attack starts the decay.
    let mut e = Eg::new(RATE);
    e.set(8.0, 3.0, false);
    e.gate(true, false);
    for _ in 0..1000 {
        e.step();
    }
    let at = e.level();
    e.gate(false, false);
    e.step();
    assert!(e.level() < at && at < EG_PEAK_V);
}

#[test]
fn vca_ranges_and_volume_taper() {
    // EG mode: gain follows the EG (1 at 7.5 V), VCA CV 0..+8 V opens it on its own.
    assert_eq!(vca_gain(false, 0.0, 0.0), 0.0);
    assert_eq!(vca_gain(false, EG_PEAK_V, 0.0), 1.0);
    assert!((vca_gain(false, 0.0, 3.75) - 0.5).abs() < 1e-6);
    assert_eq!(vca_gain(false, 0.0, 8.0), 8.0 / 7.5);
    // ON mode: full, ±5 V of tremolo around it, clamped 0..1.1.
    assert_eq!(vca_gain(true, 0.0, 0.0), 1.0);
    assert!((vca_gain(true, 0.0, -5.0) - (2.5 / 7.5)).abs() < 1e-6);
    assert_eq!(vca_gain(true, 0.0, 5.0), 1.1);
    // VOLUME: 0 silent, −40 dB at 10 %, 0 dB at full, monotone.
    assert_eq!(volume_gain(0.0), 0.0);
    assert!((20.0 * volume_gain(1.0).log10() + 40.0).abs() < 0.01);
    assert_eq!(volume_gain(10.0), 1.0);
    let mut last = 0.0;
    for k in 0..=100 {
        let g = volume_gain(k as f32 / 10.0);
        assert!(g >= last);
        last = g;
    }
}
