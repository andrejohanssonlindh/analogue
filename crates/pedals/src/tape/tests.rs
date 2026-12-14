use super::*;
use kit::Instrument;
use kit::transport::Transport;

const SR: f32 = 48000.0;

/// Ticks a frame at 120 BPM (FXboard's clock: 24 a beat).
fn tpf(bpm: f64) -> f64 {
    bpm * 24.0 / 60.0 / SR as f64
}

/// Run `frames` at `bpm` from `tick` (running, or stopped), in blocks of up to 128;
/// the input is the running frame count `t0..` on both sides, so a take shows where it
/// began. Checks the audio passes straight through.
fn run(t: &mut Effect, tick: &mut f64, t0: &mut u32, frames: usize, bpm: f64, running: bool) {
    let mut done = 0;
    while done < frames {
        let n = (frames - done).min(128);
        let x: Vec<f32> = (0..n).map(|i| (*t0 + i as u32) as f32).collect();
        let (mut a, mut b) = (vec![0.0; n], vec![0.0; n]);
        t.transport(&Transport {
            bpm: bpm as f32,
            beat: *tick / 24.0,
            running,
        });
        t.process([&x, &x], [&mut a, &mut b]);
        assert_eq!(a, x, "TAPE must pass audio through");
        assert_eq!(b, x, "TAPE must pass audio through");
        if running {
            *tick += tpf(bpm) * n as f64;
        }
        *t0 += n as u32;
        done += n;
    }
}

fn take(t: &Effect) -> (u32, usize, u32) {
    // (takes finished, frames in the current or last take, its number)
    (
        t.indicator(4) as u32,
        t.indicator(6) as usize,
        t.indicator(5) as u32,
    )
}

#[test]
fn clock_take_starts_on_the_bar_and_lasts_two_bars() {
    let mut t = Effect::new(SR, 0).unwrap();
    t.set_param(P_SYNC, 1.0);
    t.set_param(P_BARS, 2.0); // 2 bars
    let (mut tick, mut t0) = (30.0, 0); // part-way into bar 0
    run(&mut t, &mut tick, &mut t0, 1000, 120.0, true);
    t.trigger(A_REC);
    assert_eq!(t.indicator(0), 1.0, "armed");
    run(&mut t, &mut tick, &mut t0, (SR * 7.0) as usize, 120.0, true);
    assert_eq!(t.indicator(0), 0.0, "stopped by itself");
    // Two bars at 120 bpm = 4 s, within a frame of rounding (FXboard: 2).
    let (done, n, no) = take(&t);
    assert_eq!((done, no), (1, 1));
    assert!(
        (n as i64 - (SR * 4.0) as i64).abs() <= 1,
        "take was {n} frames"
    );
    // It began on the bar line: bar 1 starts 66 ticks = 66 000 frames after tick 30.
    let ([l, _], rate) = t.sample(0).unwrap();
    assert_eq!(rate, SR);
    assert!((l[0] - 66_000.0).abs() <= 1.0, "began at frame {}", l[0]);
    assert!(
        (1..n).all(|i| l[i] == l[0] + i as f32),
        "frames in order, none lost"
    );
}

#[test]
fn free_open_take_runs_until_pressed_again() {
    let mut t = Effect::new(SR, 0).unwrap();
    t.set_param(P_SYNC, 0.0);
    let (mut tick, mut t0) = (0.0, 0);
    t.trigger(A_REC);
    assert_eq!(t.indicator(0), 2.0, "recording at once");
    run(&mut t, &mut tick, &mut t0, 30000, 120.0, true);
    t.trigger(A_REC);
    run(&mut t, &mut tick, &mut t0, 1000, 120.0, true);
    assert_eq!(take(&t), (1, 30000, 1));
    assert_eq!(t.indicator(0), 0.0);
    let ([l, r], _) = t.sample(0).unwrap();
    assert_eq!((l[0], l[29999], r[29999]), (0.0, 29999.0, 29999.0));
}

#[test]
fn a_free_bar_at_120_bpm_is_two_seconds_to_the_frame() {
    for sr in [44_100.0f32, 48_000.0, 96_000.0] {
        let mut t = Effect::new(sr, 0).unwrap();
        t.set_param(P_SYNC, 0.0);
        t.set_param(P_BARS, 1.0);
        let (mut tick, mut t0) = (0.0, 0);
        t.transport(&Transport {
            bpm: 120.0,
            beat: 0.0,
            running: false,
        });
        t.trigger(A_REC);
        run(
            &mut t,
            &mut tick,
            &mut t0,
            (sr * 3.0) as usize,
            120.0,
            false,
        );
        assert_eq!(take(&t), (1, (sr * 2.0) as usize, 1), "{sr}");
    }
}

