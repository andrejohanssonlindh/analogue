//! FXboard's reverb tests (engine/src/nodes/reverb.rs), ported: the same signals, blocks
//! and thresholds through the physical-unit setters. Then DK3.3's acceptance: RT60 within
//! 10 % of DECAY at 0.5, 2.5 and 10 s, and bounded at full settings.

use super::*;
use kit::Instrument;

const SR: f32 = 48000.0;

fn run(r: &mut Effect, x: &[f32]) -> Vec<f32> {
    let mut l = vec![];
    for blk in x.chunks(64) {
        let n = blk.len();
        let (mut a, mut b) = (vec![0.0; n], vec![0.0; n]);
        r.process([blk, blk], [&mut a, &mut b]);
        assert!(a.iter().chain(&b).all(|v| v.is_finite()));
        l.extend_from_slice(&a);
    }
    l
}

fn rms(x: &[f32]) -> f32 {
    (x.iter().map(|v| v * v).sum::<f32>() / x.len() as f32).sqrt()
}

fn fresh() -> Effect {
    Effect::new(SR, 0).unwrap()
}

#[test]
fn tail_falls_about_60_db_in_decay_seconds() {
    for decay in [1.0f32, 3.0] {
        let mut r = fresh();
        r.set_mix(1.0);
        r.set_decay(decay);
        r.set_damping(0.0);
        let mut x = vec![0.0; (SR * (decay + 0.6)) as usize];
        for v in x.iter_mut().take(480) {
            *v = 0.5;
        }
        let y = run(&mut r, &x);
        let win = (0.1 * SR) as usize;
        let at = |t: f32| rms(&y[(t * SR) as usize..(t * SR) as usize + win]);
        let early = at(0.15);
        let late = at(0.15 + decay * 0.5);
        let drop = 20.0 * (early / late).log10();
        // Half the decay time should be about 30 dB down.
        assert!(
            drop > 20.0 && drop < 40.0,
            "decay {decay}: {drop:.1} dB after {} s",
            decay * 0.5
        );
        assert!(early > 0.005 && early < 0.5, "sensible level ({early})");
    }
}

#[test]
fn mix_zero_is_dry_and_big_decay_stays_bounded() {
    let x: Vec<f32> = (0..SR as usize * 3)
        .map(|i| (i as f32 * 0.05).sin() * 0.5)
        .collect();
    let mut r = fresh();
    r.set_mix(0.0);
    let y = run(&mut r, &x);
    assert!(y.iter().zip(&x).all(|(a, b)| (a - b).abs() < 1e-6));
    let mut r = fresh();
    r.set_mix(1.0);
    r.set_decay(20.0);
    r.set_size(1.0);
    let y = run(&mut r, &x);
    let pk = y.iter().fold(0.0f32, |m, v| m.max(v.abs()));
    assert!(pk < 4.0, "bounded ({pk})");
    // SIZE moving live doesn't blow up either.
    r.set_size(0.0);
    let y = run(&mut r, &x[..SR as usize]);
    assert!(y.iter().all(|v| v.abs() < 4.0));
}

/// RT60 from an impulse response by Schroeder backward integration, over −5 to −35 dB
/// (T30, doubled).
fn rt60(y: &[f32]) -> f32 {
    let mut edc = vec![0.0f64; y.len()];
    let mut acc = 0.0f64;
    for i in (0..y.len()).rev() {
        acc += f64::from(y[i]) * f64::from(y[i]);
        edc[i] = acc;
    }
    let db = |i: usize| 10.0 * (edc[i] / edc[0]).log10();
    let t5 = (0..y.len()).find(|&i| db(i) <= -5.0).unwrap();
    let t35 = (0..y.len()).find(|&i| db(i) <= -35.0).unwrap();
    2.0 * (t35 - t5) as f32 / SR
}

