//! FXboard's TANGLE tests (refs/fxboard engine/src/nodes/tangle.rs), ported: the same
//! signals, lengths and bounds, through the kit's transport, actions and sample slots.
//! Then the port's own: SLOT picks where CAPTURE and CLEAR go, a capture reads out
//! through the slot's sample, and a sample from the library loads back into a slot.

use super::*;
use kit::transport::Transport;

const SR: f32 = 48000.0;

fn new() -> Effect {
    Effect::new(SR, 0).unwrap()
}

/// Run `secs` of audio through the pedal at 120 BPM (transport running), feeding
/// `input(t)`; returns the left output.
fn run(
    t: &mut Effect,
    secs: f32,
    tick: &mut f64,
    input: impl Fn(usize) -> f32,
    start: usize,
) -> Vec<f32> {
    let mut out = vec![];
    let total = (secs * SR) as usize;
    let mut done = 0;
    let tpf = 120.0 * 24.0 / 60.0 / SR as f64;
    while done < total {
        let n = (total - done).min(128);
        let inp: Vec<f32> = (0..n).map(|i| input(start + done + i)).collect();
        let mut o0 = vec![0.0; n];
        let mut o1 = vec![0.0; n];
        t.transport(&Transport {
            bpm: 120.0,
            beat: *tick / 24.0,
            running: true,
        });
        t.process([&inp, &inp], [&mut o0, &mut o1]);
        *tick += tpf * n as f64;
        out.extend_from_slice(&o0);
        done += n;
    }
    out
}

fn sine(i: usize) -> f32 {
    0.5 * (2.0 * std::f32::consts::PI * 220.0 * i as f32 / SR).sin()
}

fn slot_params(t: &mut Effect, seed: u32, weave: f32, mode: f32) {
    t.set_param(P_SLOTPARAM0 + SP_SEED, seed as f32);
    t.set_param(P_SLOTPARAM0 + SP_WEAVE, weave);
    t.set_param(P_SLOTPARAM0 + SP_MODE, mode);
}

fn rms(v: &[f32]) -> f32 {
    (v.iter().map(|x| x * x).sum::<f32>() / v.len() as f32).sqrt()
}

#[test]
fn weave_zero_is_a_seamless_loop() {
    let mut t = new();
    let mut tick = 0.0;
    t.set_param(P_MIX, 1.0);
    t.set_param(P_LENGTH, 1.0); // exactly 220 cycles: loops without a seam
    slot_params(&mut t, 7, 0.0, 1.0);
    run(&mut t, 1.5, &mut tick, sine, 0);
    t.trigger(A_CAPTURE, 0);
    let out = run(&mut t, 2.5, &mut tick, |_| 0.0, 0);
    // A plain sine never jumps more than this between samples.
    let max_step = out
        .windows(2)
        .map(|w| (w[1] - w[0]).abs())
        .fold(0.0, f32::max);
    let at = out
        .windows(2)
        .position(|w| (w[1] - w[0]).abs() == max_step)
        .unwrap();
    assert!(
        max_step < 0.02,
        "discontinuity in loop: {max_step} at {at}: {:?}",
        &out[at.saturating_sub(3)..at + 4]
    );
    // Level stays steady (no dips at slice boundaries): check 5 ms windows.
    let win = (0.005 * SR) as usize;
    let rmss: Vec<f32> = out[win..].chunks(win).map(rms).collect();
    // Slot level defaults to 0.8, so a 0.5 sine comes back at RMS ~0.28.
    let lo = rmss.iter().cloned().fold(f32::MAX, f32::min);
    let wi = rmss.iter().position(|&x| x == lo).unwrap();
    assert!(
        lo > 0.25,
        "level dipped to {lo} in window {wi} of {}",
        rmss.len()
    );
}

#[test]
fn heavy_weave_stays_finite_and_audible() {
    for mode in [0.0, 1.0] {
        let mut t = new();
        let mut tick = 0.0;
        t.set_param(P_MIX, 1.0);
        slot_params(&mut t, 12345, 1.0, mode);
        run(&mut t, 2.2, &mut tick, sine, 0);
        t.trigger(A_CAPTURE, 0);
        let out = run(&mut t, 3.0, &mut tick, |_| 0.0, 0);
        assert!(
            out.iter().all(|x| x.is_finite()),
            "non-finite output (mode {mode})"
        );
        let peak = out.iter().fold(0.0f32, |m, x| m.max(x.abs()));
        assert!(peak < 3.0, "too hot: {peak} (mode {mode})");
        assert!(rms(&out) > 0.05, "too quiet: {} (mode {mode})", rms(&out));
    }
}

