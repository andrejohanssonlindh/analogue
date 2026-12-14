//! FRAY's tests. The first six are FXboard's (refs/fxboard engine/src/nodes/fray.rs), with
//! their signals, blocks and limits unchanged; FXboard's transport (ticks at 24 a beat)
//! comes from the desk transport here, one block of 64 at a time. The rest are the
//! desk's: the same seed and events give an identical render through the engine, and the
//! panel laws.

use super::*;
use crate::Engine;
use kit::Instrument;
use kit::transport::Transport;

const SR: f32 = 48000.0;
const TPF: f64 = 120.0 * 24.0 / 60.0 / SR as f64;

/// Run `x` (mono, both sides) through in 64-frame blocks from tick 0 at 120 bpm. Returns
/// the left output and the gate after each block.
fn run(f: &mut Effect, x: &[f32]) -> (Vec<f32>, Vec<u8>) {
    let mut outl = Vec::with_capacity(x.len());
    let mut gates = vec![];
    let mut tick = 0.0;
    for blk in x.chunks(64) {
        let n = blk.len();
        let (mut a, mut b) = (vec![0.0; n], vec![0.0; n]);
        f.transport(&Transport {
            bpm: 120.0,
            beat: tick / 24.0,
            running: true,
        });
        f.process([blk, blk], [&mut a, &mut b]);
        assert!(a.iter().chain(&b).all(|v| v.is_finite()));
        outl.extend_from_slice(&a);
        gates.push(f.gate());
        tick += TPF * n as f64;
    }
    (outl, gates)
}

fn fray(params: &[(usize, f32)]) -> Effect {
    let mut f = Effect::new(SR, 1).unwrap();
    // Wet only, no wobble, everything clean, unless the test says otherwise.
    for &(p, v) in &[
        (P_MIX, 1.0),
        (P_DEPTH, 0.0),
        (P_SMEAR, 0.0),
        (P_GLITCH, 0.5),
        (P_DISSOLVE, 0.5),
        (P_FILTER, 1.0),
        (P_SEED, 7.0),
    ] {
        f.set_param(p, v);
    }
    for &(p, v) in params {
        f.set_param(p, v);
    }
    f
}

fn sine(secs: f32, hz: f32) -> Vec<f32> {
    (0..(secs * SR) as usize)
        .map(|i| 0.5 * libm::sinf(2.0 * PI * hz * i as f32 / SR))
        .collect()
}

#[test]
fn chance_zero_lets_nothing_in() {
    let mut f = fray(&[(P_CHANCE, 0.0), (P_SMEAR, 0.6)]);
    let (y, _) = run(&mut f, &sine(3.0, 220.0));
    let peak = y.iter().fold(0.0f32, |m, v| m.max(v.abs()));
    assert!(peak < 1e-6, "wet peak {peak} with CHANCE at 0");
}

#[test]
fn stays_bounded_with_everything_up() {
    let mut f = fray(&[
        (P_CHANCE, 1.0),
        (P_SMEAR, 1.0),
        (P_GLITCH, 1.0),
        (P_DISSOLVE, 0.9),
        (P_DEPTH, 1.0),
        (P_RDIV, 6.0),
    ]);
    let mut s = 1u32;
    let mut x: Vec<f32> = (0..(SR * 8.0) as usize)
        .map(|_| {
            s ^= s << 13;
            s ^= s >> 17;
            s ^= s << 5;
            0.9 * (s as f32 / u32::MAX as f32 * 2.0 - 1.0)
        })
        .collect();
    x.extend(vec![0.0; (SR * 8.0) as usize]);
    let (y, _) = run(&mut f, &x);
    let peak = y.iter().fold(0.0f32, |m, v| m.max(v.abs()));
    assert!(peak < 2.5, "output reached {peak}");
    let tail = &y[y.len() - (SR as usize)..];
    assert!(tail.iter().fold(0.0f32, |m, v| m.max(v.abs())) < 2.0);
}

/// Where the loudest echo of an impulse at 0.1 s lands, in seconds after it.
fn echo_after(params: &[(usize, f32)]) -> f32 {
    // Just past noon: new sound always gets in, old (feedback) practically never.
    let mut p = vec![(P_CHANCE, 0.500_001)];
    p.extend_from_slice(params);
    let mut f = fray(&p);
    let mut x = vec![0.0; (SR * 2.5) as usize];
    let t0 = (SR * 0.1) as usize;
    x[t0] = 1.0;
    let (y, _) = run(&mut f, &x);
    let (i, _) = y
        .iter()
        .enumerate()
        .skip(t0 + 10)
        .fold(
            (0, 0.0f32),
            |b, (i, v)| if v.abs() > b.1 { (i, v.abs()) } else { b },
        );
    (i - t0) as f32 / SR
}