#[test]
fn armed_waits_for_a_running_transport_then_the_bar() {
    let mut t = Effect::new(SR, 0).unwrap();
    let (mut tick, mut t0) = (0.0, 0);
    t.trigger(A_REC);
    run(&mut t, &mut tick, &mut t0, 48_000, 120.0, false);
    assert_eq!((t.indicator(0), take(&t)), (1.0, (0, 0, 0)), "still armed");
    // REC again while armed: disarmed.
    t.trigger(A_REC);
    assert_eq!(t.indicator(0), 0.0);
    t.trigger(A_REC);
    run(&mut t, &mut tick, &mut t0, 1000, 120.0, true);
    assert_eq!(t.indicator(0), 2.0, "started on the first bar line it saw");
}

#[test]
fn rec_during_a_clocked_open_take_ends_it_at_the_next_bar_line() {
    let mut t = Effect::new(SR, 0).unwrap();
    let (mut tick, mut t0) = (0.0, 0);
    t.trigger(A_REC);
    run(&mut t, &mut tick, &mut t0, 100_000, 120.0, true); // into bar 1
    t.trigger(A_REC);
    assert_eq!(t.indicator(0), 3.0, "recording, ending at the bar");
    run(&mut t, &mut tick, &mut t0, 200_000, 120.0, true);
    assert_eq!(t.indicator(0), 0.0);
    // Started on bar 0's line (frame 0 of a running transport), ended at bar 2's: 2 bars.
    let (_, n, _) = take(&t);
    assert!((n as i64 - 192_000).abs() <= 1, "{n}");
}

#[test]
fn a_take_longer_than_the_ring_keeps_its_latest_frames_in_place() {
    let mut t = Effect::new(SR, 0).unwrap();
    t.set_param(P_SYNC, 0.0);
    let cap = t.sample(0).map(|(s, _)| s[0].len());
    assert_eq!(cap, None, "nothing recorded yet");
    let (mut tick, mut t0) = (0.0, 0);
    t.trigger(A_REC);
    let n = RING_SECONDS as usize * SR as usize + 5000;
    run(&mut t, &mut tick, &mut t0, n, 120.0, true);
    let ([l, _], _) = t.sample(0).unwrap();
    let cap = l.len();
    assert_eq!(cap, RING_SECONDS as usize * SR as usize);
    // Frame k of the take sits at k mod cap.
    for k in [n - 1, n - 4999, cap, 5000] {
        assert_eq!(l[k % cap], k as f32, "frame {k}");
    }
    assert_eq!(t.indicator(6) as usize, n);
    assert!((t.indicator(1) - n as f32 / SR).abs() < 1e-3);
}

#[test]
fn the_engine_has_no_bypass_and_rec_is_an_action() {
    let ids: Vec<_> = (0..Tape::param_count())
        .map(|i| Tape::param_id(i).unwrap())
        .collect();
    assert_eq!(ids, ["sync", "bars", "rec"]);
    let mut e = Tape::new(SR, 0).unwrap();
    assert!(Tape::is_action(2));
    assert!(e.set(2, 1.0));
    assert_eq!(e.indicator(0), 1.0, "REC armed the default (SYNC on) TAPE");
    assert!(!e.bypassed());
    assert_eq!(<Tape as Instrument>::SAMPLES, &["take"]);
}

/// Verifier DK4 (blocking 1): PLAY, STOP inside bar 1, arm, PLAY from beat 0: the take
/// starts on PLAY's downbeat, not a bar later.
#[test]
fn an_armed_take_starts_on_plays_downbeat_after_a_stop_in_bar_one() {
    let mut t = Effect::new(SR, 0).unwrap();
    t.set_param(P_BARS, 1.0);
    let (mut tick, mut t0) = (0.0, 0);
    run(&mut t, &mut tick, &mut t0, 48_000, 120.0, true); // PLAY 1 s (beat 2)
    run(&mut t, &mut tick, &mut t0, 4_800, 120.0, false); // STOP
    t.trigger(A_REC);
    assert_eq!(t.indicator(0), 1.0, "armed");
    let start = t0;
    tick = 0.0; // PLAY: START from beat 0
    run(&mut t, &mut tick, &mut t0, 128, 120.0, true);
    assert_eq!(t.indicator(0), 2.0, "recording from the downbeat");
    run(&mut t, &mut tick, &mut t0, 120_000, 120.0, true);
    let ([l, _], _) = t.sample(0).unwrap();
    assert_eq!(l[0], start as f32, "began on the first frame after PLAY");
    assert_eq!(take(&t), (1, 96_000, 1));
}

