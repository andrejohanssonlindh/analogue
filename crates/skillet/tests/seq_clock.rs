//! S3.3: the sequencer's internal clock and MIDI clock, measured at the GATE output.
//! - Internal: steps on the grid within a sample at 20, 120 and 300 BPM (1/16 steps).
//! - MIDI clock: a scripted 24-ppqn clock puts every step on its tick (or its fraction of
//!   a tick) for all 24 divisions.
//! - START / STOP / CONTINUE, the follow settings, and RUN/STOP back to the internal
//!   clock once ticks have stopped.

use kit::Instrument;
use skillet::Engine;
use skillet::jacks;
use skillet::pattern::{Pattern, division_quarters};
use skillet::seq::Source;

const FS: f32 = 48_000.0;

fn engine() -> Engine {
    let mut e = Engine::new(FS, 3);
    e.memory_mut().active.set_end(4);
    e
}

/// Knob position for a tempo in BPM (exponential 20–300).
fn tempo_knob(bpm: f32) -> f32 {
    10.0 * (bpm / 20.0).ln() / 15.0f32.ln()
}

/// Renders `n` samples one at a time; the sample indices where the GATE output rises.
fn rises(e: &mut Engine, n: usize, from: usize, was: &mut bool, out: &mut Vec<usize>) {
    let mut s = [0.0f32; 1];
    for i in 0..n {
        e.process(&mut s);
        let g = e.outputs()[jacks::OUT_GATE] > 2.5;
        if g && !*was {
            out.push(from + i);
        }
        *was = g;
    }
}

fn press(e: &mut Engine, id: &str) {
    e.set(id, 1.0);
    e.set(id, 0.0);
}

#[test]
fn internal_steps_sit_on_the_grid() {
    for bpm in [20.0f32, 120.0, 300.0] {
        let mut e = engine();
        e.set("tempo", tempo_knob(bpm));
        let period = f64::from(FS) * 60.0 / f64::from(bpm) / 4.0; // sixteenths
        press(&mut e, "run_stop");
        assert!(e.sequencer().running());
        let mut r = Vec::new();
        let mut was = false;
        rises(&mut e, (period * 8.5) as usize, 0, &mut was, &mut r);
        assert_eq!(r.len(), 9, "bpm {bpm}: {r:?}");
        for (k, &t) in r.iter().enumerate() {
            let ideal = k as f64 * period;
            assert!(
                (t as f64 - ideal).abs() <= 1.0,
                "bpm {bpm} step {k}: {t} vs {ideal}"
            );
        }
        // The steps go round the pattern's 4 steps.
        assert_eq!(e.sequencer().step(), 0);
        press(&mut e, "run_stop");
        assert!(!e.sequencer().running());
    }
}

#[test]
fn swing_moves_the_off_beats() {
    // 120 BPM sixteenths (6000 samples), swing interval = the step, +32 % (the manual's
    // "66 %"): on-beats 7920 samples, off-beats 4080.
    let mut e = engine();
    e.set("tempo", tempo_knob(120.0));
    e.set("swing_amount", 32.0);
    press(&mut e, "run_stop");
    let mut r = Vec::new();
    rises(&mut e, 48_000, 0, &mut false, &mut r);
    let d: Vec<usize> = r.windows(2).map(|w| w[1] - w[0]).collect();
    for (k, &x) in d.iter().enumerate() {
        let ideal = if k % 2 == 0 { 7920.0 } else { 4080.0 };
        assert!((x as f64 - ideal).abs() <= 1.0, "{d:?}");
    }
}

/// A scripted MIDI clock: `pre` ticks, START, then ticks every `p` samples. Returns the
/// sample of each tick after START and the gate rises.
fn midi_run(e: &mut Engine, p: usize, pre: usize, ticks: usize) -> (Vec<usize>, Vec<usize>) {
    let mut t = 0usize;
    let mut was = false;
    let mut r = Vec::new();
    for _ in 0..pre {
        e.midi_realtime(0xF8);
        rises(e, p, t, &mut was, &mut r);
        t += p;
    }
    e.midi_realtime(0xFA);
    let mut at = Vec::new();
    for _ in 0..ticks {
        at.push(t);
        e.midi_realtime(0xF8);
        rises(e, p, t, &mut was, &mut r);
        t += p;
    }
    (at, r)
}

#[test]
fn midi_clock_puts_steps_on_their_ticks_for_every_division() {
    let p = 120usize; // samples per tick (1000 BPM): short runs
    for div in 0u8..24 {
        let mut e = engine();
        e.set("clock_division", f32::from(div));
        assert_eq!(e.memory().active.division, div);
        let tps = division_quarters(div) * 24.0;
        let steps = if tps > 100.0 { 3 } else { 6 };
        let ticks = (tps * steps as f64).ceil() as usize + 1;
        let (at, r) = midi_run(&mut e, p, 24, ticks);
        assert_eq!(e.sequencer().source(), Source::Midi);
        assert!(r.len() >= steps, "div {div}: {r:?}");
        let down = at[0];
        for (k, &t) in r.iter().enumerate() {
            let ideal = down as f64 + k as f64 * tps * p as f64;
            assert!(
                (t as f64 - ideal).abs() <= 1.0,
                "div {div} (tps {tps}) step {k}: {t} vs {ideal}; {r:?}"
            );
        }
    }
}

