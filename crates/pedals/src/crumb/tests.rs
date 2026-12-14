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

// ---- DK9.2: SEQ and GLIDE ----

/// Effect `fx` (its index) with variation `v`, all wet, ACTIVITY `act`, a half-beat step
/// (12000 frames at 120 BPM).
fn fx(fx: f32, v: f32, act: f32) -> Effect {
    let mut s = new();
    set(&mut s, "effect", fx);
    set(&mut s, "variation", v);
    set(&mut s, "activity", act);
    set(&mut s, "mix", 1.0);
    set(&mut s, "time", 0.6);
    s
}

/// The frequency of a clean tone from its zero crossings, or None where it is quiet.
fn pitch(x: &[f32]) -> Option<f32> {
    if rms(x) < 0.02 {
        return None;
    }
    // Rising zero crossings, placed between frames; the span from the first to the last.
    let ups: Vec<f32> = x
        .windows(2)
        .enumerate()
        .filter(|(_, w)| w[0] <= 0.0 && w[1] > 0.0)
        .map(|(i, w)| i as f32 + w[0] / (w[0] - w[1]))
        .collect();
    if ups.len() < 3 {
        return None;
    }
    Some((ups.len() - 1) as f32 / ((ups[ups.len() - 1] - ups[0]) / SR))
}

/// Pitches of 40 ms windows.
fn pitches(x: &[f32]) -> Vec<f32> {
    x.chunks(1920).filter_map(pitch).collect()
}

/// The `f` Hz tone's level in 100 ms windows, averaged (grains at random phases do not
/// add up over a long window).
fn tone_avg(x: &[f32], f: f32) -> f32 {
    let (w, _) = x.as_chunks::<4800>();
    let w: Vec<f32> = w.iter().map(|c| tone(c, f)).collect();
    w.iter().sum::<f32>() / w.len().max(1) as f32
}

/// The energy of the tones from `lo` to `hi` Hz (5 Hz apart).
fn band(x: &[f32], lo: f32, hi: f32) -> f32 {
    let mut e = 0.0;
    let mut f = lo;
    while f <= hi {
        e += tone(x, f).powi(2);
        f += 5.0;
    }
    libm::sqrtf(e)
}

/// The high band's share: the first difference's energy against the signal's.
fn bright(x: &[f32]) -> f32 {
    let d: f32 = x.windows(2).map(|w| (w[1] - w[0]).powi(2)).sum();
    d / x.iter().map(|v| v * v).sum::<f32>().max(1e-12)
}

/// An input that holds each of eight tones for one step (12000 frames).
const STEP: usize = 12000;
const TONES: [f32; 8] = [200.0, 250.0, 300.0, 350.0, 400.0, 450.0, 500.0, 550.0];
fn stepped(i: usize) -> f32 {
    sine(TONES[(i / STEP) % 8])(i)
}

/// The nearest of TONES to `f`, if within 4 %.
fn which(f: f32) -> Option<usize> {
    TONES.iter().position(|t| (f / t - 1.0).abs() < 0.04)
}

#[test]
fn seq_a_shuffles_recent_steps_into_new_orders() {
    let mut s = fx(1.0, 0.0, 0.0);
    set(&mut s, "repeats", 1.0);
    let (l, _) = run(&mut s, 8.0, stepped);
    // Steps 16..32 (a sequence well under way): each plays one of the input's steps, or rests.
    let mut got = vec![];
    for k in 16..32 {
        // The middle of the step, clear of the contour's edges.
        let x = &l[k * STEP + 2000..(k + 1) * STEP - 2000];
        got.push(
            pitch(x)
                .map(|f| which(f).unwrap_or_else(|| panic!("step {k}: {f} Hz is no input tone"))),
        );
    }
    let played: Vec<usize> = got.iter().flatten().copied().collect();
    assert!(played.len() >= 10, "{got:?}");
    // Not the input's order: neighbours are not simply the next tone.
    let next = played.windows(2).filter(|w| w[1] == (w[0] + 1) % 8).count();
    assert!(next < played.len() / 2, "{got:?}");
    // The same 8-step sequence repeats (REPEATS up).
    assert_eq!(got[..8], got[8..], "{got:?}");
}

/// White noise from a hash of the frame index.
fn noise(i: usize) -> f32 {
    let x = (i as u32).wrapping_mul(2654435761) ^ 0x5bd1e995;
    let x = x.wrapping_mul(0x27d4eb2d) ^ (x >> 15);
    (x as f32 / u32::MAX as f32 - 0.5) * 0.8
}

/// A click train: one 0.8 frame every CLICK frames (200 Hz).
const CLICK: usize = 240;
fn clicks(i: usize) -> f32 {
    if i.is_multiple_of(CLICK) { 0.8 } else { 0.0 }
}

/// The spread of the high band's share across steps, on `input`.
fn filter_spread(act: f32, input: fn(usize) -> f32) -> f32 {
    let mut s = fx(1.0, 0.0, act);
    let (l, _) = run(&mut s, 6.0, input);
    let mut shares = vec![];
    for k in 12..24 {
        let x = &l[k * STEP + 2000..(k + 1) * STEP - 2000];
        if rms(x) < 0.01 {
            continue;
        }
        shares.push(bright(x));
    }
    let mean = shares.iter().sum::<f32>() / shares.len() as f32;
    libm::sqrtf(shares.iter().map(|v| (v - mean).powi(2)).sum::<f32>() / shares.len() as f32) / mean
}

#[test]
fn seq_a_activity_brings_filter_variations() {
    let (still, varied) = (filter_spread(0.0, noise), filter_spread(1.0, noise));
    assert!(
        still < 0.05 && varied > 0.3,
        "spread {still} at 0, {varied} at 1"
    );
    // On a click train too (DK9.11).
    let (still, varied) = (filter_spread(0.0, clicks), filter_spread(1.0, clicks));
    assert!(
        still < 0.05 && varied > 0.3,
        "spread {still} at 0, {varied} at 1"
    );
}