/// CONTINUE (the beat goes on from where it stopped) is not a downbeat: an armed take
/// waits for the next bar line.
#[test]
fn after_continue_an_armed_take_waits_for_the_next_bar_line() {
    let mut t = Effect::new(SR, 0).unwrap();
    let (mut tick, mut t0) = (0.0, 0);
    run(&mut t, &mut tick, &mut t0, 48_000, 120.0, true); // beat 2 of bar 0
    run(&mut t, &mut tick, &mut t0, 4_800, 120.0, false);
    t.trigger(A_REC);
    let at = t0;
    run(&mut t, &mut tick, &mut t0, 60_000, 120.0, true); // CONTINUE
    assert_eq!(t.indicator(0), 2.0);
    let ([l, _], _) = t.sample(0).unwrap();
    assert!(
        (l[0] - (at + 48_000) as f32).abs() <= 1.0,
        "began at bar 1: {}",
        l[0]
    );
}

/// Verifier DK4 (blocking 2): a synced take ends when the transport stops, and REC while
/// it is stopped ends a take at once; nothing runs on into the next PLAY.
#[test]
fn a_synced_take_ends_when_the_transport_stops() {
    let mut t = Effect::new(SR, 0).unwrap();
    let (mut tick, mut t0) = (0.0, 0);
    t.trigger(A_REC);
    run(&mut t, &mut tick, &mut t0, 3 * 48_000, 120.0, true);
    assert_eq!(t.indicator(0), 2.0);
    run(&mut t, &mut tick, &mut t0, 1_000, 120.0, false); // STOP
    assert_eq!(t.indicator(0), 0.0, "ended with the transport");
    assert_eq!(take(&t), (1, 3 * 48_000, 1));
    t.trigger(A_REC);
    tick = 0.0;
    run(&mut t, &mut tick, &mut t0, 10 * 48_000, 120.0, true);
    assert_eq!(take(&t).0, 1, "the old take did not come back");
}

/// FREE takes do not care about the transport.
#[test]
fn a_free_take_runs_on_through_a_stop() {
    let mut t = Effect::new(SR, 0).unwrap();
    t.set_param(P_SYNC, 0.0);
    let (mut tick, mut t0) = (0.0, 0);
    t.trigger(A_REC);
    run(&mut t, &mut tick, &mut t0, 10_000, 120.0, true);
    run(&mut t, &mut tick, &mut t0, 10_000, 120.0, false);
    assert_eq!(t.indicator(0), 2.0);
    t.trigger(A_REC);
    assert_eq!(take(&t), (1, 20_000, 1));
}

/// Verifier DK4 re-run (blocking): the transport jumps while it runs (MIDI START during
/// play, a DAW's loop or song position). Armed in bar 0, START while running: the take
/// starts on the new downbeat.
#[test]
fn start_while_running_is_a_downbeat_for_an_armed_take() {
    let mut t = Effect::new(SR, 0).unwrap();
    t.set_param(P_BARS, 1.0);
    let (mut tick, mut t0) = (0.0, 0);
    run(&mut t, &mut tick, &mut t0, 48_000, 120.0, true); // beat 2 of bar 0
    t.trigger(A_REC);
    tick = 0.0; // START, still running
    let at = t0;
    run(&mut t, &mut tick, &mut t0, 128, 120.0, true);
    assert_eq!(t.indicator(0), 2.0, "recording from the new downbeat");
    run(&mut t, &mut tick, &mut t0, 100_000, 120.0, true);
    let ([l, _], _) = t.sample(0).unwrap();
    assert_eq!(l[0], at as f32);
    assert_eq!(take(&t), (1, 96_000, 1));
}

/// A DAW looping 4 bars, TAPE set to 4 bars: the loop's jump back onto bar 1 is the
/// fourth bar line, so the take is exactly the 4 bars.
#[test]
fn a_four_bar_take_in_a_four_bar_loop_ends_at_the_loop() {
    let mut t = Effect::new(SR, 0).unwrap();
    t.set_param(P_BARS, 3.0); // 4 bars
    let (mut tick, mut t0) = (0.0, 0);
    t.trigger(A_REC);
    for _ in 0..3 {
        run(&mut t, &mut tick, &mut t0, 4 * 96_000, 120.0, true);
        tick = 0.0; // the loop
    }
    assert_eq!(take(&t), (1, 4 * 96_000, 1), "one 4-bar take, then idle");
    assert_eq!(t.indicator(0), 0.0);
}