#[test]
fn synced_capture_waits_for_step_and_plays() {
    let mut t = new();
    let mut tick = 0.0;
    t.set_param(P_MIX, 1.0);
    t.set_param(P_SYNC, 1.0);
    slot_params(&mut t, 3, 0.3, 1.0);
    run(&mut t, 2.2, &mut tick, sine, 0);
    t.trigger(A_CAPTURE, 0);
    assert!(t.slots[0].capture_pending);
    let out = run(&mut t, 2.0, &mut tick, |_| 0.0, 0);
    assert!(!t.slots[0].capture_pending);
    // One bar at 120 bpm = 2 s, fits in the 4 s buffer.
    assert_eq!(t.slot_len(0), (SR * 2.0) as usize);
    assert!(rms(&out) > 0.05, "synced playback silent: {}", rms(&out));
}

#[test]
fn forward_capture_records_what_comes_next() {
    let mut t = new();
    let mut tick = 0.0;
    t.set_param(P_MIX, 1.0);
    t.set_param(P_LENGTH, 1.0);
    t.set_param(P_WHEN, 1.0);
    slot_params(&mut t, 7, 0.0, 1.0);
    // Silence before the press, a sine after it: the loop must hold the sine.
    run(&mut t, 1.0, &mut tick, |_| 0.0, 0);
    t.trigger(A_CAPTURE, 0);
    assert!(t.slots[0].rec != Rec::Idle);
    run(&mut t, 1.05, &mut tick, sine, 0);
    assert!(
        t.slots[0].rec == Rec::Idle,
        "recording should end after LENGTH"
    );
    assert_eq!(t.slot_len(0), SR as usize);
    let out = run(&mut t, 1.0, &mut tick, |_| 0.0, 0);
    assert!(
        rms(&out) > 0.25,
        "forward capture didn't hold the new sound: {}",
        rms(&out)
    );
}

#[test]
fn forward_capture_stops_early_on_second_press() {
    let mut t = new();
    let mut tick = 0.0;
    t.set_param(P_LENGTH, 4.0);
    t.set_param(P_WHEN, 1.0);
    t.trigger(A_CAPTURE, 0);
    run(&mut t, 0.5, &mut tick, sine, 0);
    t.trigger(A_CAPTURE, 0);
    let len = t.slot_len(0);
    assert!((len as f32 - 0.5 * SR).abs() < 300.0, "len {len}");
}

#[test]
fn synced_forward_capture_takes_one_bar() {
    let mut t = new();
    let mut tick = 0.0;
    t.set_param(P_SYNC, 1.0);
    t.set_param(P_WHEN, 1.0);
    run(&mut t, 0.3, &mut tick, |_| 0.0, 0);
    t.trigger(A_CAPTURE, 0);
    run(&mut t, 2.5, &mut tick, sine, 0);
    assert!(t.slots[0].rec == Rec::Idle);
    assert_eq!(t.slot_len(0), (SR * 2.0) as usize);
}

#[test]
fn listen_passes_dry_at_full_mix() {
    let mut t = new();
    let mut tick = 0.0;
    t.set_param(P_MIX, 1.0);
    let quiet = run(&mut t, 0.3, &mut tick, sine, 0);
    t.set_param(P_LISTEN, 1.0);
    let heard = run(&mut t, 0.3, &mut tick, sine, 0);
    let half = |v: &[f32]| rms(&v[v.len() / 2..]);
    assert!(
        half(&quiet) < 0.01 && half(&heard) > 0.3,
        "{} {}",
        half(&quiet),
        half(&heard)
    );
}