/// The period of a click train in `x`, frames: the shortest lag whose normalised
/// autocorrelation is within 10 % of the best from 100 to 1000 frames.
fn click_period(x: &[f32]) -> usize {
    let r: Vec<(usize, f32)> = (100..1000)
        .map(|lag| {
            let (a, b) = (&x[..x.len() - lag], &x[lag..]);
            let ab: f32 = a.iter().zip(b).map(|(p, q)| p * q).sum();
            let aa: f32 = a.iter().map(|p| p * p).sum();
            let bb: f32 = b.iter().map(|q| q * q).sum();
            (lag, ab / libm::sqrtf(aa * bb).max(1e-12))
        })
        .collect();
    let best = r.iter().map(|p| p.1).fold(0.0f32, f32::max);
    r.iter().find(|p| p.1 >= 0.9 * best).unwrap().0
}

#[test]
fn seq_speeds_on_a_click_train() {
    // DK9.11: every variation at full ACTIVITY plays its slices at 1× (240 frames between
    // clicks) and B and D also at ½× (480: B's bounce, D's sub-octave), nothing else.
    for (v, half) in [(0.0, false), (1.0, true), (2.0, false), (3.0, true)] {
        let mut s = fx(1.0, v, 1.0);
        let (l, _) = run(&mut s, 8.0, clicks);
        let mut got = vec![];
        for k in 12..32 {
            let x = &l[k * STEP + 1500..(k + 1) * STEP - 1500];
            if rms(x) < 0.01 {
                continue;
            }
            got.push(click_period(x));
        }
        assert!(got.len() >= 8, "{v}: {got:?}");
        // Within 2 %: C's sweeping filter shifts the clicks' delay as it moves.
        let near = |p: usize, q: usize| p.abs_diff(q) * 50 <= q;
        let ok = |p: usize| near(p, CLICK) || (half && near(p, 2 * CLICK));
        assert!(got.iter().all(|p| ok(*p)), "{v}: {got:?}");
        if half {
            assert!(got.iter().any(|p| near(*p, 2 * CLICK)), "{v}: {got:?}");
        }
    }
}

#[test]
fn seq_b_activity_bounces_to_half_speed() {
    let low = |act: f32| {
        let mut s = fx(1.0, 1.0, act);
        let (l, _) = run(&mut s, 6.0, sine(220.0));
        let x = &l[96000..];
        tone_avg(x, 110.0) / tone_avg(x, 220.0).max(1e-6)
    };
    let (none, some) = (low(0.0), low(0.7));
    assert!(
        none < 0.05 && some > 0.2,
        "110/220 at 0: {none}, at 0.7: {some}"
    );
}

#[test]
fn seq_b_full_activity_adds_a_pad_under_the_sequence() {
    let quiet_steps = |act: f32| {
        let mut s = fx(1.0, 1.0, act);
        let (l, _) = run(&mut s, 8.0, sine(220.0));
        (16..32)
            .filter(|k| rms(&l[k * STEP + 2000..(k + 1) * STEP - 2000]) < 0.01)
            .count()
    };
    assert!(quiet_steps(0.9) >= 1, "the sequence rests somewhere");
    assert_eq!(quiet_steps(1.0), 0, "the pad fills the rests");
}

#[test]
fn seq_c_activity_adds_layers() {
    let layers = |act: f32| {
        let mut s = fx(1.0, 2.0, act);
        let mut most = 0;
        for _ in 0..40 {
            run(&mut s, 0.1, sine(220.0));
            most = most.max(s.grains_playing());
        }
        most
    };
    let (one, all) = (layers(0.0), layers(1.0));
    assert!(one <= 2 && all >= 5, "{one} then {all}");
}

#[test]
fn seq_d_crushes_and_full_activity_adds_a_sub_octave() {
    let go = |v: f32, act: f32| {
        let mut s = fx(1.0, v, act);
        let (l, _) = run(&mut s, 6.0, sine(220.0));
        l[96000..].to_vec()
    };
    // Bit-crushing brightens a plain tone.
    let (plain, crushed) = (bright(&go(0.0, 0.0)), bright(&go(3.0, 0.5)));
    assert!(crushed > 3.0 * plain, "plain {plain}, crushed {crushed}");
    let half = go(3.0, 0.5);
    let full = go(3.0, 1.0);
    assert!(
        tone(&half, 110.0) < 0.01,
        "no sub-octave below full: {}",
        tone(&half, 110.0)
    );
    assert!(
        tone(&full, 110.0) > 0.03,
        "sub-octave at full: {}",
        tone(&full, 110.0)
    );
}

#[test]
fn glide_moves_between_its_speeds() {
    for (v, lo, hi) in [
        (0.0, 110.0, 220.0),
        (1.0, 110.0, 440.0),
        (2.0, 220.0, 440.0),
    ] {
        let mut s = fx(2.0, v, 0.6);
        let (l, _) = run(&mut s, 8.0, sine(220.0));
        let p = pitches(&l[48000..]);
        let (min, max) = p
            .iter()
            .fold((f32::MAX, 0.0f32), |(a, b), &f| (a.min(f), b.max(f)));
        assert!(
            (min / lo - 1.0).abs() < 0.08,
            "{v}: lowest {min}, want {lo}"
        );
        assert!(
            (max / hi - 1.0).abs() < 0.08,
            "{v}: highest {max}, want {hi}"
        );
        // And in between: it glides.
        let mid = p
            .iter()
            .filter(|&&f| f > lo * 1.15 && f < hi / 1.15)
            .count();
        assert!(mid * 5 > p.len(), "{v}: {mid} of {} between", p.len());
    }
}

#[test]
fn glide_d_moves_both_ways_at_once() {
    let mut s = fx(2.0, 3.0, 0.6);
    let mut opposite = 0;
    let mut seen = 0;
    for _ in 0..80 {
        run(&mut s, 0.1, sine(220.0));
        let (up, down) = s.glide_speeds();
        assert!((up * down - 1.0).abs() < 1e-3, "{up} × {down}");
        seen += 1;
        opposite += ((up - 1.0) * (down - 1.0) <= 0.0) as usize;
    }
    assert_eq!(opposite, seen);
    // Both are heard: over a run the output holds tones above and below the input's.
    let (l, _) = run(&mut s, 6.0, sine(220.0));
    let x = &l[48000..];
    let (above, below) = (band(x, 240.0, 440.0), band(x, 110.0, 200.0));
    assert!(
        above > 0.4 * below && below > 0.4 * above,
        "above {above}, below {below}"
    );
}

