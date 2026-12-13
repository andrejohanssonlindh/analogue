//! S4.2: the ASSIGN output's 16 sources [SM p.52–53] (setup page 1, [SM p.59]), the clock
//! output PPQN and swing (pages 5 and 8.3), Accent Out CV Only (8.4), rows 30, 31, 45.

use kit::Instrument;
use skillet::Engine;
use skillet::jacks;

const FS: f32 = 48_000.0;
/// 120 BPM, 1/16 steps: 6000 samples a step. Steps land within a sample of the grid
/// (S3.3), so traces stop `EDGE` short of the next boundary.
const STEP: usize = 6000;
const EDGE: usize = 10;

fn settings(e: &mut Engine, k: usize, v: f32) {
    let mut s: Vec<f32> = (0..Engine::SETTINGS.len()).map(|i| e.setting(i)).collect();
    s[k] = v;
    e.set_settings(&s);
}

const ASSIGN: usize = 9;
const CLOCK_OUT_PPQN: usize = 10;
const CLOCK_OUT_SWING: usize = 11;
const ACCENT_CV_ONLY: usize = 12;

fn engine(mode: u8, len: u8) -> Engine {
    let mut e = Engine::new(FS, 1);
    e.set("tempo", 10.0 * (120.0f32 / 20.0).ln() / 15.0f32.ln());
    e.memory_mut().active.set_end(len);
    settings(&mut e, ASSIGN, f32::from(mode));
    e
}

fn press(e: &mut Engine, id: &str) {
    e.set(id, 1.0);
    e.set(id, 0.0);
}

/// `n` samples of the ASSIGN jack.
fn trace(e: &mut Engine, n: usize) -> Vec<f32> {
    let mut s = [0.0f32; 1];
    (0..n)
        .map(|_| {
            e.process(&mut s);
            e.outputs()[jacks::OUT_ASSIGN]
        })
        .collect()
}

/// The samples where the jack rises above 2.5 V (from 0 V before the trace) and each
/// pulse's width, samples.
fn pulses(x: &[f32]) -> (Vec<usize>, Vec<usize>) {
    let (mut rises, mut widths) = (Vec::new(), Vec::new());
    let (mut prev, mut start) = (0.0f32, 0usize);
    for (i, &v) in x.iter().enumerate() {
        if prev < 2.5 && v >= 2.5 {
            rises.push(i);
            start = i;
        }
        if prev >= 2.5 && v < 2.5 {
            widths.push(i - start);
        }
        prev = v;
    }
    (rises, widths)
}

fn gaps(r: &[usize]) -> Vec<usize> {
    r.windows(2).map(|w| w[1] - w[0]).collect()
}

fn near(a: &[usize], want: usize) -> bool {
    a.iter().all(|&g| g.abs_diff(want) <= 1)
}

#[test]
fn clock_pulses_per_step_at_the_default_ppqn_and_divided() {
    for (mode, every) in [(1u8, 1usize), (2, 2), (3, 4)] {
        let mut e = engine(mode, 16);
        let idle = trace(&mut e, 4000);
        assert!(idle.iter().all(|&v| v == 0.0), "no clock while stopped");
        press(&mut e, "run_stop");
        let x = trace(&mut e, 16 * STEP - EDGE);
        let (r, w) = pulses(&x);
        assert_eq!(r[0], 0, "the first pulse with the first step");
        assert!(near(&gaps(&r), every * STEP), "mode {mode}: {:?}", gaps(&r));
        assert!(
            w.iter().all(|&w| w.abs_diff(240) <= 1),
            "5 ms pulses: {w:?}"
        );
        let top = x.iter().fold(0.0f32, |m, &v| m.max(v));
        assert!((top - 5.0).abs() < 1e-6);
    }
    // 24 PPQN out: six pulses a 1/16 step.
    let mut e = engine(1, 4);
    settings(&mut e, CLOCK_OUT_PPQN, 24.0);
    press(&mut e, "run_stop");
    let (r, _) = pulses(&trace(&mut e, 4 * STEP - EDGE));
    assert_eq!(r.len(), 24);
    assert!(near(&gaps(&r), STEP / 6), "{:?}", gaps(&r));
}

#[test]
fn clock_output_swing_follows_the_swung_steps_or_stays_straight() {
    // Swing +50 %: on-beat share 0.75 over pairs of 1/16 (9000 / 3000 samples).
    for (swing_out, want) in [(1.0f32, [9000usize, 3000]), (0.0, [6000, 6000])] {
        let mut e = engine(1, 8);
        e.set("shift", 1.0);
        e.set("swing_amount", 50.0);
        e.set("shift", 0.0);
        settings(&mut e, CLOCK_OUT_SWING, swing_out);
        press(&mut e, "run_stop");
        let (r, _) = pulses(&trace(&mut e, 8 * STEP - EDGE));
        let g = gaps(&r);
        for (i, &x) in g.iter().enumerate() {
            assert!(x.abs_diff(want[i % 2]) <= 1, "swing out {swing_out}: {g:?}");
        }
        assert_eq!(e.sequencer().plays(), 8);
        assert_eq!(r.len(), 8);
    }
}

