//! FXboard's chorus test (engine/src/nodes/chorus.rs), ported: the same signals, blocks
//! and thresholds through the physical-unit setters. Then the knob laws.

use super::*;
use core::f32::consts::TAU;
use kit::Instrument;

const SR: f32 = 48000.0;

fn run(c: &mut Effect, x: &[f32]) -> (Vec<f32>, Vec<f32>) {
    let (mut l, mut r) = (vec![], vec![]);
    for blk in x.chunks(64) {
        let n = blk.len();
        let (mut a, mut b) = (vec![0.0; n], vec![0.0; n]);
        c.process([blk, blk], [&mut a, &mut b]);
        assert!(a.iter().chain(&b).all(|v| v.is_finite()));
        l.extend_from_slice(&a);
        r.extend_from_slice(&b);
    }
    (l, r)
}

fn fresh() -> Effect {
    Effect::new(SR, 0).unwrap()
}

#[test]
fn dry_at_mix_zero_and_delayed_wobbling_copy_when_wet() {
    let x: Vec<f32> = (0..SR as usize)
        .map(|i| (TAU * 220.0 * i as f32 / SR).sin() * 0.5)
        .collect();
    let mut c = fresh();
    c.set_mix(0.0);
    let (l, _) = run(&mut c, &x);
    assert!(
        l.iter().zip(&x).all(|(a, b)| (a - b).abs() < 1e-6),
        "MIX 0 is the dry sound"
    );

    // Wet only: an impulse comes back between 12 and 21 ms later, not at once.
    let mut c = fresh();
    c.set_mix(1.0);
    c.set_depth(1.0);
    let mut imp = vec![0.0; 4800];
    imp[0] = 1.0;
    let (l, _) = run(&mut c, &imp);
    let first = l.iter().position(|v| v.abs() > 1e-3).unwrap();
    assert!(
        first as f32 >= 0.011 * SR && first as f32 <= 0.022 * SR,
        "first echo at {first}"
    );

    // WIDTH makes the two sides differ; WIDTH 0 keeps them the same.
    let mut c = fresh();
    c.set_mix(1.0);
    c.set_width(0.0);
    let (l, r) = run(&mut c, &x);
    assert!(l.iter().zip(&r).all(|(a, b)| (a - b).abs() < 1e-6));
    let mut c = fresh();
    c.set_mix(1.0);
    c.set_width(1.0);
    c.set_rate(2.0);
    let (l, r) = run(&mut c, &x);
    let diff: f32 = l.iter().zip(&r).map(|(a, b)| (a - b).abs()).sum::<f32>() / l.len() as f32;
    assert!(diff > 0.01, "sides differ with WIDTH ({diff})");
    let pk = l.iter().fold(0.0f32, |m, v| m.max(v.abs()));
    assert!(pk < 0.6, "no gain build-up ({pk})");
}

#[test]
fn echoes_stay_in_the_window_at_any_depth_and_rate() {
    // DK3.3 acceptance: wherever the LFO is, the delays stay 12 to 21 ms.
    for (depth, rate) in [(0.0, 0.05), (0.5, 0.6), (1.0, 8.0)] {
        let mut c = fresh();
        c.set_mix(1.0);
        c.set_depth(depth);
        c.set_rate(rate);
        run(&mut c, &vec![0.0; 9600]);
        for _ in 0..20 {
            let mut imp = vec![0.0; 1200];
            imp[0] = 1.0;
            let (l, _) = run(&mut c, &imp);
            let first = l.iter().position(|v| v.abs() > 1e-4).unwrap();
            let last = l.iter().rposition(|v| v.abs() > 1e-4).unwrap();
            assert!(
                first as f32 >= 0.012 * SR - 1.0 && last as f32 <= 0.021 * SR + 2.0,
                "depth {depth} rate {rate}: {first}..{last}"
            );
        }
    }
}

#[test]
fn knobs_follow_their_laws() {
    let mut e = crate::chorus::Chorus::new(SR, 0).unwrap();
    let idx = |id: &str| {
        (0..crate::chorus::Chorus::param_count())
            .find(|&i| crate::chorus::Chorus::param_id(i) == Some(id))
            .unwrap()
    };
    let p = e.pedal();
    // Defaults: FXboard's (0.6 Hz, DEPTH 0.5, MIX 0.5, WIDTH 0.5).
    assert!((p.rate - 0.6).abs() < 1e-4, "{}", p.rate);
    assert_eq!((p.depth, p.mix, p.width), (0.5, 0.5, 0.5));
    e.set(idx("rate"), 0.0);
    assert!((e.pedal().rate - 0.05).abs() < 1e-6);
    e.set(idx("rate"), 1.0);
    assert!((e.pedal().rate - 8.0).abs() < 1e-4);
}