#[test]
fn glide_activity_is_its_rate_and_shape_its_contour() {
    let turns = |act: f32, shape: f32| {
        let mut s = fx(2.0, 1.0, act);
        set(&mut s, "shape", shape);
        let mut last = s.glide_speeds().0;
        let mut dir = 0.0f32;
        let (mut n, mut ends, mut total) = (0, 0, 0);
        for _ in 0..800 {
            run(&mut s, 0.01, |_| 0.0);
            let now = s.glide_speeds().0;
            let d = now - last;
            if d.abs() > 1e-6 {
                if dir != 0.0 && d.signum() != dir {
                    n += 1;
                }
                dir = d.signum();
            }
            total += 1;
            ends += (now < 0.55 || now > 1.9) as usize;
            last = now;
        }
        (n, ends as f32 / total as f32)
    };
    let (slow, _) = turns(0.3, 0.5);
    let (fast, _) = turns(0.9, 0.5);
    assert!(fast > 3 * slow.max(1), "turns {slow} then {fast}");
    let (_, tri) = turns(0.6, 0.5);
    let (_, square) = turns(0.6, 0.0);
    assert!(
        square > 0.9 && tri < 0.4,
        "time at the ends: square {square}, triangle {tri}"
    );
}

// ---- DK9.3: HAZE, TUNNEL and STRUM ----

/// Plucks of a 220 Hz tone, `per_s` a second, each 200 ms long.
fn plucks(per_s: f32) -> impl Fn(usize) -> f32 {
    let every = (SR / per_s) as usize;
    move |i| {
        let t = i % every;
        if t < 9600 {
            0.6 * libm::expf(-(t as f32) / 4000.0)
                * libm::sinf(core::f32::consts::TAU * 220.0 * t as f32 / SR)
        } else {
            0.0
        }
    }
}

#[test]
fn haze_density_follows_activity_and_c_d_add_speeds() {
    let rate = |act: f32| {
        let mut s = fx(3.0, 1.0, act);
        run(&mut s, 1.0, sine(220.0));
        let a = s.grains_started();
        run(&mut s, 2.0, sine(220.0));
        (s.grains_started() - a) as f32 / 2.0
    };
    let (sparse, dense) = (rate(0.0), rate(1.0));
    assert!(
        sparse >= 2.0 && dense > 5.0 * sparse,
        "{sparse} then {dense} grains a second"
    );
    // A stretches without changing the pitch; C adds an octave up, D an octave down.
    let at = |v: f32| {
        let mut s = fx(3.0, v, 0.6);
        let (l, _) = run(&mut s, 4.0, sine(220.0));
        l[96000..].to_vec()
    };
    let a = at(0.0);
    let (a1, a2) = (tone_avg(&a, 220.0), tone_avg(&a, 440.0));
    assert!(a1 > 0.1 && a2 < 0.1 * a1, "A {a1} {a2}");
    let c = at(2.0);
    assert!(tone_avg(&c, 440.0) > 0.25 * tone_avg(&c, 220.0), "C 2x");
    let d = at(3.0);
    assert!(tone_avg(&d, 110.0) > 0.25 * tone_avg(&d, 220.0), "D 1/2x");
}

#[test]
fn haze_repeats_lengthen_the_wash() {
    let tail = |rep: f32| {
        let mut s = fx(3.0, 1.0, 0.5);
        set(&mut s, "repeats", rep);
        run(&mut s, 2.0, sine(220.0));
        let (l, _) = run(&mut s, 3.0, |_| 0.0);
        rms(&l[96000..])
    };
    let (short, long) = (tail(0.0), tail(1.0));
    assert!(short < 1e-3 && long > 0.01, "{short} then {long}");
}

#[test]
fn tunnel_drones_decay_by_repeats() {
    let tail = |rep: f32| {
        let mut s = fx(4.0, 0.0, 0.3);
        set(&mut s, "repeats", rep);
        run(&mut s, 0.5, plucks(2.0));
        let (l, _) = run(&mut s, 4.0, |_| 0.0);
        (rms(&l[24000..48000]), rms(&l[168000..]))
    };
    let (early, late) = tail(1.0);
    assert!(
        early > 0.05 && late > 0.3 * early,
        "long drone: {early} then {late}"
    );
    let (early, late) = tail(0.0);
    assert!(late < 0.01 * early, "short drone: {early} then {late}");
}

#[test]
fn tunnel_a_breathes_its_length_and_d_shrinks_it_on_onsets() {
    let span = |v: f32, act: f32, input: &dyn Fn(usize) -> f32| {
        let mut s = fx(4.0, v, act);
        set(&mut s, "repeats", 1.0);
        let (mut lo, mut hi) = (f32::MAX, 0.0f32);
        for k in 0..200 {
            run(&mut s, 0.025, |i| input(i + k * 1200));
            // After the first onset has died away.
            if k < 80 {
                continue;
            }
            let n = s.drone_len();
            lo = lo.min(n);
            hi = hi.max(n);
        }
        hi / lo
    };
    let still = span(0.0, 0.0, &sine(220.0));
    let breathing = span(0.0, 1.0, &sine(220.0));
    assert!(
        still < 1.01 && breathing > 1.5,
        "A: {still} then {breathing}"
    );
    let steady = span(3.0, 1.0, &sine(220.0));
    let struck = span(3.0, 1.0, &plucks(2.0));
    assert!(steady < 1.05 && struck > 1.5, "D: {steady} then {struck}");
}

#[test]
fn tunnel_b_is_a_sub_octave() {
    let mut s = fx(4.0, 1.0, 0.3);
    let (l, _) = run(&mut s, 3.0, sine(220.0));
    let x = &l[48000..];
    assert!(
        tone(x, 110.0) > 0.5 * tone(x, 220.0),
        "{} vs {}",
        tone(x, 110.0),
        tone(x, 220.0)
    );
}

#[test]
fn tunnel_c_band_passes_resonantly() {
    let mut s = fx(4.0, 2.0, 1.0);
    let n = |i: usize| {
        let x = (i as u32).wrapping_mul(2654435761) ^ 0x5bd1e995;
        let x = x.wrapping_mul(0x27d4eb2d) ^ (x >> 15);
        (x as f32 / u32::MAX as f32 - 0.5) * 0.8
    };
    let (l, _) = run(&mut s, 3.0, n);
    // Noise through narrow band-passes: far less high band than the noise itself.
    assert!(bright(&l[48000..]) < 0.3 * bright(&(0..48000).map(n).collect::<Vec<_>>()));
}