/// FXboard's blob hand-out becomes the slot's sample and sample room.
#[test]
fn capture_goes_out_and_loads_back_identically() {
    for mode in [0.0, 1.0] {
        // Pedal A captures a sine; its slot's sample is the capture.
        let mut a = new();
        let mut tick = 0.0;
        a.set_param(P_LENGTH, 1.0);
        run(&mut a, 1.2, &mut tick, sine, 0);
        assert_eq!(a.indicator(8), 0.0);
        assert!(a.sample(0).is_none(), "an empty slot has no sample");
        a.trigger(A_CAPTURE, 0);
        assert_eq!(a.indicator(8), 1.0, "one capture into slot 1");
        assert_eq!(a.indicator(11), SR);
        let ([l, r], rate) = a.sample(0).expect("capture should be handed out");
        assert_eq!((l.len(), r.len(), rate), (SR as usize, SR as usize, SR));
        let (l, r) = (l.to_vec(), r.to_vec());

        // Two fresh pedals load it with the same pattern: identical output.
        let render = || {
            let mut t = new();
            let mut tick = 0.0;
            t.set_param(P_MIX, 1.0);
            slot_params(&mut t, 4242, 0.8, mode);
            let [dl, dr] = t.sample_room(0, l.len()).expect("room for 1 s");
            dl.copy_from_slice(&l);
            dr.copy_from_slice(&r);
            t.sample_loaded(0, l.len(), SR);
            assert_eq!(t.indicator(11), SR);
            assert_eq!(t.indicator(8), 0.0, "a load is not a capture");
            run(&mut t, 2.0, &mut tick, |_| 0.0, 0)
        };
        let x = render();
        let y = render();
        assert_eq!(
            x, y,
            "same sample + same pattern must sound the same (mode {mode})"
        );
        assert!(rms(&x) > 0.05, "loaded sample silent: {}", rms(&x));
    }
}

#[test]
fn every_cycle_repeats_exactly() {
    let mut t = new();
    let mut tick = 0.0;
    t.set_param(P_MIX, 1.0);
    t.set_param(P_LENGTH, 1.0);
    slot_params(&mut t, 99, 0.9, 0.0); // TEXTURE: grains use randomness
    run(&mut t, 1.2, &mut tick, sine, 0);
    t.trigger(A_CAPTURE, 0);
    let out = run(&mut t, 3.5, &mut tick, |_| 0.0, 0);
    let n = SR as usize; // one cycle = the 1 s capture
    // Compare cycle 2 with cycle 3 (cycle 1 starts with no grains from before it).
    let (c2, c3) = (
        &out[n + 2000..2 * n - 2000],
        &out[2 * n + 2000..3 * n - 2000],
    );
    let diff = c2
        .iter()
        .zip(c3)
        .map(|(a, b)| (a - b).abs())
        .fold(0.0, f32::max);
    assert!(diff < 1e-4, "cycles differ by {diff}");
}

#[test]
fn pause_silences_and_play_resumes() {
    let mut t = new();
    let mut tick = 0.0;
    t.set_param(P_MIX, 1.0);
    t.set_param(P_LENGTH, 1.0);
    slot_params(&mut t, 7, 0.0, 1.0);
    run(&mut t, 1.2, &mut tick, sine, 0);
    t.trigger(A_CAPTURE, 0);
    run(&mut t, 0.5, &mut tick, |_| 0.0, 0);
    t.set_param(P_PLAY, 0.0);
    let paused = run(&mut t, 1.0, &mut tick, |_| 0.0, 0);
    let tail = &paused[(0.3 * SR) as usize..];
    assert!(
        tail.iter().all(|x| x.abs() < 1e-3),
        "still sounding while paused"
    );
    t.set_param(P_PLAY, 1.0);
    let on = run(&mut t, 0.5, &mut tick, |_| 0.0, 0);
    assert!(rms(&on) > 0.2, "didn't resume: {}", rms(&on));
}

#[test]
fn weave_shapes_envelopes_only_above_zero() {
    let mut flat = Slot::new(16, 4242);
    flat.weave = 0.0;
    flat.generate();
    assert!(
        flat.steps
            .iter()
            .all(|s| s.att == 0.0 && s.dec == 0.0 && s.skew == 0.5)
    );
    let mut wild = Slot::new(16, 4242);
    wild.weave = 1.0;
    wild.generate();
    assert!(
        wild.steps.iter().any(|s| s.att > 0.0),
        "no attacks at full WEAVE"
    );
    assert!(
        wild.steps.iter().any(|s| s.dec > 0.0),
        "no decays at full WEAVE"
    );
}

