use super::*;
use crate::tape::A_REC;
use kit::Instrument;
use kit::transport::Transport;

const SR: f32 = 48000.0;

/// Run `frames` at 120 BPM from `tick` (running, or stopped) in blocks of up to 128.
/// Port p's input is `1000 × (p + 1) + the running frame` on the left and its negative on
/// the right, so a ring shows both whose input it holds and where the take began. Returns
/// the outputs.
fn run(
    e: &mut Effect,
    tick: &mut f64,
    t0: &mut u32,
    frames: usize,
    running: bool,
) -> (Vec<f32>, Vec<f32>) {
    let mut done = 0;
    let (mut ol, mut or) = (Vec::new(), Vec::new());
    while done < frames {
        let n = (frames - done).min(128);
        let ins: Vec<[Vec<f32>; 2]> = (0..PORTS)
            .map(|p| {
                let l: Vec<f32> = (0..n)
                    .map(|i| 1000.0 * (p + 1) as f32 + (*t0 + i as u32) as f32)
                    .collect();
                let r = l.iter().map(|x| -x).collect();
                [l, r]
            })
            .collect();
        let ports: Vec<[&[f32]; 2]> = ins.iter().map(|[l, r]| [&l[..], &r[..]]).collect();
        let (mut a, mut b) = (vec![0.0; n], vec![0.0; n]);
        e.transport(&Transport {
            bpm: 120.0,
            beat: *tick / 24.0,
            running,
        });
        e.process_ports(&ports, [&mut a, &mut b]);
        ol.extend(a);
        or.extend(b);
        if running {
            *tick += 120.0 * 24.0 / 60.0 / SR as f64 * n as f64;
        }
        *t0 += n as u32;
        done += n;
    }
    (ol, or)
}

#[test]
fn every_port_is_recorded_apart_and_from_the_same_frame() {
    let mut e = Effect::new(SR, 0).unwrap();
    e.set_param(P_BARS, 1.0); // 1 bar, SYNC on
    let (mut tick, mut t0) = (0.0, 0);
    run(&mut e, &mut tick, &mut t0, 1000, false);
    e.trigger(A_REC);
    assert_eq!(e.indicator(0), 1.0, "armed");
    // PLAY from beat 0 starts the take on the first frame of the block.
    let start = t0;
    run(&mut e, &mut tick, &mut t0, 2 * 96000 + 500, true);
    assert_eq!(e.indicator(0), 0.0, "a 1-bar take ends by itself");
    assert_eq!(e.indicator(2), 1.0, "one take finished");
    assert_eq!(
        e.indicator(4),
        96000.0,
        "1 bar at 120 BPM is 2 s to a frame"
    );
    let cap = e.sample(0).unwrap().0[0].len();
    assert_eq!(cap, (SR * RING_SECONDS) as usize);
    for p in 0..PORTS {
        let ([l, r], rate) = e.sample(p).unwrap();
        assert_eq!(rate, SR);
        // Frame k of the take is at k mod the ring's length (2 s fit in the 5 s ring).
        for k in [0, 1, 48000, 95999] {
            let want = 1000.0 * (p + 1) as f32 + (start as usize + k) as f32;
            assert_eq!(l[k % cap], want, "port {p}, frame {k}");
            assert_eq!(r[k % cap], -want, "port {p}, frame {k}");
        }
    }
    assert!(e.sample(PORTS).is_none());
}

#[test]
fn the_output_is_the_sum_of_the_ports() {
    let mut e = Effect::new(SR, 0).unwrap();
    let (mut tick, mut t0) = (0.0, 0);
    let (l, r) = run(&mut e, &mut tick, &mut t0, 300, false);
    for (i, (&a, &b)) in l.iter().zip(&r).enumerate() {
        let want: f32 = (0..PORTS).map(|p| 1000.0 * (p + 1) as f32 + i as f32).sum();
        assert_eq!(a, want);
        assert_eq!(b, -want);
    }
}

#[test]
fn a_free_open_take_runs_until_rec_on_every_port() {
    let mut e = Effect::new(SR, 0).unwrap();
    e.set_param(P_SYNC, 0.0);
    let (mut tick, mut t0) = (0.0, 0);
    run(&mut e, &mut tick, &mut t0, 200, false);
    e.trigger(A_REC);
    assert_eq!(e.indicator(0), 2.0, "FREE starts at once");
    run(&mut e, &mut tick, &mut t0, 1000, false);
    e.trigger(A_REC);
    assert_eq!(
        (e.indicator(2), e.indicator(3), e.indicator(4)),
        (1.0, 1.0, 1000.0)
    );
    for p in 0..PORTS {
        let ([l, _], _) = e.sample(p).unwrap();
        assert_eq!(l[0], 1000.0 * (p + 1) as f32 + 200.0);
        assert_eq!(l[999], 1000.0 * (p + 1) as f32 + 1199.0);
    }
}

#[test]
fn a_peak_per_port_and_through_the_kit_missing_ports_are_silence() {
    let mut e = Reel::new(SR, 0).unwrap();
    assert_eq!(<Reel as Instrument>::AUDIO_IN, 2 * PORTS);
    let n = 128;
    let a = vec![0.5f32; n];
    let b = vec![-0.25f32; n];
    let (mut l, mut r) = (vec![0.0; n], vec![0.0; n]);
    // Two ports given (the second one's right side short): the rest are silence.
    e.process_ports(&[[&a, &a], [&b, &b[..10]]], [&mut l, &mut r]);
    assert!(l.iter().all(|&x| x == 0.25));
    assert!(r.iter().all(|&x| x == 0.5));
    // The meters move before REC (levels are set before a take): the louder side of each.
    assert!(
        (e.indicator(5) - 0.5).abs() < 1e-6,
        "port 1 peak {}",
        e.indicator(5)
    );
    assert!(
        (e.indicator(6) - 0.25).abs() < 1e-6,
        "port 2 peak {}",
        e.indicator(6)
    );
    assert_eq!(e.indicator(4), 0.0, "nothing recorded yet");
    // FREE take: peaks follow each port while recording too.
    let sync = <Reel as Instrument>::PATCH
        .iter()
        .position(|c| c.id == "sync")
        .unwrap();
    e.set(sync, 0.0);
    e.set(<Reel as Instrument>::PATCH.len(), 1.0); // REC
    e.process_ports(&[[&a, &a], [&b, &b]], [&mut l, &mut r]);
    assert!(
        (e.indicator(5) - 0.5).abs() < 1e-6,
        "port 1 peak {}",
        e.indicator(5)
    );
    assert!(
        (e.indicator(6) - 0.25).abs() < 1e-6,
        "port 2 peak {}",
        e.indicator(6)
    );
    assert_eq!(e.indicator(7), 0.0, "port 3 silent");
    assert_eq!(e.indicator(4), 128.0);
}
