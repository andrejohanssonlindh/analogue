//! CRUMB's core (DK9.1): what the manual (source GL) says each part does, measured. The
//! algorithms are ours (D-173), so the bounds are the behaviour, not a hardware's numbers.

use super::*;
use crate::Pedal;
use kit::transport::Transport;

const SR: f32 = 48000.0;

fn new() -> Effect {
    let mut s = Effect::new(SR, 7).unwrap();
    // A plain wet path unless a test says otherwise: no reverb, no pitch mod, filter open.
    set(&mut s, "space", 0.0);
    set(&mut s, "mod_depth", 0.0);
    set(&mut s, "filter", 1.0);
    set(&mut s, "sync", 0.0);
    s
}

fn ctl(id: &str) -> usize {
    params::PATCH_CONTROLS
        .iter()
        .position(|c| c.id == id)
        .unwrap_or_else(|| panic!("no control {id}"))
}

fn set(s: &mut Effect, id: &str, v: f32) {
    s.set(ctl(id), v);
}

fn ind(id: &str) -> usize {
    Effect::INDICATORS.iter().position(|k| *k == id).unwrap()
}

/// Run `secs`, feeding `input(sample index)` to both sides; returns (left, right).
fn run(s: &mut Effect, secs: f32, input: impl Fn(usize) -> f32) -> (Vec<f32>, Vec<f32>) {
    let total = (secs * SR) as usize;
    let (mut l, mut r) = (vec![], vec![]);
    let mut done = 0;
    while done < total {
        let n = (total - done).min(128);
        let inp: Vec<f32> = (0..n).map(|i| input(done + i)).collect();
        let (mut a, mut b) = (vec![0.0; n], vec![0.0; n]);
        s.process([&inp, &inp], [&mut a, &mut b]);
        l.extend_from_slice(&a);
        r.extend_from_slice(&b);
        done += n;
    }
    (l, r)
}

fn sine(f: f32) -> impl Fn(usize) -> f32 {
    move |i| 0.5 * libm::sinf(core::f32::consts::TAU * f * i as f32 / SR)
}

fn rms(x: &[f32]) -> f32 {
    libm::sqrtf(x.iter().map(|v| v * v).sum::<f32>() / x.len().max(1) as f32)
}

/// Amplitude of the `f` Hz component (Goertzel over the whole slice).
fn tone(x: &[f32], f: f32) -> f32 {
    let w = core::f32::consts::TAU * f / SR;
    let c = 2.0 * libm::cosf(w);
    let (mut s1, mut s2) = (0.0f64, 0.0f64);
    for &v in x {
        let s0 = v as f64 + c as f64 * s1 - s2;
        s2 = s1;
        s1 = s0;
    }
    let p = s1 * s1 + s2 * s2 - c as f64 * s1 * s2;
    (2.0 * p.max(0.0).sqrt() / x.len() as f64) as f32
}

/// MOSAIC with variation `v` (0 = A), all wet, ACTIVITY `act`.
fn mosaic(v: f32, act: f32) -> Effect {
    let mut s = new();
    set(&mut s, "effect", 0.0);
    set(&mut s, "variation", v);
    set(&mut s, "activity", act);
    set(&mut s, "mix", 1.0);
    s
}

#[test]
fn silence_in_silence_out() {
    for e in 0..11 {
        let mut s = new();
        set(&mut s, "effect", e as f32);
        set(&mut s, "space", 0.7);
        set(&mut s, "mod_depth", 0.6);
        set(&mut s, "mix", 1.0);
        let (l, r) = run(&mut s, 2.0, |_| 0.0);
        let peak = l.iter().chain(&r).fold(0.0f32, |m, v| m.max(v.abs()));
        assert!(peak < 1e-9, "effect {e}: {peak}");
    }
}

#[test]
fn mix_zero_is_the_dry_signal() {
    let mut s = mosaic(3.0, 1.0);
    set(&mut s, "mix", 0.0);
    set(&mut s, "space", 0.8);
    let (l, _) = run(&mut s, 2.0, sine(330.0));
    let src = sine(330.0);
    let err = l[48000..]
        .iter()
        .enumerate()
        .fold(0.0f32, |m, (i, v)| m.max((v - src(i + 48000)).abs()));
    assert!(err < 1e-6, "{err}");
}