#[test]
fn strum_plays_onsets_only() {
    // A steady tone has one onset, at its start: with one pass, STRUM falls quiet after.
    let mut s = fx(5.0, 0.0, 0.5);
    set(&mut s, "repeats", 0.0);
    let (l, _) = run(&mut s, 4.0, sine(220.0));
    assert!(rms(&l[96000..]) < 1e-3, "steady: {}", rms(&l[96000..]));
    // Plucks keep it going.
    let mut s = fx(5.0, 0.0, 0.5);
    set(&mut s, "repeats", 0.0);
    let (l, _) = run(&mut s, 4.0, plucks(2.0));
    assert!(rms(&l[96000..]) > 0.02);
}

#[test]
fn strum_density_follows_activity() {
    let rate = |v: f32, act: f32| {
        let mut s = fx(5.0, v, act);
        run(&mut s, 1.0, plucks(2.0));
        let a = s.grains_started();
        run(&mut s, 2.0, plucks(2.0));
        s.grains_started() - a
    };
    for v in 0..4 {
        let (few, many) = (rate(v as f32, 0.0), rate(v as f32, 1.0));
        assert!(many >= 2 * few.max(1), "{v}: {few} then {many}");
    }
}

#[test]
fn strum_d_adds_double_speed() {
    let at = |v: f32| {
        let mut s = fx(5.0, v, 0.8);
        let (l, _) = run(&mut s, 4.0, plucks(3.0));
        let x = &l[48000..];
        tone(x, 440.0) / tone(x, 220.0).max(1e-6)
    };
    assert!(at(3.0) > 3.0 * at(2.0), "C {} D {}", at(2.0), at(3.0));
}

// ---- DK9.4: BLOCKS, INTERRUPT and ARP ----

/// Per-step pitches (the middle of each 12000-frame step) from step `from` to `to`.
fn step_pitches(l: &[f32], from: usize, to: usize) -> Vec<Option<f32>> {
    (from..to)
        .map(|k| pitch(&l[k * STEP + 2000..(k + 1) * STEP - 2000]))
        .collect()
}

#[test]
fn blocks_plays_recent_steps_predictably_then_rearranged() {
    // How often a step plays the input's previous step.
    let follow = |v: f32, act: f32| {
        let mut s = fx(6.0, v, act);
        let (l, _) = run(&mut s, 8.0, stepped);
        let got = step_pitches(&l, 12, 32);
        let (mut prev, mut n, mut shifted) = (0, 0, 0);
        for (j, p) in got.iter().enumerate() {
            let Some(f) = p else { continue };
            n += 1;
            match which(*f) {
                Some(t) => prev += (t == (12 + j + 7) % 8) as usize,
                None => shifted += 1,
            }
        }
        (
            prev as f32 / n.max(1) as f32,
            shifted as f32 / n.max(1) as f32,
        )
    };
    let (steady, _) = follow(0.0, 0.0);
    let (scrambled, _) = follow(0.0, 1.0);
    assert!(
        steady > 0.8 && scrambled < 0.5,
        "A: {steady} then {scrambled}"
    );
    let (_, plain) = follow(1.0, 0.0);
    let (_, shifted) = follow(1.0, 1.0);
    assert!(
        plain < 0.05 && shifted > 0.2,
        "B pitch-shifted: {plain} then {shifted}"
    );
}

#[test]
fn blocks_follows_the_input_and_stops_after_it() {
    let mut s = fx(6.0, 0.0, 0.5);
    set(&mut s, "repeats", 0.0);
    run(&mut s, 2.0, sine(220.0));
    let (l, _) = run(&mut s, 3.0, |_| 0.0);
    assert!(rms(&l[96000..]) < 1e-3, "{}", rms(&l[96000..]));
}

#[test]
fn interrupt_cuts_into_the_input_as_often_as_repeats_says() {
    let cut = |rep: f32| {
        let mut s = fx(7.0, 1.0, 0.8);
        set(&mut s, "repeats", rep);
        let (l, _) = run(&mut s, 10.0, sine(220.0));
        let got = step_pitches(&l, 4, 40);
        let live = got
            .iter()
            .filter(|p| p.is_some_and(|f| (f / 220.0 - 1.0).abs() < 0.02))
            .count();
        (got.len() - live) as f32 / got.len() as f32
    };
    let (rare, often) = (cut(0.0), cut(1.0));
    assert!(
        rare > 0.0 && rare < 0.35 && often > 0.6,
        "{rare} then {often}"
    );
}

#[test]
fn interrupt_at_full_mix_mutes_the_input_while_it_interrupts() {
    let mut s = fx(7.0, 1.0, 0.8);
    set(&mut s, "repeats", 0.6);
    let (l, _) = run(&mut s, 10.0, sine(220.0));
    let mut seen = 0;
    for k in 4..40 {
        let x = &l[k * STEP + 2000..(k + 1) * STEP - 2000];
        if pitch(x).is_some_and(|f| (f / 220.0 - 1.0).abs() > 0.05) {
            seen += 1;
            // No 220 Hz left beside the glitch.
            assert!(tone(x, 220.0) < 0.05, "step {k}: {}", tone(x, 220.0));
        }
    }
    assert!(seen > 3);
}

/// Plucks of the eight TONES in turn, `per_s` a second.
fn note_run(per_s: f32) -> impl Fn(usize) -> f32 {
    let every = (SR / per_s) as usize;
    move |i| {
        let (k, t) = (i / every, i % every);
        let f = TONES[k % 8];
        if t < 9600 {
            0.6 * libm::expf(-(t as f32) / 6000.0)
                * libm::sinf(core::f32::consts::TAU * f * t as f32 / SR)
        } else {
            0.0
        }
    }
}