/// REC during a clocked open take ends it at the next bar line; a START before then is
/// that bar line.
#[test]
fn start_while_running_ends_a_take_waiting_for_its_bar_line() {
    let mut t = Effect::new(SR, 0).unwrap();
    let (mut tick, mut t0) = (0.0, 0);
    t.trigger(A_REC);
    run(&mut t, &mut tick, &mut t0, 4 * 96_000 + 30_000, 120.0, true);
    t.trigger(A_REC);
    assert_eq!(t.indicator(0), 3.0);
    tick = 0.0;
    run(&mut t, &mut tick, &mut t0, 128, 120.0, true);
    assert_eq!(take(&t), (1, 4 * 96_000 + 30_000, 1));
}

/// A clock that steps back a little (a MIDI clock estimate past the next tick, then the
/// tick) does not count a bar line twice.
#[test]
fn a_small_step_back_does_not_count_a_bar_line_twice() {
    let mut t = Effect::new(SR, 0).unwrap();
    t.set_param(P_BARS, 2.0); // 2 bars
    let (mut tick, mut t0) = (0.0, 0);
    t.trigger(A_REC);
    run(&mut t, &mut tick, &mut t0, 96_000 + 256, 120.0, true); // just past bar line 1
    tick -= 0.5; // the clock steps back half a tick, behind the line
    run(&mut t, &mut tick, &mut t0, 2 * 96_000, 120.0, true);
    let n = take(&t).1 as i64;
    assert_eq!(take(&t).0, 1);
    assert!(
        (n - (2 * 96_000 + 500)).abs() <= 1,
        "2 bars plus the half tick replayed: {n}"
    );
}

/// REC while the transport is stopped ends a synced open take at once (a FREE take
/// switched to SYNC while stopped).
#[test]
fn rec_while_stopped_ends_a_synced_take_at_once() {
    let mut t = Effect::new(SR, 0).unwrap();
    t.set_param(P_SYNC, 0.0);
    let (mut tick, mut t0) = (0.0, 0);
    run(&mut t, &mut tick, &mut t0, 1_000, 120.0, false);
    t.trigger(A_REC);
    run(&mut t, &mut tick, &mut t0, 5_000, 120.0, false);
    t.set_param(P_SYNC, 1.0);
    t.trigger(A_REC);
    assert_eq!(t.indicator(0), 0.0);
    assert_eq!(take(&t), (1, 5_000, 1));
}

/// Verifier DK4 (second re-run, blocking): MIDI clock after a browser stall. The beat
/// holds just short of a bar line, then the waiting ticks arrive at once and it jumps
/// past the line: that bar line still counts, once, for both the start and the end.
#[test]
fn a_clock_burst_across_a_bar_line_counts_it_once() {
    let mut t = Effect::new(SR, 0).unwrap();
    t.set_param(P_BARS, 1.0);
    let (mut tick, mut t0) = (0.0, 0);
    run(&mut t, &mut tick, &mut t0, 48_000, 120.0, true); // beat 2
    t.trigger(A_REC);
    run(&mut t, &mut tick, &mut t0, 48_000 - 5_000, 120.0, true); // 5 ticks before bar 1
    for _ in 0..40 {
        // A stall: the clock holds (each block is told the same beat).
        let h = tick;
        run(&mut t, &mut tick, &mut t0, 128, 120.0, true);
        tick = h;
    }
    assert_eq!(t.indicator(0), 1.0, "still armed during the stall");
    tick = 96.0 + 3.0; // the burst: 3 ticks past bar line 1
    run(&mut t, &mut tick, &mut t0, 128, 120.0, true);
    assert_eq!(
        t.indicator(0),
        2.0,
        "started on the bar line the burst crossed"
    );
    run(
        &mut t,
        &mut tick,
        &mut t0,
        96_000 - 3_000 - 1_000,
        120.0,
        true,
    ); // 1 ms before bar 2
    for _ in 0..40 {
        let h = tick;
        run(&mut t, &mut tick, &mut t0, 128, 120.0, true);
        tick = h;
    }
    assert_eq!(t.indicator(0), 2.0);
    tick = 192.0 + 3.0;
    run(&mut t, &mut tick, &mut t0, 128, 120.0, true);
    assert_eq!(
        t.indicator(0),
        0.0,
        "ended on bar line 2, crossed by the burst"
    );
    assert_eq!(take(&t).0, 1);
}
