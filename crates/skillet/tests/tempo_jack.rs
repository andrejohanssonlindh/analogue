//! S3.4: the TEMPO jack's four modes [SM p.56], its range option, clock priority
//! (analog > MIDI > internal) and pre-arm [SM p.41]. Steps are counted by the
//! sequencer's plays (a step that follows a held gate in the same sample shows no rise
//! at the GATE output); ratchets are read as GATE rises.

use kit::Instrument;
use skillet::Engine;
use skillet::jacks;
use skillet::seq::{Source, TempoMode};

const FS: f32 = 48_000.0;
/// Setting indices (Engine::SETTINGS).
const MODE: usize = 3;
const PPQN: usize = 4;
const UNIPOLAR: usize = 5;

fn engine(mode: TempoMode) -> Engine {
    let mut e = Engine::new(FS, 5);
    e.memory_mut().active.set_end(4);
    let mut s: Vec<f32> = (0..Engine::SETTINGS.len()).map(|k| e.setting(k)).collect();
    s[MODE] = mode.index();
    e.set_settings(&s);
    e
}

fn setting(e: &mut Engine, k: usize, v: f32) {
    let mut s: Vec<f32> = (0..Engine::SETTINGS.len()).map(|k| e.setting(k)).collect();
    s[k] = v;
    e.set_settings(&s);
}

fn tempo_v(e: &mut Engine, v: f32) {
    e.set_jack_external(jacks::IN_TEMPO, Some(v));
}

fn press(e: &mut Engine, id: &str) {
    e.set(id, 1.0);
    e.set(id, 0.0);
}

/// Renders `n` samples; appends the sample of each step that starts (twice if two start
/// in one sample). `was` is the GATE output's last state, for `rises`.
fn run(e: &mut Engine, n: usize, t: &mut usize, was: &mut bool, out: &mut Vec<usize>) {
    let mut s = [0.0f32; 1];
    for _ in 0..n {
        let before = e.sequencer().plays();
        e.process(&mut s);
        for _ in before..e.sequencer().plays() {
            out.push(*t);
        }
        *was = e.outputs()[jacks::OUT_GATE] > 2.5;
        *t += 1;
    }
}

/// Renders `n` samples; appends the samples where the GATE output rises.
fn rises(e: &mut Engine, n: usize, t: &mut usize, was: &mut bool, out: &mut Vec<usize>) {
    let mut s = [0.0f32; 1];
    for _ in 0..n {
        e.process(&mut s);
        let g = e.outputs()[jacks::OUT_GATE] > 2.5;
        if g && !*was {
            out.push(*t);
        }
        *was = g;
        *t += 1;
    }
}

/// Pulses at the TEMPO jack: `count` 5 V pulses, 100 samples high, every `period`.
fn pulses(
    e: &mut Engine,
    count: usize,
    period: usize,
    t: &mut usize,
    was: &mut bool,
) -> (Vec<usize>, Vec<usize>) {
    let mut at = Vec::new();
    let mut r = Vec::new();
    for _ in 0..count {
        at.push(*t);
        tempo_v(e, 5.0);
        run(e, 100, t, was, &mut r);
        tempo_v(e, 0.0);
        run(e, period - 100, t, was, &mut r);
    }
    (at, r)
}

fn intervals(r: &[usize]) -> Vec<usize> {
    r.windows(2).map(|w| w[1] - w[0]).collect()
}

#[test]
fn tempo_cv_spans_the_range_from_the_centre() {
    for (unipolar, v_lo, v_hi) in [(false, -5.0, 5.0), (true, 0.0, 5.0)] {
        for (v, bpm) in [(v_lo, 20.0), (v_hi, 300.0)] {
            let mut e = engine(TempoMode::Cv);
            setting(&mut e, UNIPOLAR, f32::from(u8::from(unipolar)));
            e.set("tempo", 5.0);
            tempo_v(&mut e, v);
            press(&mut e, "run_stop");
            let (mut t, mut was, mut r) = (0, false, Vec::new());
            let period = f64::from(FS) * 60.0 / bpm / 4.0;
            run(&mut e, (period * 3.5) as usize, &mut t, &mut was, &mut r);
            for d in intervals(&r) {
                assert!((d as f64 - period).abs() <= 1.0, "{unipolar} {v} V: {r:?}");
            }
        }
    }
    // Unpatched, a unipolar range does not pull the tempo down.
    let mut e = engine(TempoMode::Cv);
    setting(&mut e, UNIPOLAR, 1.0);
    e.set("tempo", 5.0);
    press(&mut e, "run_stop");
    let (mut t, mut was, mut r) = (0, false, Vec::new());
    run(&mut e, 40_000, &mut t, &mut was, &mut r);
    let period = f64::from(FS) * 60.0 / (20.0 * 15f64.sqrt()) / 4.0;
    assert!((intervals(&r)[0] as f64 - period).abs() <= 1.0, "{r:?}");
}