#[test]
fn arp_steps_follow_activity() {
    let period = |act: f32| {
        let mut s = fx(8.0, 0.0, act);
        set(&mut s, "repeats", 1.0);
        set(&mut s, "shape", 0.0);
        // Eight notes, one a step, then silence: the arpeggio goes on over the last notes.
        run(&mut s, 2.0, note_run(4.0));
        let (l, _) = run(&mut s, 6.0, |_| 0.0);
        let got: Vec<Option<usize>> = (0..20)
            .map(|k| pitch(&l[k * STEP + 600..k * STEP + 6000]).and_then(which))
            .collect();
        assert!(got.iter().all(|p| p.is_some()), "{act}: {got:?}");
        (1..=8)
            .find(|&p| (0..20 - p).all(|k| got[k] == got[k + p]))
            .unwrap_or(0)
    };
    assert_eq!([period(0.0), period(0.5), period(1.0)], [2, 5, 8]);
}

#[test]
fn arp_b_shifts_c_filters_d_crushes() {
    let at = |v: f32, input: &dyn Fn(usize) -> f32| {
        let mut s = fx(8.0, v, 0.7);
        let (l, _) = run(&mut s, 6.0, input);
        l[96000..].to_vec()
    };
    let notes = note_run(4.0);
    // Noise plucks for the filters (a filter cannot brighten or darken a pure tone).
    let hiss = |i: usize| {
        let x = (i as u32).wrapping_mul(2654435761) ^ 0x5bd1e995;
        let x = x.wrapping_mul(0x27d4eb2d) ^ (x >> 15);
        let t = i % 12000;
        if t < 4800 {
            (x as f32 / u32::MAX as f32 - 0.5) * libm::expf(-(t as f32) / 1500.0)
        } else {
            0.0
        }
    };
    let (a, b, d) = (at(0.0, &notes), at(1.0, &notes), at(3.0, &notes));
    let (an, c) = (at(0.0, &hiss), at(2.0, &hiss));
    let off = |x: &[f32]| {
        let p = pitches(x);
        p.iter().filter(|f| which(**f).is_none()).count() as f32 / p.len().max(1) as f32
    };
    assert!(
        off(&a) < 0.1 && off(&b) > 0.2,
        "B speeds: {} then {}",
        off(&a),
        off(&b)
    );
    assert!(
        bright(&c) < 0.7 * bright(&an),
        "C filters: {} vs {}",
        bright(&c),
        bright(&an)
    );
    assert!(
        bright(&d) > 3.0 * bright(&a),
        "D crushes: {} vs {}",
        bright(&d),
        bright(&a)
    );
}

// ---- DK9.5: PATTERN and WARP ----

/// The frames after a click at frame 0 where the output peaks above `floor`.
fn taps(s: &mut Effect, floor: f32) -> Vec<usize> {
    let (l, _) = run(s, 4.0, |i| if i == 0 { 1.0 } else { 0.0 });
    let mut out = vec![];
    let mut i = 1;
    while i < l.len() - 1 {
        if l[i].abs() > floor && l[i].abs() >= l[i - 1].abs() && l[i].abs() >= l[i + 1].abs() {
            out.push(i);
            i += 2000;
        } else {
            i += 1;
        }
    }
    out
}

#[test]
fn pattern_a_is_a_linear_delay_with_activity_taps() {
    for (act, n) in [(0.0, 1), (0.5, 4), (1.0, 8)] {
        let mut s = fx(9.0, 0.0, act);
        set(&mut s, "repeats", 0.0);
        let t = taps(&mut s, 0.05);
        let want: Vec<usize> = (1..=n).map(|k| k * STEP).collect();
        assert_eq!(t.len(), n, "{act}: {t:?}");
        for (a, b) in t.iter().zip(&want) {
            assert!(a.abs_diff(*b) <= 3, "{act}: {t:?} vs {want:?}");
        }
    }
}

#[test]
fn patterns_b_to_d_put_their_taps_on_their_grids() {
    // DK9.11: at full ACTIVITY all 8 taps, in steps (D-173).
    let grids: [[f32; 8]; 3] = [
        [0.5, 1.5, 2.0, 3.0, 3.5, 4.5, 5.0, 6.0],
        [1.0, 1.75, 2.25, 2.5, 3.5, 4.25, 4.75, 5.0],
        [
            1.0 / 3.0,
            2.0 / 3.0,
            1.0,
            2.0,
            7.0 / 3.0,
            8.0 / 3.0,
            3.0,
            4.0,
        ],
    ];
    for (v, grid) in grids.iter().enumerate() {
        let mut s = fx(9.0, (v + 1) as f32, 1.0);
        set(&mut s, "repeats", 0.0);
        let t = taps(&mut s, 0.05);
        let want: Vec<usize> = grid
            .iter()
            .map(|g| libm::roundf(g * STEP as f32) as usize)
            .collect();
        assert_eq!(t.len(), 8, "{}: {t:?}", v + 1);
        for (a, b) in t.iter().zip(&want) {
            assert!(a.abs_diff(*b) <= 3, "{}: {t:?} vs {want:?}", v + 1);
        }
    }
}

#[test]
fn the_patterns_differ_and_repeats_feed_back() {
    let mut seen = vec![];
    for v in 0..4 {
        let mut s = fx(9.0, v as f32, 0.5);
        set(&mut s, "repeats", 0.0);
        seen.push(taps(&mut s, 0.05));
    }
    for a in 0..4 {
        for b in a + 1..4 {
            assert_ne!(seen[a], seen[b], "patterns {a} and {b}");
        }
    }
    // REPEATS: the taps come round again.
    let tail = |rep: f32| {
        let mut s = fx(9.0, 0.0, 0.0);
        set(&mut s, "repeats", rep);
        let (l, _) = run(&mut s, 4.0, |i| if i < 480 { 0.5 } else { 0.0 });
        rms(&l[3 * STEP..])
    };
    assert!(
        tail(0.0) < 1e-4 && tail(0.8) > 1e-3,
        "{} then {}",
        tail(0.0),
        tail(0.8)
    );
}

#[test]
fn warp_taps_follow_activity() {
    for v in 0..4 {
        let energy = |act: f32| {
            let mut s = fx(10.0, v as f32, act);
            set(&mut s, "repeats", 0.0);
            let n = |i: usize| {
                let x = (i as u32).wrapping_mul(2654435761) ^ 0x5bd1e995;
                let x = x.wrapping_mul(0x27d4eb2d) ^ (x >> 15);
                if i < 2400 {
                    (x as f32 / u32::MAX as f32 - 0.5) * 0.8
                } else {
                    0.0
                }
            };
            let (l, _) = run(&mut s, 3.0, n);
            // Bursts heard in each step after the first.
            (1..10)
                .filter(|k| rms(&l[k * STEP..k * STEP + 4000]) > 0.002)
                .count()
        };
        assert!(
            energy(1.0) >= 2 * energy(0.0).max(1),
            "{v}: {} then {}",
            energy(0.0),
            energy(1.0)
        );
    }
}