#[test]
fn envelopes_leave_the_rest_of_a_saved_pattern_alone() {
    // (pos bits, semis bits, ratchet) per step for seed 4242 at WEAVE 0.8, computed
    // with FXboard's code from before envelopes existed. Saved history entries must
    // keep producing exactly these (FXboard's numbers, unchanged).
    let before: [(u32, u32, u8); 16] = [
        (1056964608, 1088421888, 1),
        (1056964608, 1088421888, 1),
        (1040187392, 0, 4),
        (1051111170, 1084227584, 2),
        (1061410044, 1077936128, 2),
        (1058406445, 0, 1),
        (1050673152, 0, 1),
        (1054867456, 1088421888, 2),
        (1060299187, 1092616192, 1),
        (1056520256, 0, 1),
        (1059061760, 0, 1),
        (1058416906, 1088421888, 4),
        (1062207488, 0, 3),
        (1034215400, 3231711232, 1),
        (1059759263, 3242196992, 1),
        (1025772736, 0, 1),
    ];
    let mut s = Slot::new(16, 4242);
    s.weave = 0.8;
    s.generate();
    let now: Vec<(u32, u32, u8)> = s
        .steps
        .iter()
        .map(|x| (x.pos.to_bits(), x.semis.to_bits(), x.ratchet))
        .collect();
    assert_eq!(now, before.to_vec());
}

#[test]
fn same_seed_same_pattern() {
    let mut a = Slot::new(16, 99);
    let mut b = Slot::new(16, 99);
    a.weave = 0.7;
    b.weave = 0.7;
    a.generate();
    b.generate();
    for i in 0..STEPS {
        assert_eq!(a.steps[i].pos, b.steps[i].pos);
        assert_eq!(a.steps[i].semis, b.steps[i].semis);
    }
}

// --- The port's own ---

/// Kit controls reach FXboard's parameters: SLOT picks where CAPTURE and CLEAR go, and
/// a slot's hidden seed, weave, mode and pitch set its pattern.
#[test]
fn slot_control_picks_the_slot_and_hidden_values_set_its_pattern() {
    let mut t = new();
    let ctl = |id: &str| {
        params::PATCH_CONTROLS
            .iter()
            .position(|c| c.id == id)
            .unwrap()
    };
    let mut tick = 0.0;
    t.set(ctl("slot"), 2.0);
    t.set(ctl("s3_seed"), 4242.0);
    t.set(ctl("s3_weave"), 0.8);
    run(&mut t, 1.2, &mut tick, sine, 0);
    t.action(0); // CAPTURE
    assert_eq!((t.slot_len(0), t.slot_len(1)), (0, 0));
    assert_eq!(
        t.slot_len(2),
        (2.0 * SR) as usize,
        "LENGTH's default is 2 s"
    );
    assert_eq!(t.indicator(5), 1.0, "slot 3 playing");
    assert_eq!(t.indicator(10), 1.0);
    let mut s = Slot::new(16, 4242);
    s.weave = 0.8;
    s.generate();
    assert_eq!(t.steps(2), s.steps, "slot 3 plays seed 4242 at WEAVE 0.8");
    // The visible WEAVE is the face's: it does not touch a slot.
    t.set(ctl("weave"), 0.3);
    assert_eq!(t.steps(2), s.steps);
    t.action(1); // CLEAR
    assert_eq!((t.slot_len(2), t.indicator(5)), (0, 0.0));
    // LENGTH and RATE are FXboard's log ranges, 0.25 to 4.
    t.set(ctl("length"), 0.5);
    assert!((t.length - 1.0).abs() < 1e-6);
    t.set(ctl("rate"), 1.0);
    assert!((t.rate - 4.0).abs() < 1e-5);
}

/// A sample longer than a slot holds is refused; a load plays from the top and cancels a
/// forward recording into that slot.
#[test]
fn a_slot_takes_up_to_four_seconds_and_a_load_starts_from_the_top() {
    let mut t = new();
    assert!(t.sample_room(0, capacity(SR) + 1).is_none());
    assert!(t.sample_room(3, 100).is_none(), "three slots");
    t.set_param(P_WHEN, 1.0);
    t.trigger(A_CAPTURE, 1);
    assert_eq!(t.indicator(4), 3.0, "slot 2 recording forward");
    let n = (4.0 * SR) as usize;
    let [l, r] = t.sample_room(1, n).unwrap();
    l.fill(0.25);
    r.fill(-0.25);
    t.sample_loaded(1, n, SR);
    assert_eq!((t.indicator(4), t.indicator(12)), (1.0, n as f32));
    let ([sl, sr], _) = t.sample(1).unwrap();
    assert!(sl.iter().all(|&x| x == 0.25) && sr.iter().all(|&x| x == -0.25));
    // Too short to play: ignored.
    t.sample_room(0, 10).unwrap();
    t.sample_loaded(0, 10, SR);
    assert_eq!(t.indicator(3), 0.0);
}