#[test]
fn start_stop_and_continue() {
    let p = 200usize;
    let mut e = engine();
    // Sixteenths: 6 ticks a step. Run 3 steps, stop, then continue.
    let (_, r) = midi_run(&mut e, p, 24, 6 * 3);
    assert_eq!(r.len(), 3);
    assert_eq!(e.sequencer().step(), 2);
    e.midi_realtime(0xFC);
    assert!(!e.sequencer().running());
    let mut more = Vec::new();
    let mut was = false;
    for _ in 0..24 {
        e.midi_realtime(0xF8);
        rises(&mut e, p, 0, &mut was, &mut more);
    }
    assert!(more.is_empty(), "stopped: no steps");
    assert_eq!(e.sequencer().step(), 2, "stops on the last step played");
    // CONTINUE: the next step plays on the next tick.
    e.midi_realtime(0xFB);
    rises(&mut e, 50, 0, &mut was, &mut more);
    assert!(more.is_empty(), "nothing before the tick");
    e.midi_realtime(0xF8);
    rises(&mut e, 1, 0, &mut was, &mut more);
    assert_eq!(more.len(), 1);
    assert_eq!(e.sequencer().step(), 3);
    // START again runs from the first step.
    e.midi_realtime(0xFA);
    e.midi_realtime(0xF8);
    rises(&mut e, 2, 0, &mut was, &mut more);
    assert_eq!(e.sequencer().step(), 0);
}

#[test]
fn follow_settings_turn_midi_off() {
    let mut e = engine();
    e.set_settings(&[0.0, 0.0, 0.0]);
    assert_eq!(e.setting(1), 0.0);
    let (_, r) = midi_run(&mut e, 200, 24, 48);
    assert!(r.is_empty(), "START ignored: {r:?}");
    assert_eq!(e.sequencer().source(), Source::Internal);
    // Start/stop followed, clock not: START runs the internal clock at once.
    let mut e = engine();
    e.set_settings(&[0.0, 0.0, 1.0]);
    e.midi_realtime(0xFA);
    assert!(e.sequencer().running());
    assert_eq!(e.sequencer().source(), Source::Internal);
    let mut r = Vec::new();
    rises(&mut e, 10, 0, &mut false, &mut r);
    assert_eq!(r, [0]);
}

#[test]
fn run_stop_goes_back_to_the_internal_clock_when_ticks_stop() {
    let mut e = engine();
    e.set("tempo", tempo_knob(120.0));
    let (_, r) = midi_run(&mut e, 200, 24, 12);
    assert_eq!(r.len(), 2);
    // TEMPO is a divider now: fully right is 1/64.
    e.set("tempo", 10.0);
    assert_eq!(e.memory().active.division, 22);
    e.set("tempo", tempo_knob(120.0));
    // The clock stops: the sequencer waits.
    let mut was = true;
    let mut more = Vec::new();
    rises(&mut e, 48_000, 0, &mut was, &mut more);
    assert!(more.is_empty());
    assert_eq!(e.sequencer().source(), Source::Midi);
    // RUN/STOP twice: stop, then start on the internal clock.
    press(&mut e, "run_stop");
    press(&mut e, "run_stop");
    assert_eq!(e.sequencer().source(), Source::Internal);
    e.set("clock_division", 16.0);
    let mut r = Vec::new();
    rises(&mut e, 24_100, 0, &mut false, &mut r);
    assert_eq!(r.len(), 5, "{r:?}");
    for (k, &t) in r.iter().enumerate() {
        assert!((t as i64 - 6000 * k as i64).abs() <= 1, "{r:?}");
    }
}

#[test]
fn steps_play_their_notes_and_jump_without_glide() {
    let mut e = engine();
    e.set("glide", 10.0); // 3 s: a glide would be obvious
    {
        let p: &mut Pattern = &mut e.memory_mut().active;
        for (i, v) in [0.0f32, 1.0, -2.0, 0.5].into_iter().enumerate() {
            p.steps[i].note_v = v;
        }
        p.steps[3].glide = true;
    }
    e.set("tempo", tempo_knob(120.0));
    press(&mut e, "run_stop");
    let mut kb = Vec::new();
    let mut s = [0.0f32; 1];
    for i in 0..24_000 {
        e.process(&mut s);
        if i % 6000 == 3000 {
            kb.push(e.outputs()[jacks::OUT_KB]);
        }
    }
    assert!((kb[0] - 0.0).abs() < 1e-3, "{kb:?}");
    assert!((kb[1] - 1.0).abs() < 1e-3, "{kb:?}");
    assert!((kb[2] + 2.0).abs() < 1e-3, "{kb:?}");
    // Step 4 glides from −2 V toward 0.5 V over 3 s: barely moved.
    assert!(kb[3] < -1.9, "{kb:?}");
}