#[test]
fn step_ramp_saw_triangle_random_and_step_1_trigger() {
    // Sampled in the middle of each step over two runs of four steps.
    let mid = |mode: u8| {
        let mut e = engine(mode, 4);
        press(&mut e, "run_stop");
        let x = trace(&mut e, 8 * STEP);
        (0..8).map(|k| x[k * STEP + STEP / 2]).collect::<Vec<f32>>()
    };
    let close = |a: &[f32], b: &[f32]| a.iter().zip(b).all(|(x, y)| (x - y).abs() < 1e-4);
    let up = [-5.0, -5.0 / 3.0, 5.0 / 3.0, 5.0];
    let down = [5.0, 5.0 / 3.0, -5.0 / 3.0, -5.0];
    let ramp = mid(4);
    assert!(
        close(&ramp[..4], &up) && close(&ramp[4..], &up),
        "ramp {ramp:?}"
    );
    let saw = mid(5);
    assert!(
        close(&saw[..4], &down) && close(&saw[4..], &down),
        "saw {saw:?}"
    );
    let tri = mid(6);
    assert!(
        close(&tri[..4], &up) && close(&tri[4..], &down),
        "triangle {tri:?}"
    );
    let rnd = mid(7);
    assert!(rnd.iter().all(|v| (-5.0..=5.0).contains(v)));
    assert!(
        rnd.windows(2).all(|w| w[0] != w[1]),
        "a new value each step: {rnd:?}"
    );
    assert_eq!(rnd, mid(7), "seeded");
    // Step 1 trigger: one 5 ms pulse a run.
    let mut e = engine(8, 4);
    press(&mut e, "run_stop");
    let (r, w) = pulses(&trace(&mut e, 12 * STEP - EDGE));
    assert!(
        near(&gaps(&r), 4 * STEP) && r.len() == 3 && r[0] == 0,
        "{r:?}"
    );
    assert!(w.iter().all(|&w| w.abs_diff(240) <= 1));
}

#[test]
fn accent_pulse_from_accented_steps_and_accent_out_cv_only() {
    let mut e = engine(0, 2);
    e.memory_mut().active.steps[0].accent = true;
    press(&mut e, "run_stop");
    let x = trace(&mut e, 2 * STEP);
    let a = x[..STEP].iter().fold(0.0f32, |m, &v| m.max(v));
    let b = x[STEP + EDGE..2 * STEP - EDGE]
        .iter()
        .fold(0.0f32, |m, &v| m.max(v));
    assert!(a > 4.5 && a <= 5.0, "accented step: {a} V");
    assert_eq!(b, 0.0, "plain step");
    // The live accent (SHIFT + ACCENT) is not a pattern step's: nothing at ASSIGN.
    e.memory_mut().active.steps[0].accent = false;
    e.set("shift", 1.0);
    e.set("reset_accent", 1.0);
    // (The run's first step began, still accented, a sample before; skip it.)
    let x = trace(&mut e, 3 * STEP);
    e.set("reset_accent", 0.0);
    e.set("shift", 0.0);
    assert!(x[STEP + EDGE..].iter().all(|&v| v == 0.0));
    // Accent Out CV Only: the voice ignores the accent while ASSIGN is on Accent.
    let level = |cv_only: bool, accent: bool| {
        let mut e = engine(0, 1);
        settings(&mut e, ACCENT_CV_ONLY, if cv_only { 1.0 } else { 0.0 });
        e.set("vca_on", 1.0);
        e.set("vcf_cutoff", 6.0);
        e.memory_mut().active.steps[0].accent = accent;
        press(&mut e, "run_stop");
        let mut s = vec![0.0f32; STEP / 2];
        e.process(&mut s);
        (s.iter().map(|v| v * v).sum::<f32>() / s.len() as f32).sqrt()
    };
    assert!(level(false, true) > 1.3 * level(false, false));
    assert!((level(true, true) / level(true, false) - 1.0).abs() < 1e-3);
}

#[test]
fn midi_sources_and_program_change_versus_settings() {
    let mut e = engine(9, 1);
    let at = |e: &mut Engine| trace(e, 8)[7];
    assert_eq!(at(&mut e), -5.0, "velocity before any note");
    e.note_on(60, 127);
    assert_eq!(at(&mut e), 5.0);
    for (mode, msg, want) in [
        (10u8, (0xD0u8, 127u8, 0u8), 5.0f32),
        // Values away from -5 V, the level before any message.
        (11, (0xE0, 127, 127), 5.0),
        (12, (0xB0, 1, 127), 5.0),
        (13, (0xB0, 2, 127), 5.0),
        (14, (0xB0, 4, 127), 5.0),
        (15, (0xB0, 7, 127), 5.0),
    ] {
        settings(&mut e, ASSIGN, f32::from(mode));
        e.midi_message(msg.0, msg.1, msg.2);
        assert!((at(&mut e) - want).abs() < 1e-3, "mode {mode}");
    }
    // Program change 81 (byte 80: setting 10, channel pressure) stays when the same settings come again;
    // a changed setting takes over.
    e.midi_message(0xC0, 80, 0);
    assert_eq!(e.setting(ASSIGN), 10.0);
    let same: Vec<f32> = (0..Engine::SETTINGS.len())
        .map(|i| if i == ASSIGN { 15.0 } else { e.setting(i) })
        .collect();
    e.set_settings(&same);
    assert_eq!(
        e.setting(ASSIGN),
        10.0,
        "the sheet re-sent unchanged keeps the program change"
    );
    let mut changed = same.clone();
    changed[ASSIGN] = 4.0;
    e.set_settings(&changed);
    assert_eq!(e.setting(ASSIGN), 4.0);
}