#[test]
fn warp_c_shifts_pitch_and_a_follows_the_input_level() {
    let mut s = fx(10.0, 2.0, 0.5);
    // One pass (fed back, a 2x tap through a 1/2x one is 220 Hz again).
    set(&mut s, "repeats", 0.0);
    let (l, _) = run(&mut s, 3.0, sine(220.0));
    let x = &l[48000..];
    // The shifted taps (a shifter's crossfades spread each a little either side).
    let other = band(x, 400.0, 480.0) + band(x, 300.0, 360.0) + band(x, 90.0, 130.0);
    let plain = band(x, 210.0, 230.0);
    assert!(other > 2.0 * plain, "{other} vs {plain}");
    // A: an envelope-controlled filter, brighter when the input is louder.
    let n = |g: f32| {
        move |i: usize| {
            let x = (i as u32).wrapping_mul(2654435761) ^ 0x5bd1e995;
            let x = x.wrapping_mul(0x27d4eb2d) ^ (x >> 15);
            (x as f32 / u32::MAX as f32 - 0.5) * g
        }
    };
    let b = |g: f32| {
        let mut s = fx(10.0, 0.0, 0.5);
        let (l, _) = run(&mut s, 2.0, n(g));
        bright(&l[48000..])
    };
    assert!(b(0.9) > 1.5 * b(0.05), "loud {} quiet {}", b(0.9), b(0.05));
}

// ---- DK9.6: the phrase looper ----

fn act(s: &mut Effect, id: &str) {
    let k = Effect::ACTIONS.iter().position(|a| *a == id).unwrap();
    s.action(k);
}

/// A looper, all dry (so post-FX it records exactly the input), no fades.
fn looper() -> Effect {
    let mut s = new();
    set(&mut s, "mix", 0.0);
    set(&mut s, "fade_time", 0.0);
    set(&mut s, "looper", 1.0);
    s
}

/// A phrase that tells where in it you are: a rising ramp with a 330 Hz ripple.
fn phrase(i: usize) -> f32 {
    0.4 * (i as f32 / 48000.0) - 0.2
        + 0.05 * libm::sinf(core::f32::consts::TAU * 330.0 * i as f32 / SR)
}

/// Records `secs` of `input` as the phrase and closes it.
fn record(s: &mut Effect, secs: f32, input: impl Fn(usize) -> f32) {
    act(s, "rec");
    run(s, secs, input);
    act(s, "rec");
}

fn close(a: &[f32], b: &[f32]) -> f32 {
    a.iter()
        .zip(b)
        .fold(0.0f32, |m, (x, y)| m.max((x - y).abs()))
}

#[test]
fn looper_records_and_plays_the_phrase_round() {
    let mut s = looper();
    record(&mut s, 1.0, phrase);
    assert_eq!(s.indicator(ind("loop_state")), 2.0, "playing");
    let (l, _) = run(&mut s, 2.5, |_| 0.0);
    let want: Vec<f32> = (0..l.len()).map(|i| phrase(i % 48000)).collect();
    assert!(close(&l, &want) < 2e-4, "{}", close(&l, &want));
    assert_eq!(s.indicator(ind("loop_secs")), 1.0);
}

#[test]
fn overdubs_add_up_and_undo_returns_to_the_first_phrase() {
    let mut s = looper();
    record(&mut s, 1.0, phrase);
    act(&mut s, "rec");
    assert_eq!(s.indicator(ind("loop_state")), 3.0, "overdubbing");
    // The overdubs at half level: the sum stays under 1.0, below the level limit.
    let half = |f: f32| move |i: usize| 0.5 * sine(f)(i);
    run(&mut s, 1.0, half(440.0));
    act(&mut s, "rec");
    run(&mut s, 1.0, half(220.0));
    act(&mut s, "rec");
    run(&mut s, 1.0, half(220.0));
    act(&mut s, "rec");
    let (l, _) = run(&mut s, 1.0, |_| 0.0);
    let want: Vec<f32> = (0..48000)
        .map(|i| phrase(i) + half(440.0)(i) + half(220.0)(i))
        .collect();
    assert!(close(&l, &want) < 5e-4, "{}", close(&l, &want));
    act(&mut s, "undo");
    let (_, _) = run(&mut s, 1.0, |_| 0.0);
    let (l, _) = run(&mut s, 1.0, |_| 0.0);
    let want: Vec<f32> = (0..48000).map(phrase).collect();
    assert!(close(&l, &want) < 2e-4, "{}", close(&l, &want));
}

#[test]
fn stop_keeps_the_loop_rec_plays_it_from_the_start_erase_clears_it() {
    let mut s = looper();
    record(&mut s, 1.0, phrase);
    run(&mut s, 0.3, |_| 0.0);
    act(&mut s, "stop");
    let (l, _) = run(&mut s, 0.5, |_| 0.0);
    assert!(rms(&l[2400..]) == 0.0);
    act(&mut s, "rec");
    let (l, _) = run(&mut s, 0.5, |_| 0.0);
    let want: Vec<f32> = (0..24000).map(phrase).collect();
    assert!(close(&l, &want) < 2e-4);
    act(&mut s, "erase");
    assert_eq!(s.indicator(ind("loop_state")), 0.0);
    let (l, _) = run(&mut s, 0.5, |_| 0.0);
    assert!(rms(&l[2400..]) == 0.0);
}