#[test]
fn single_clock_advance_steps_on_each_edge_and_ignores_tempo() {
    let mut e = engine(TempoMode::SingleClockAdvance);
    e.set("tempo", 10.0); // ignored in this mode
    press(&mut e, "run_stop");
    let (mut t, mut was) = (0, false);
    assert_eq!(e.sequencer().plays(), 1, "RUN/STOP plays the current step");
    run(&mut e, 10, &mut t, &mut was, &mut Vec::new());
    let (at, r) = pulses(&mut e, 6, 7000, &mut t, &mut was);
    assert_eq!(e.sequencer().source(), Source::Jack);
    assert_eq!(r, at, "a step on every edge, none between");
    e.set("tempo", 0.0);
    assert_eq!(
        e.memory().active.division,
        16,
        "TEMPO is not a divider here"
    );
    // A slow ramp (0.25 V/ms) through the threshold does not clock.
    let mut r = Vec::new();
    for i in 0..960 {
        tempo_v(&mut e, i as f32 * 5.0 / 960.0);
        run(&mut e, 1, &mut t, &mut was, &mut r);
    }
    tempo_v(&mut e, 0.0);
    run(&mut e, 2000, &mut t, &mut was, &mut r);
    assert!(r.is_empty(), "{r:?}");
}

#[test]
fn ratchets_follow_a_steady_clock() {
    let mut e = engine(TempoMode::SingleClockAdvance);
    for s in e.memory_mut().active.steps.iter_mut() {
        s.ratchet = 2;
    }
    press(&mut e, "run_stop");
    let (mut t, mut was) = (0, false);
    let mut at = Vec::new();
    let mut r = Vec::new();
    for _ in 0..8 {
        at.push(t);
        tempo_v(&mut e, 5.0);
        rises(&mut e, 100, &mut t, &mut was, &mut r);
        tempo_v(&mut e, 0.0);
        rises(&mut e, 5900, &mut t, &mut was, &mut r);
    }
    // After two pulses the period is known: each step is two hits, the second half-way.
    for &p in &at[2..] {
        assert!(r.contains(&p), "{p} in {r:?}");
        assert!(
            r.iter().any(|&x| (x as i64 - (p + 3000) as i64).abs() <= 1),
            "{p}: {r:?}"
        );
    }
}

#[test]
fn analog_clock_follows_the_ppqn_and_overrides_midi() {
    for (ppqn, per_step) in [(4.0, 1usize), (24.0, 6)] {
        let mut e = engine(TempoMode::AnalogClock);
        setting(&mut e, PPQN, ppqn);
        press(&mut e, "run_stop");
        let (mut t, mut was) = (0, false);
        let (at, r) = pulses(&mut e, 6 * per_step + 1, 1000, &mut t, &mut was);
        // RUN/STOP played the first step; the first pulse moves to the next, then one
        // step every `per_step` pulses, on the pulse.
        assert_eq!(e.sequencer().plays() as usize, r.len() + 1);
        let want: Vec<usize> = at.iter().step_by(per_step).copied().collect();
        assert_eq!(r.len(), want.len(), "ppqn {ppqn}: {r:?}");
        // TEMPO is a divider on the analog clock: fully left is 2/1.
        e.set("tempo", 0.0);
        assert_eq!(e.memory().active.division, 1);
        for (k, (x, w)) in r.iter().zip(&want).enumerate() {
            assert!(
                (*x as i64 - *w as i64).abs() <= 1,
                "ppqn {ppqn} step {k}: {r:?} vs {want:?}"
            );
        }
    }
    // MIDI ticks at another rate change nothing while the analog clock runs.
    let mut e = engine(TempoMode::AnalogClock);
    press(&mut e, "run_stop");
    let (mut t, mut was) = (0, false);
    let mut r = Vec::new();
    let mut at = Vec::new();
    for k in 0..40 {
        if k % 2 == 0 {
            at.push(t);
            tempo_v(&mut e, 5.0);
        }
        e.midi_realtime(0xF8);
        run(&mut e, 50, &mut t, &mut was, &mut r);
        tempo_v(&mut e, 0.0);
        run(&mut e, 450, &mut t, &mut was, &mut r);
    }
    assert_eq!(e.sequencer().source(), Source::Jack);
    assert_eq!(r, at, "steps on the analog pulses only");
    // The analog clock stops: MIDI ticks take over.
    let mut r = Vec::new();
    run(&mut e, 30_000, &mut t, &mut was, &mut r);
    for _ in 0..30 {
        e.midi_realtime(0xF8);
        run(&mut e, 500, &mut t, &mut was, &mut r);
    }
    assert_eq!(e.sequencer().source(), Source::Midi);
}

