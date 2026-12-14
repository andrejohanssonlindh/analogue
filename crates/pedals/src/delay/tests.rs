//! FXboard's delay tests (engine/src/nodes/delay.rs), ported: the same signals, blocks and
//! thresholds through the physical-unit setters, the tempo from the desk transport. Then
//! DK3.4's own: the time follows a tempo change, and the knob laws.

use super::*;
use kit::Instrument;
use kit::transport::Transport;

const SR: f32 = 48000.0;

fn run(d: &mut Effect, x: &[f32], bpm: f32) -> (Vec<f32>, Vec<f32>) {
    let (mut l, mut r) = (vec![], vec![]);
    for blk in x.chunks(64) {
        let n = blk.len();
        let (mut a, mut b) = (vec![0.0; n], vec![0.0; n]);
        d.transport(&Transport {
            bpm,
            beat: 0.0,
            running: true,
        });
        d.process([blk, blk], [&mut a, &mut b]);
        assert!(a.iter().chain(&b).all(|v| v.is_finite()));
        l.extend_from_slice(&a);
        r.extend_from_slice(&b);
    }
    (l, r)
}

fn impulse(secs: f32) -> Vec<f32> {
    let mut x = vec![0.0; (secs * SR) as usize];
    x[0] = 0.5;
    x
}

/// Sample positions where the signal peaks above `thr`, one per echo.
fn echoes(y: &[f32], thr: f32) -> Vec<usize> {
    let mut out = vec![];
    let mut i = 0;
    while i < y.len() {
        if y[i].abs() > thr {
            let end = (i + 200).min(y.len());
            let (k, _) = y[i..end].iter().enumerate().fold((0, 0.0f32), |m, (k, v)| {
                if v.abs() > m.1 { (k, v.abs()) } else { m }
            });
            out.push(i + k);
            i += 2000;
        } else {
            i += 1;
        }
    }
    out
}

fn fresh() -> Effect {
    Effect::new(SR, 0).unwrap()
}

#[test]
fn free_time_and_clock_division_land_where_they_should() {
    let mut d = fresh();
    d.set_sync(false);
    d.set_time(0.25);
    d.set_mix(1.0);
    d.set_feedback(0.5);
    d.set_tone(1.0);
    let (l, _) = run(&mut d, &impulse(1.0), 120.0);
    let e = echoes(&l, 0.02);
    assert!(e.len() >= 3, "{e:?}");
    for (k, p) in e.iter().take(3).enumerate() {
        let want = (k + 1) as f32 * 0.25 * SR;
        assert!(
            (*p as f32 - want).abs() < 30.0,
            "echo {k} at {p}, want {want}"
        );
    }
    // Each repeat quieter than the last.
    assert!(l[e[1]].abs() < l[e[0]].abs() && l[e[2]].abs() < l[e[1]].abs());

    // CLOCK, 1/8. at 120 bpm = 0.375 s; at 100 bpm a 1/4 = 0.6 s.
    let mut d = fresh();
    d.set_mix(1.0);
    let (l, _) = run(&mut d, &impulse(0.5), 120.0);
    let e = echoes(&l, 0.02);
    assert!((e[0] as f32 - 0.375 * SR).abs() < 30.0, "{e:?}");
    let mut d = fresh();
    d.set_mix(1.0);
    d.set_div(6);
    let (l, _) = run(&mut d, &impulse(0.8), 100.0);
    let e = echoes(&l, 0.02);
    assert!((e[0] as f32 - 0.6 * SR).abs() < 30.0, "{e:?}");
}

#[test]
fn ping_pong_alternates_and_full_feedback_stays_bounded() {
    let mut d = fresh();
    d.set_sync(false);
    d.set_time(0.2);
    d.set_mix(1.0);
    d.set_feedback(0.7);
    d.set_tone(1.0);
    d.set_pingpong(true);
    let (l, r) = run(&mut d, &impulse(0.7), 120.0);
    let at = |y: &[f32], t: f32| {
        y[(t * SR) as usize - 100..(t * SR) as usize + 100]
            .iter()
            .fold(0.0f32, |m, v| m.max(v.abs()))
    };
    assert!(
        at(&l, 0.2) > 0.1 && at(&r, 0.2) < 1e-3,
        "first repeat on the left"
    );
    assert!(
        at(&r, 0.4) > 0.05 && at(&l, 0.4) < 1e-3,
        "second on the right"
    );
    assert!(
        at(&l, 0.6) > 0.02 && at(&r, 0.6) < 1e-3,
        "third on the left"
    );

    let mut d = fresh();
    d.set_feedback(1.0);
    d.set_mix(1.0);
    let x: Vec<f32> = (0..SR as usize * 4)
        .map(|i| (i as f32 * 0.03).sin())
        .collect();
    let (l, _) = run(&mut d, &x, 120.0);
    assert!(
        l.iter().all(|v| v.abs() <= 1.01),
        "the loop is soft-limited"
    );
}

#[test]
fn clocked_time_follows_a_tempo_change() {
    // 1/4 at 120 BPM (0.5 s); the desk goes to 90 BPM 0.1 s in, before the first echo:
    // the read point glides to 0.667 s and the echo lands there.
    let mut d = fresh();
    d.set_mix(1.0);
    d.set_div(6);
    let x = impulse(1.0);
    let cut = (0.1 * SR) as usize;
    let (mut l, _) = run(&mut d, &x[..cut], 120.0);
    l.extend(run(&mut d, &x[cut..], 90.0).0);
    let e = echoes(&l, 0.02);
    let want = 60.0 / 90.0 * SR;
    assert!((e[0] as f32 - want).abs() < 30.0, "{e:?}, want {want}");
    // With SYNC off the tempo does nothing.
    let mut d = fresh();
    d.set_mix(1.0);
    d.set_sync(false);
    d.set_time(0.3);
    let (mut l, _) = run(&mut d, &x[..cut], 120.0);
    l.extend(run(&mut d, &x[cut..], 60.0).0);
    assert!((echoes(&l, 0.02)[0] as f32 - 0.3 * SR).abs() < 30.0);
    // A stopped or unset transport (tempo 0) counts as 120 BPM, as FXboard's.
    let mut d = fresh();
    d.set_mix(1.0);
    let (l, _) = run(&mut d, &impulse(0.5), 0.0);
    assert!((echoes(&l, 0.02)[0] as f32 - 0.375 * SR).abs() < 30.0);
}

#[test]
fn knobs_follow_their_laws() {
    let mut e = crate::delay::Delay::new(SR, 0).unwrap();
    let idx = |id: &str| {
        (0..crate::delay::Delay::param_count())
            .find(|&i| crate::delay::Delay::param_id(i) == Some(id))
            .unwrap()
    };
    let p = e.pedal();
    // Defaults: FXboard's (0.375 s, 1/8., CLOCK, FEEDBACK 0.4, MIX 0.35, TONE 0.7, STEREO).
    assert!((p.time - 0.375).abs() < 1e-4, "{}", p.time);
    assert_eq!((p.div, p.sync, p.pingpong), (5, true, false));
    assert_eq!((p.feedback, p.mix, p.tone), (0.4, 0.35, 0.7));
    e.set(idx("time"), 0.0);
    assert!((e.pedal().time - 0.01).abs() < 1e-6);
    e.set(idx("time"), 1.0);
    assert!((e.pedal().time - 2.0).abs() < 1e-4);
    e.set(idx("div"), 8.0);
    assert_eq!(e.pedal().div, 8);
    e.set(idx("mode"), 1.0);
    assert!(e.pedal().pingpong);
    e.set(idx("sync"), 0.0);
    assert!(!e.pedal().sync);
}