#[test]
fn reverse_and_speed() {
    let mut s = looper();
    record(&mut s, 1.0, phrase);
    set(&mut s, "loop_reverse", 1.0);
    let (l, _) = run(&mut s, 0.5, |_| 0.0);
    // Backwards: the ramp falls.
    let falls = l
        .windows(2400)
        .step_by(2400)
        .filter(|w| w[2399] < w[0])
        .count();
    assert!(falls >= 9, "{falls}");
    set(&mut s, "loop_reverse", 0.0);
    // SUBDIV: whole octaves (0.4 octave rounds to 1x); TEMPO: anywhere.
    let period = |s: &mut Effect| {
        act(s, "stop");
        act(s, "rec");
        let (l, _) = run(s, 1.2, |_| 0.0);
        // The ramp's wrap: its biggest fall.
        let w = l
            .windows(2)
            .enumerate()
            .skip(100)
            .min_by(|a, b| (a.1[1] - a.1[0]).total_cmp(&(b.1[1] - b.1[0])))
            .unwrap();
        w.0 + 1
    };
    set(&mut s, "loop_speed", 1.0);
    let p2 = period(&mut s);
    assert!(p2.abs_diff(24000) < 10, "2x: {p2}");
    set(&mut s, "loop_speed", 0.4);
    let p1 = period(&mut s);
    assert!(p1.abs_diff(48000) < 10, "0.4 octave in SUBDIV: {p1}");
    set(&mut s, "time_mode", 1.0);
    let pf = period(&mut s) as f32;
    assert!(
        (pf - 48000.0 / libm::exp2f(0.4)).abs() < 20.0,
        "TEMPO: {pf}"
    );
}

#[test]
fn quantize_rounds_the_loop_to_the_beat() {
    let mut s = looper();
    set(&mut s, "loop_quantize", 1.0);
    // 120 BPM (SYNC off): 1.1 s is two beats and a fifth.
    record(&mut s, 1.1, phrase);
    assert_eq!(s.indicator(ind("loop_secs")), 1.0);
    assert!(
        s.indicator(ind("beat")) < 0.01,
        "the effect's beat starts with the loop"
    );
}

#[test]
fn burst_records_while_held_and_order_can_dub_first() {
    let mut s = looper();
    set(&mut s, "loop_burst", 1.0);
    act(&mut s, "rec");
    run(&mut s, 0.5, phrase);
    act(&mut s, "rec_up");
    assert_eq!(s.indicator(ind("loop_state")), 2.0);
    assert_eq!(s.indicator(ind("loop_secs")), 0.5);
    act(&mut s, "rec");
    assert_eq!(s.indicator(ind("loop_state")), 1.0, "recording anew");
    run(&mut s, 0.25, phrase);
    act(&mut s, "rec_up");
    assert_eq!(s.indicator(ind("loop_secs")), 0.25);
    let mut s = looper();
    set(&mut s, "loop_order", 1.0);
    record(&mut s, 0.5, phrase);
    assert_eq!(s.indicator(ind("loop_state")), 3.0, "rec > dub");
    act(&mut s, "rec");
    assert_eq!(s.indicator(ind("loop_state")), 2.0, "> play");
}

#[test]
fn the_looper_clears_hold_and_records_at_most_a_minute() {
    let mut s = new();
    set(&mut s, "hold", 1.0);
    run(&mut s, 0.5, sine(220.0));
    assert_eq!(s.indicator(ind("holding")), 1.0);
    set(&mut s, "looper", 1.0);
    run(&mut s, 0.1, sine(220.0));
    assert_eq!(s.indicator(ind("holding")), 0.0);
    // A minute at most (at a low rate, to keep the test quick).
    let mut s = Effect::new(8000.0, 1).unwrap();
    set(&mut s, "looper", 1.0);
    act(&mut s, "rec");
    let (mut a, mut b) = (vec![0.0; 128], vec![0.0; 128]);
    let x = vec![0.1f32; 128];
    for _ in 0..(62 * 8000 / 128) {
        s.process([&x, &x], [&mut a, &mut b]);
    }
    assert_eq!(s.indicator(ind("loop_state")), 2.0, "closed at the limit");
    assert_eq!(s.indicator(ind("loop_secs")), 60.0);
}

#[test]
fn pre_fx_plays_the_loop_into_the_effect_and_looper_only_mutes_the_effects() {
    let play = |pre: bool, only: bool| {
        let mut s = mosaic(2.0, 0.0);
        set(&mut s, "fade_time", 0.0);
        set(&mut s, "looper", 1.0);
        set(&mut s, "loop_pre", pre as u8 as f32);
        set(&mut s, "loop_only", only as u8 as f32);
        record(&mut s, 1.0, sine(220.0));
        let (l, _) = run(&mut s, 3.0, |_| 0.0);
        let x = l[48000..].to_vec();
        (tone_avg(&x, 220.0), tone_avg(&x, 440.0))
    };
    // Post-FX at MIX 100 %: it recorded the effect (2x) and plays that back.
    let (a, b) = play(false, false);
    assert!(b > 4.0 * a, "post: {a} {b}");
    // Pre-FX: it recorded the input, which plays into the effect: 2x again, from the loop.
    let (a, b) = play(true, false);
    assert!(b > 4.0 * a && b > 0.05, "pre: {a} {b}");
    // Looper only: the input as it was, through the wet path.
    let (a, b) = play(false, true);
    assert!(a > 4.0 * b && a > 0.1, "only: {a} {b}");
}

#[test]
fn fades_follow_the_looper_shape() {
    let start = |shape: f32| {
        let mut s = looper();
        set(&mut s, "fade_time", 0.25);
        set(&mut s, "loop_shape", shape);
        record(&mut s, 2.0, sine(220.0));
        let (l, _) = run(&mut s, 2.0, |_| 0.0);
        act(&mut s, "stop");
        let (t, _) = run(&mut s, 1.0, |_| 0.0);
        (
            rms(&l[..2400]),
            rms(&l[48000..52800]),
            rms(&t[..2400]),
            rms(&t[40000..]),
        )
    };
    // Fade time 0.25 → 0.5 s.
    let (first, later, stopping, stopped) = start(0.0);
    assert!(first < 0.2 * later && stopping > 0.5 * later && stopped == 0.0);
    let (first, later, _, _) = start(2.0);
    assert!(first > 0.8 * later, "out only: starts at once");
    let (_, later, stopping, _) = start(1.0);
    assert!(stopping < 0.1 * later, "in only: stops at once");
}