#[test]
fn echo_time_follows_division_and_glitch_clock() {
    // 120 bpm, quarter = 0.5 s, eighth = 0.25 s.
    let q = echo_after(&[]);
    assert!((q - 0.5).abs() < 0.002, "quarter echo at {q}");
    let e = echo_after(&[(P_DIV, 2.0)]);
    assert!((e - 0.25).abs() < 0.002, "eighth echo at {e}");
    // GLITCH 0.1 (delay clock halved): twice as long.
    let h = echo_after(&[(P_GLITCH, 0.1)]);
    assert!((h - 1.0).abs() < 0.003, "half-clock echo at {h}");
    // FREE: TIME is the quarter.
    let fr = echo_after(&[(P_SYNC, 0.0), (P_TIME, 0.3)]);
    assert!((fr - 0.3).abs() < 0.002, "free echo at {fr}");
}

#[test]
fn same_seed_same_moments_and_repeat_replays_the_bar() {
    let x = sine(8.5, 330.0);
    let bar = (2.0 * SR) as usize / 64; // blocks per bar at 120 bpm
    let p = [(P_CHANCE, 0.3), (P_RDIV, 6.0), (P_REPEAT, 1.0)];
    let (_, g1) = run(&mut fray(&p), &x);
    let (_, g2) = run(&mut fray(&p), &x);
    assert_eq!(g1, g2, "same seed, same input: same moments");
    assert!(
        g1[bar..2 * bar].iter().any(|&g| g != 0) && g1[bar..2 * bar].contains(&0),
        "some moments open, some shut"
    );
    assert_eq!(
        g1[bar..2 * bar],
        g1[2 * bar..3 * bar],
        "REPEAT 1 bar: bar 2 replays bar 1"
    );
    assert_eq!(g1[bar..2 * bar], g1[3 * bar..4 * bar]);

    let (_, free) = run(
        &mut fray(&[(P_CHANCE, 0.3), (P_RDIV, 6.0), (P_REPEAT, 0.0)]),
        &x,
    );
    assert_ne!(
        free[bar..2 * bar],
        free[2 * bar..3 * bar],
        "REPEAT off: the dice keep rolling"
    );
    let (_, other) = run(
        &mut fray(&[
            (P_CHANCE, 0.3),
            (P_RDIV, 6.0),
            (P_REPEAT, 1.0),
            (P_SEED, 8.0),
        ]),
        &x,
    );
    assert_ne!(
        g1[bar..2 * bar],
        other[bar..2 * bar],
        "another seed, other moments"
    );
}

#[test]
fn reverse_plays_backwards() {
    let mut r = Reverse::new(1 << 16);
    let mut y = vec![];
    for i in 0..12000 {
        let x = match i {
            3000 => 1.0,
            3100 => 0.5,
            _ => 0.0,
        };
        y.push(r.tick([x, x], 4800.0)[0]);
    }
    let first = y.iter().position(|v| v.abs() > 0.05).unwrap();
    let second = (first + 50..first + 150)
        .max_by(|&a, &b| y[a].abs().total_cmp(&y[b].abs()))
        .unwrap();
    assert!(first > 3100);
    assert_eq!(
        second - first,
        100,
        "the two clicks come out 100 samples apart"
    );
    assert!(
        y[first] < y[second],
        "the quieter (later) click comes out first: {} then {}",
        y[first],
        y[second]
    );
}

#[test]
fn dissolve_steps_double_the_reverse_window() {
    // Quarter at 120 bpm = 0.5 s; first step = 0.5 s, second = 1 s.
    let mut f = fray(&[(P_CHANCE, 0.6), (P_DISSOLVE, 0.55)]);
    run(&mut f, &sine(0.1, 220.0));
    assert_eq!(f.reverse_window(), 0.5 * SR);
    f.set_param(P_DISSOLVE, 0.7);
    run(&mut f, &sine(0.1, 220.0));
    assert_eq!(f.reverse_window(), 1.0 * SR);
}

// ---- The desk's. ----