/// An octave band of `y` around `f0` (RBJ band-pass, 0 dB at the centre).
fn octave(y: &[f32], f0: f64) -> Vec<f32> {
    let fs = f64::from(SR);
    let w0 = 2.0 * core::f64::consts::PI * f0 / fs;
    let alpha = w0.sin() * (core::f64::consts::LN_2 / 2.0 * w0 / w0.sin()).sinh();
    let (b0, b2, a0, a1, a2) = (alpha, -alpha, 1.0 + alpha, -2.0 * w0.cos(), 1.0 - alpha);
    let (mut x1, mut x2, mut y1, mut y2) = (0.0, 0.0, 0.0, 0.0);
    y.iter()
        .map(|&x| {
            let x = f64::from(x);
            let o = (b0 * x + b2 * x2 - a1 * y1 - a2 * y2) / a0;
            (x2, x1, y2, y1) = (x1, x, y1, o);
            o as f32
        })
        .collect()
}

/// RT60 as room acoustics quotes it: the mean of the 500 Hz and 1 kHz octave bands
/// (T_mid). The highs fall faster (DAMPING's loop low-pass is about 18 kHz even at 0, and
/// the lines read between samples), so the broadband figure runs short (D-159).
#[test]
fn rt60_within_10_percent_of_decay() {
    let mut bad = vec![];
    for decay in [0.5f32, 2.5, 10.0] {
        for size in [0.0f32, 0.5, 1.0] {
            let mut r = fresh();
            r.set_mix(1.0);
            r.set_decay(decay);
            r.set_size(size);
            r.set_damping(0.0);
            let mut x = vec![0.0; (SR * (1.3 * decay + 0.5)) as usize];
            x[0] = 1.0;
            let y = run(&mut r, &x);
            let t = 0.5 * (rt60(&octave(&y, 500.0)) + rt60(&octave(&y, 1000.0)));
            eprintln!(
                "DECAY {decay} s, SIZE {size}: RT60 {t:.3} s mid, {:.3} s broadband",
                rt60(&y)
            );
            if (t / decay - 1.0).abs() >= 0.10 {
                bad.push(format!("DECAY {decay} s, SIZE {size}: RT60 {t:.3} s"));
            }
        }
    }
    assert!(bad.is_empty(), "{bad:?}");
}

#[test]
fn bounded_at_full_settings() {
    // Every knob at its top (DECAY 20 s, SIZE 1, DAMPING 1, MIX 1) under 10 s of full-scale
    // noise, then SIZE swept while it rings: finite and bounded.
    let mut r = fresh();
    r.set_mix(1.0);
    r.set_decay(20.0);
    r.set_size(1.0);
    r.set_damping(1.0);
    let mut s = 12345u32;
    let x: Vec<f32> = (0..SR as usize * 10)
        .map(|_| {
            s = s.wrapping_mul(1664525).wrapping_add(1013904223);
            (s >> 8) as f32 / 8388608.0 - 1.0
        })
        .collect();
    let pk = run(&mut r, &x).iter().fold(0.0f32, |m, v| m.max(v.abs()));
    assert!(pk < 8.0, "bounded ({pk})");
    for k in 0..20 {
        r.set_size(if k % 2 == 0 { 0.0 } else { 1.0 });
        assert!(run(&mut r, &x[..4800]).iter().all(|v| v.abs() < 8.0));
    }
}

#[test]
fn knobs_follow_their_laws() {
    let mut e = crate::reverb::Reverb::new(SR, 0).unwrap();
    let idx = |id: &str| {
        (0..crate::reverb::Reverb::param_count())
            .find(|&i| crate::reverb::Reverb::param_id(i) == Some(id))
            .unwrap()
    };
    let p = e.pedal();
    // Defaults: FXboard's (SIZE 0.5, DECAY 2.5 s, DAMPING 0.4, MIX 0.35).
    assert!((p.decay - 2.5).abs() < 1e-3, "{}", p.decay);
    assert_eq!((p.size, p.damping, p.mix), (0.5, 0.4, 0.35));
    e.set(idx("decay"), 0.0);
    assert!((e.pedal().decay - 0.2).abs() < 1e-6);
    e.set(idx("decay"), 1.0);
    assert!((e.pedal().decay - 20.0).abs() < 1e-3);
}