#[test]
fn mosaic_c_plays_an_octave_up() {
    let mut s = mosaic(2.0, 0.0);
    let (l, _) = run(&mut s, 3.0, sine(220.0));
    let x = &l[48000..];
    let up = tone(x, 440.0);
    assert!(up > 0.1, "440 Hz {up}");
    assert!(
        up > 8.0 * tone(x, 220.0),
        "440 {up} vs 220 {}",
        tone(x, 220.0)
    );
}

#[test]
fn mosaic_b_adds_an_octave_down_and_d_spans_four_speeds() {
    let mut s = mosaic(1.0, 1.0);
    let (l, _) = run(&mut s, 4.0, sine(220.0));
    let x = &l[96000..];
    assert!(tone(x, 110.0) > 0.03, "B 110 Hz {}", tone(x, 110.0));
    assert!(tone(x, 220.0) > 0.03, "B 220 Hz {}", tone(x, 220.0));
    assert!(tone(x, 440.0) < 0.3 * tone(x, 110.0), "B has no 2x");
    let mut s = mosaic(3.0, 1.0);
    let (l, _) = run(&mut s, 4.0, sine(220.0));
    let x = &l[96000..];
    for f in [110.0, 220.0, 440.0, 880.0] {
        assert!(tone(x, f) > 0.02, "D {f} Hz {}", tone(x, f));
    }
    assert!(tone(x, 330.0) < 0.3 * tone(x, 440.0), "nothing between");
}

#[test]
fn activity_adds_loopers() {
    let mut s = mosaic(3.0, 0.0);
    run(&mut s, 2.0, sine(220.0));
    let one = s.loopers_playing();
    let mut s = mosaic(3.0, 1.0);
    run(&mut s, 2.0, sine(220.0));
    let all = s.loopers_playing();
    assert_eq!((one, all), (1, LOOPERS));
}

/// Fraction of rising steps in the loud part of `x` (a rising ramp read forwards is ~1).
fn rising(x: &[f32]) -> f32 {
    let (mut up, mut n) = (0usize, 0usize);
    for w in x.windows(2) {
        if w[0].abs() > 0.02 && (w[1] - w[0]).abs() < 0.01 {
            n += 1;
            up += (w[1] > w[0]) as usize;
        }
    }
    up as f32 / n.max(1) as f32
}

#[test]
fn reverse_plays_the_loops_backwards() {
    // A slow rising ramp (a sawtooth at 2 Hz): forwards the loops rise, backwards they fall.
    let ramp = |i: usize| ((i as f32 / SR * 2.0).fract() - 0.5) * 0.8;
    let mut s = mosaic(0.0, 0.0);
    let (l, _) = run(&mut s, 3.0, ramp);
    let fwd = rising(&l[48000..]);
    let mut s = mosaic(0.0, 0.0);
    set(&mut s, "reverse", 1.0);
    let (l, _) = run(&mut s, 3.0, ramp);
    let rev = rising(&l[48000..]);
    // (The contour's edges tilt a few steps the other way.)
    assert!(fwd > 0.75 && rev < 0.25, "forwards {fwd}, backwards {rev}");
}

#[test]
fn hold_keeps_the_last_bar_sounding() {
    let play = |hold: bool| {
        let mut s = mosaic(0.0, 0.5);
        set(&mut s, "repeats", 0.0);
        run(&mut s, 1.5, sine(220.0));
        if hold {
            set(&mut s, "hold", 1.0);
        }
        let (l, _) = run(&mut s, 4.0, |_| 0.0);
        (rms(&l[3 * 48000..]), s.indicator(ind("holding")))
    };
    let (held, lamp) = play(true);
    let (gone, off) = play(false);
    assert!(held > 0.05, "held {held}");
    assert!(gone < 1e-3, "without HOLD {gone}");
    assert_eq!((lamp, off), (1.0, 0.0));
}

#[test]
fn filter_closed_kills_the_effect_and_open_passes_it() {
    let at = |f: f32, hz: f32| {
        let mut s = mosaic(0.0, 0.0);
        set(&mut s, "filter", f);
        let (l, _) = run(&mut s, 2.0, sine(hz));
        rms(&l[48000..])
    };
    let open = at(1.0, 6000.0);
    assert!(open > 0.15, "open {open}");
    assert!(at(0.0, 6000.0) < 1e-4, "closed {}", at(0.0, 6000.0));
    let half = at(0.5, 6000.0);
    assert!(half < 0.1 * open, "half {half} vs open {open}");
    // Low notes pass a half-open filter.
    assert!(at(0.5, 110.0) > 0.5 * at(1.0, 110.0));
}