/// The engine (as the host runs it) on a running transport, `blocks` of 128.
fn render(seed: f32, chance: f32, blocks: usize) -> Vec<f32> {
    let mut e = Engine::<Effect>::new(SR, 3).unwrap();
    let set = |e: &mut Engine<Effect>, id: &str, v: f32| {
        let i = Engine::<Effect>::index_of(id).unwrap();
        assert!(Instrument::set(e, i, v));
    };
    set(&mut e, "seed", seed);
    set(&mut e, "chance", chance);
    set(&mut e, "glitch", 0.9);
    set(&mut e, "dissolve", 0.8);
    set(&mut e, "rdiv", 6.0);
    let x = sine(blocks as f32 * 128.0 / SR, 220.0);
    let mut out = vec![];
    let mut beat = 0.0;
    for blk in x.chunks(128) {
        Instrument::transport(
            &mut e,
            &Transport {
                bpm: 120.0,
                beat,
                running: true,
            },
        );
        let (mut l, mut r) = ([0.0f32; 128], [0.0f32; 128]);
        e.process_audio([blk, blk], [&mut l, &mut r]);
        out.extend_from_slice(&l);
        out.extend_from_slice(&r);
        beat += 128.0 * 2.0 / SR as f64;
    }
    out
}

/// DK4.1: the same seed and events give an identical render; another seed another one.
#[test]
fn same_seed_and_events_render_identically() {
    let a = render(12345.0, 0.4, 1500);
    let b = render(12345.0, 0.4, 1500);
    assert!(a.iter().zip(&b).all(|(x, y)| x.to_bits() == y.to_bits()));
    assert!(a.iter().any(|v| v.abs() > 1e-3), "something got in");
    let c = render(54321.0, 0.4, 1500);
    assert!(a.iter().zip(&c).any(|(x, y)| x != y));
}

/// The panel laws: TIME and RATE log over FXboard's ranges, the selectors by index, the
/// switches on above half, SEED an integer.
#[test]
fn panel_values_map_to_fxboards() {
    let mut e = Engine::<Effect>::new(SR, 1).unwrap();
    let set = |e: &mut Engine<Effect>, id: &str, v: f32| {
        let i = Engine::<Effect>::index_of(id).unwrap();
        assert!(Instrument::set(e, i, v));
    };
    // Defaults are FXboard's.
    let f = e.pedal();
    assert!((f.time - 0.5).abs() < 1e-4, "TIME {}", f.time);
    assert!((f.rate - 1.0).abs() < 1e-4, "RATE {}", f.rate);
    assert_eq!((f.div, f.rdiv, f.repeat, f.shape), (5, 3, 0, 0));
    assert!(f.sync && !f.vib && !f.hp && !f.all);
    assert_eq!(f.seed, 1);
    set(&mut e, "time", 0.0);
    set(&mut e, "rate", 1.0);
    set(&mut e, "div", 2.0);
    set(&mut e, "shape", 6.0);
    set(&mut e, "vibrato", 1.0);
    set(&mut e, "ftype", 1.0);
    set(&mut e, "mixmode", 1.0);
    set(&mut e, "sync", 0.0);
    set(&mut e, "seed", 16_777_215.0);
    let f = e.pedal();
    assert!((f.time - 0.05).abs() < 1e-5);
    assert!((f.rate - 12.0).abs() < 1e-3);
    assert_eq!((f.div, f.shape), (2, SHAPE_ENV));
    assert!(!f.sync && f.vib && f.hp && f.all);
    assert_eq!(f.seed, 16_777_215);
}

/// With the transport stopped, the moments still come (the LFO runs free), and REPEAT
/// has no bar lines to start again on.
#[test]
fn a_stopped_transport_still_rolls_the_dice() {
    let mut f = fray(&[(P_CHANCE, 0.3), (P_RDIV, 6.0), (P_REPEAT, 1.0)]);
    let x = sine(4.0, 330.0);
    let mut gates = vec![];
    for blk in x.chunks(64) {
        f.transport(&Transport {
            bpm: 120.0,
            beat: 0.0,
            running: false,
        });
        let (mut a, mut b) = (vec![0.0; blk.len()], vec![0.0; blk.len()]);
        f.process([blk, blk], [&mut a, &mut b]);
        gates.push(f.gate());
    }
    assert!(gates.iter().any(|&g| g != 0) && gates.contains(&0));
}