#[test]
fn step_address_plays_the_addressed_step_and_run_stop_restores_playback() {
    let mut e = engine(TempoMode::StepAddress);
    for (i, v) in [0.0f32, 1.0, 2.0, 3.0].into_iter().enumerate() {
        e.memory_mut().active.steps[i].note_v = v;
    }
    // ±5 V over 4 steps: bands of 2.5 V. A first level is only the reference.
    tempo_v(&mut e, 4.0);
    let (mut t, mut was, mut r) = (0, false, Vec::new());
    run(&mut e, 100, &mut t, &mut was, &mut r);
    assert!(r.is_empty());
    for (v, step) in [(-4.0f32, 0usize), (-1.5, 1), (1.0, 2), (4.0, 3), (-2.6, 0)] {
        tempo_v(&mut e, v);
        let mut r = Vec::new();
        run(&mut e, 2000, &mut t, &mut was, &mut r);
        assert_eq!(r.len(), 1, "{v} V");
        assert_eq!(e.sequencer().step(), step, "{v} V");
        assert!((e.outputs()[jacks::OUT_KB] - step as f32).abs() < 1e-3);
        assert_eq!(e.sequencer().source(), Source::Address);
    }
    // A small change inside the band does nothing; the step does not move on by itself.
    tempo_v(&mut e, -2.9);
    let mut r = Vec::new();
    run(&mut e, 48_000, &mut t, &mut was, &mut r);
    assert!(r.is_empty(), "{r:?}");
    // RUN/STOP: normal playback from the addressed step.
    press(&mut e, "run_stop");
    assert_eq!(e.sequencer().source(), Source::Internal);
    assert!(e.sequencer().running());
    run(&mut e, 48_000, &mut t, &mut was, &mut r);
    assert!(r.len() >= 4, "{r:?}");
}

#[test]
fn pre_arm_starts_on_the_next_clock() {
    let mut e = engine(TempoMode::SingleClockAdvance);
    e.set("kb", 1.0);
    e.set("step", 1.0);
    press(&mut e, "run_stop");
    e.set("kb", 0.0);
    e.set("step", 0.0);
    assert!(e.sequencer().armed());
    assert!(!e.sequencer().running());
    let (mut t, mut was, mut r) = (0, false, Vec::new());
    run(&mut e, 5000, &mut t, &mut was, &mut r);
    assert!(r.is_empty(), "waits for the clock");
    let (at, r) = pulses(&mut e, 3, 5000, &mut t, &mut was);
    assert!(e.sequencer().running());
    assert_eq!(r, at, "starts on the first pulse, then a step each");
    assert_eq!(e.sequencer().step(), 2, "started on the first step");
    // In CV mode the combination is an ordinary RUN/STOP.
    let mut e = engine(TempoMode::Cv);
    e.set("kb", 1.0);
    e.set("step", 1.0);
    press(&mut e, "run_stop");
    assert!(e.sequencer().running() && !e.sequencer().armed());
}

#[test]
fn turning_tempo_or_run_stop_restarts_the_internal_clock_after_pulses_stop() {
    for how in ["tempo", "run_stop"] {
        let mut e = engine(TempoMode::SingleClockAdvance);
        press(&mut e, "run_stop");
        let (mut t, mut was) = (0, false);
        pulses(&mut e, 4, 3000, &mut t, &mut was);
        let mut r = Vec::new();
        run(&mut e, 48_000, &mut t, &mut was, &mut r);
        assert!(r.is_empty(), "the internal clock stays off: {r:?}");
        assert_eq!(e.sequencer().source(), Source::Jack);
        if how == "tempo" {
            e.set("tempo", 9.0);
        } else {
            press(&mut e, "run_stop");
            press(&mut e, "run_stop");
        }
        assert_eq!(e.sequencer().source(), Source::Internal, "{how}");
        run(&mut e, 48_000, &mut t, &mut was, &mut r);
        assert!(r.len() >= 4, "{how}: {r:?}");
    }
    // Unplugging also returns to the internal clock.
    let mut e = engine(TempoMode::SingleClockAdvance);
    press(&mut e, "run_stop");
    let (mut t, mut was) = (0, false);
    pulses(&mut e, 3, 3000, &mut t, &mut was);
    e.set_jack_external(jacks::IN_TEMPO, None);
    assert_eq!(e.sequencer().source(), Source::Internal);
}