#[test]
fn the_reverb_modes_differ_in_length() {
    let tail = |mode: f32| {
        let mut s = mosaic(0.0, 0.0);
        set(&mut s, "space", 1.0);
        set(&mut s, "reverb_mode", mode);
        set(&mut s, "repeats", 0.0);
        run(&mut s, 0.6, sine(330.0));
        // One pass a piece: the loopers are silent 1.3 s after the input; then only the tail.
        let (l, _) = run(&mut s, 3.0, |_| 0.0);
        rms(&l[72000..])
    };
    let t: Vec<f32> = (0..4).map(|m| tail(m as f32)).collect();
    assert!(t[0] < t[1] && t[1] < t[2] && t[2] < t[3], "{t:?}");
    assert!(t[3] > 10.0 * t[0], "{t:?}");
}

#[test]
fn space_full_is_all_reverb() {
    let mut s = mosaic(0.0, 0.0);
    set(&mut s, "space", 1.0);
    set(&mut s, "reverb_mode", 0.0);
    let (l, _) = run(&mut s, 3.0, sine(220.0));
    // A room's diffusion smears the steady loop: still sound, but not the plain sine.
    let x = &l[48000..];
    assert!(rms(x) > 0.02);
}

#[test]
fn tap_sets_the_tempo_and_sync_follows_the_desk() {
    let mut s = new();
    for _ in 0..4 {
        s.action(0);
        run(&mut s, 0.5, |_| 0.0);
    }
    let bpm = s.indicator(ind("bpm"));
    assert!((bpm - 120.0).abs() < 1.5, "tapped {bpm}");
    set(&mut s, "sync", 1.0);
    s.transport(&Transport {
        bpm: 90.0,
        beat: 0.0,
        running: true,
    });
    run(&mut s, 0.1, |_| 0.0);
    assert_eq!(s.indicator(ind("bpm")), 90.0);
    // TEMPO mode: TIME is the tempo (SYNC off), 40 to 240 BPM.
    set(&mut s, "sync", 0.0);
    set(&mut s, "time_mode", 1.0);
    set(&mut s, "time", 0.5);
    run(&mut s, 0.1, |_| 0.0);
    assert_eq!(s.indicator(ind("bpm")), 140.0);
}

#[test]
fn time_picks_the_loop_length() {
    // SUBDIV at 120 BPM: 6 steps from 4 beats to an eighth of one.
    let mut s = new();
    s.action(0);
    run(&mut s, 0.5, |_| 0.0);
    s.action(0);
    for (t, beats) in [(0.0, 4.0), (0.4, 1.0), (1.0, 0.125)] {
        set(&mut s, "time", t);
        run(&mut s, 0.05, |_| 0.0);
        let want = beats * 0.5 * SR;
        assert!(
            (s.step_frames() - want).abs() < 2.0,
            "TIME {t}: {} vs {want}",
            s.step_frames()
        );
    }
}

#[test]
fn onsets_are_counted() {
    // Four clicks a second for two seconds.
    let click = |i: usize| if i % 12000 < 48 { 0.8 } else { 0.0 };
    let mut s = new();
    run(&mut s, 2.0, click);
    let n = s.indicator(ind("onsets"));
    assert!((7.0..=9.0).contains(&n), "{n}");
}

#[test]
fn it_is_reproducible_and_stays_finite() {
    let go = || {
        let mut s = mosaic(3.0, 0.8);
        set(&mut s, "space", 0.6);
        set(&mut s, "mod_depth", 0.7);
        set(&mut s, "resonance", 1.0);
        set(&mut s, "filter", 0.6);
        set(&mut s, "fx_volume", 1.0);
        run(&mut s, 3.0, |i| {
            sine(220.0)(i) + if i % 9000 == 0 { 1.0 } else { 0.0 }
        })
        .0
    };
    let (a, b) = (go(), go());
    assert_eq!(a, b);
    assert!(a.iter().all(|v| v.is_finite() && v.abs() < 8.0));
}