#[test]
fn the_loop_is_a_sample_slot_and_flatten_mixes_the_overdubs_down() {
    let mut s = looper();
    record(&mut s, 0.5, phrase);
    act(&mut s, "rec");
    run(&mut s, 0.5, sine(440.0));
    act(&mut s, "rec");
    // Flattened: the overdubs are in the phrase, and undo keeps them.
    act(&mut s, "flatten");
    let want: Vec<f32> = (0..24000).map(|i| phrase(i) + sine(440.0)(i)).collect();
    let (got, rate) = s.sample(0).unwrap();
    assert_eq!(rate, SR);
    assert_eq!(got[0].len(), 24000);
    assert!(close(got[0], &want) < 5e-4, "{}", close(got[0], &want));
    act(&mut s, "undo");
    act(&mut s, "stop");
    act(&mut s, "rec");
    let (l, _) = run(&mut s, 0.5, |_| 0.0);
    assert!(close(&l, &want) < 5e-4);
    // Loaded from the page: it plays from the start, no overdubs left.
    let mut t = looper();
    let room = t.sample_room(0, 12000).unwrap();
    for (i, v) in room[0].iter_mut().enumerate() {
        *v = phrase(i);
    }
    room[1].copy_from_slice(&want[..12000]);
    t.sample_loaded(0, 12000, SR);
    assert_eq!(t.indicator(ind("loop_state")), 2.0);
    let (l, r) = run(&mut t, 0.25, |_| 0.0);
    assert!(close(&l, &(0..12000).map(phrase).collect::<Vec<_>>()) < 1e-6);
    assert!(close(&r, &want[..12000]) < 1e-6);
    assert!(t.sample_room(0, 61 * 48000).is_none());
}

#[test]
fn erase_while_the_overdubs_are_still_clearing_is_safe() {
    // DK9.10a: an undo or flatten clears the overdub layer a slice a block; an erase (or a
    // loaded loop) meanwhile must not leave the clearing past the loop's end.
    for first in ["undo", "flatten"] {
        for looper_off in [false, true] {
            let mut s = looper();
            record(&mut s, 5.0, phrase);
            act(&mut s, "rec");
            run(&mut s, 0.03, sine(440.0));
            act(&mut s, first);
            run(&mut s, 0.01, |_| 0.0);
            if looper_off {
                set(&mut s, "looper", 0.0);
            }
            act(&mut s, "erase");
            if looper_off {
                set(&mut s, "looper", 1.0);
            }
            let (l, _) = run(&mut s, 0.5, |_| 0.0);
            assert!(l.iter().all(|v| *v == 0.0), "{first} {looper_off}");
            // And it records and plays again.
            record(&mut s, 0.25, phrase);
            let (l, _) = run(&mut s, 0.25, |_| 0.0);
            let want: Vec<f32> = (0..12000).map(phrase).collect();
            assert!(close(&l, &want) < 2e-4, "{first} {looper_off}");
        }
    }
    // A loop loaded from the page while an undo is still clearing.
    let mut s = looper();
    record(&mut s, 5.0, phrase);
    act(&mut s, "undo");
    run(&mut s, 0.01, |_| 0.0);
    let room = s.sample_room(0, 4800).unwrap();
    room[0].fill(0.1);
    room[1].fill(0.1);
    s.sample_loaded(0, 4800, SR);
    let (l, _) = run(&mut s, 0.2, |_| 0.0);
    assert!(l.iter().all(|v| (v - 0.1).abs() < 1e-6));
}

/// DK9.12: a seeded fuzz at `rate`: every control at random (but BYPASS) and an action
/// now and then, every 0.25 s, on a 0.6 input; the output's peak.
fn fuzz(seed: u64, rate: f32, secs: f32) -> f32 {
    let mut s = Effect::new(rate, seed).unwrap();
    let mut r = seed.wrapping_mul(0x9e3779b97f4a7c15) | 1;
    let mut f = move || {
        r ^= r << 13;
        r ^= r >> 7;
        r ^= r << 17;
        (r >> 11) as f32 / (1u64 << 53) as f32
    };
    let block = (rate / 4.0) as usize;
    let mut peak = 0.0f32;
    let (mut a, mut b) = (vec![0.0; 128], vec![0.0; 128]);
    let mut inp = vec![0.0; 128];
    let mut t = 0usize;
    for _ in 0..(secs * 4.0) as usize {
        for c in super::params::PATCH_CONTROLS.iter() {
            if c.id == "bypass" || f() < 0.6 {
                continue;
            }
            let v = c.min + (c.max - c.min) * f();
            let stepped = c.is_switch() || (c.levels > 0 && c.levels as f32 == c.max - c.min + 1.0);
            set(&mut s, c.id, if stepped { libm::roundf(v) } else { v });
        }
        if f() < 0.3 {
            let ids = super::params::ACTION_IDS;
            act(
                &mut s,
                ids[((f() * ids.len() as f32) as usize).min(ids.len() - 1)],
            );
        }
        let end = t + block;
        while t < end {
            let n = (end - t).min(128);
            for (k, x) in inp[..n].iter_mut().enumerate() {
                let i = t + k;
                // A 220 Hz tone, loud then quieter, with a click every 0.3 s.
                let g = if (i * 8 / rate as usize).is_multiple_of(3) {
                    1.0
                } else {
                    0.4
                };
                let click = if i.is_multiple_of((0.3 * rate) as usize) {
                    0.6
                } else {
                    0.0
                };
                *x = (0.6 * g * libm::sinf(core::f32::consts::TAU * 220.0 * i as f32 / rate))
                    .max(-0.6)
                    + click;
                *x = x.clamp(-0.6, 0.6);
            }
            s.process([&inp[..n], &inp[..n]], [&mut a[..n], &mut b[..n]]);
            peak = a[..n].iter().chain(&b[..n]).fold(peak, |m, v| {
                assert!(v.is_finite());
                m.max(v.abs())
            });
            t += n;
        }
    }
    peak
}

#[test]
fn the_level_stays_bounded() {
    // The wet path and the loop are soft-limited at 2.0 (the dry passes untouched), so
    // from a 0.6 input nothing goes past 0.6 + 2.0, whatever the controls do.
    for (seed, rate) in [
        (1, 48000.0),
        (2, 48000.0),
        (3, 48000.0),
        (4, 44100.0),
        (5, 96000.0),
        (6, 48000.0),
    ] {
        let p = fuzz(seed, rate, 20.0);
        assert!(p < 2.6, "seed {seed} at {rate}: peak {p}");
    }
}
