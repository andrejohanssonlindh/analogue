//! W2.5: envelopes with zero attack, the trigger mix, the linear VCA and BLEND at the
//! values of D-116 rows 16, 17, 19 and 20. Kettle's decay_env tests are unchanged (the
//! defaults keep its behaviour).
use dsp::blend::{crossfade, trigger_mix, vca_linear};
use dsp::decay_env::{DecayEnv, DecayOptions, Stage};

const FS: f32 = 48_000.0;
/// D-116 row 19: decay (peak to 10 %) at the knob ends, exponential between.
const DECAY_MIN_S: f32 = 0.010;
const DECAY_MAX_S: f32 = 6.0;

fn env(decay_s: f32) -> DecayEnv {
    let mut e = DecayEnv::new(FS);
    e.set_options(DecayOptions {
        velocity_decay: false,
        jump_to_peak: true,
    });
    e.set_attack(0.0);
    e.set_decay(decay_s);
    e
}

/// Samples from the trigger to the first sample below 10 % of the peak.
fn decay_samples(e: &mut DecayEnv, velocity: f32) -> (f32, usize) {
    e.trigger(velocity);
    let first = e.process();
    let mut n = 1;
    while e.process() >= 0.1 * first {
        n += 1;
    }
    (first, n)
}

#[test]
fn decay_ends_and_zero_attack() {
    for (knob, want) in [(0.0f32, DECAY_MIN_S), (10.0, DECAY_MAX_S)] {
        let t = DECAY_MIN_S * (DECAY_MAX_S / DECAY_MIN_S).powf(knob / 10.0);
        let mut e = env(t);
        let (first, n) = decay_samples(&mut e, 1.0);
        assert_eq!(first, 1.0, "the peak on the trigger's first sample");
        let got = n as f32 / FS;
        assert!(
            (got / want - 1.0).abs() < 0.10,
            "knob {knob}: {got} s vs {want}"
        );
    }
}

#[test]
fn velocity_scales_the_peak_only_and_a_trigger_jumps_to_it() {
    let mut e = env(0.5);
    let (_, full) = decay_samples(&mut e, 1.0);
    let (peak, half) = decay_samples(&mut e, 0.5);
    assert_eq!(peak, 0.5);
    assert!((full as i64 - half as i64).abs() <= 1, "{full} vs {half}");
    // From a higher level a lower peak is jumped to, not decayed into.
    e.trigger(1.0);
    for _ in 0..100 {
        e.process();
    }
    assert!(e.level() > 0.5);
    e.trigger(0.25);
    assert_eq!(e.process(), 0.25);
    assert_eq!(e.stage(), Stage::Decay);
    assert!(e.process() < 0.25);
}

#[test]
fn trigger_mix_velocities() {
    assert_eq!(trigger_mix(0.0, true, false), Some(1.0));
    assert_eq!(trigger_mix(0.0, false, true), None, "CCW: SEQ2 suppressed");
    assert_eq!(trigger_mix(1.0, false, true), Some(1.0));
    assert_eq!(trigger_mix(1.0, true, false), None, "CW: SEQ1 suppressed");
    assert_eq!(trigger_mix(0.5, true, false), Some(0.5));
    assert_eq!(trigger_mix(0.5, false, true), Some(0.5));
    assert_eq!(
        trigger_mix(0.5, true, true),
        Some(1.0),
        "coincident: full height"
    );
    assert_eq!(trigger_mix(0.3, true, true), Some(1.0));
    assert_eq!(trigger_mix(0.3, true, false), Some(0.7));
    assert_eq!(trigger_mix(0.3, false, false), None);
}

#[test]
fn vca_unity_at_8_v_and_silent_at_0_v() {
    let g = vca_linear(1.0, 8.0, 8.0);
    assert!((20.0 * g.log10()).abs() < 0.1);
    assert_eq!(vca_linear(1.0, 0.0, 8.0), 0.0);
    assert_eq!(vca_linear(1.0, -2.0, 8.0), 0.0);
    assert_eq!(vca_linear(1.0, 10.0, 8.0), 1.0);
    assert_eq!(vca_linear(2.0, 4.0, 8.0), 1.0);
}

#[test]
fn blend_crossfades_linearly() {
    assert_eq!(crossfade(1.0, -1.0, 0.0), 1.0);
    assert_eq!(crossfade(1.0, -1.0, 1.0), -1.0);
    assert_eq!(crossfade(1.0, 3.0, 0.5), 2.0);
    assert_eq!(crossfade(1.0, 3.0, 2.0), 3.0);
}
