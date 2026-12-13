//! S5.6: the indicators a page turns into MIDI notes (KB/GATE as notes, kit NoteOut,
//! D-136): a counter that moves on each new note (a gate rising, or a new pitch while the
//! gate is held), the note's pitch as the step or key sets it (before glide), and its
//! velocity (an accented note 1, else 0.75).

use kit::Instrument;
use skillet::Engine;

const FS: f32 = 48_000.0;
const STEP: usize = 6000;

fn ind(e: &Engine, name: &str) -> f32 {
    let k = Engine::INDICATORS.iter().position(|&n| n == name).unwrap();
    e.indicator(k)
}

fn engine() -> Engine {
    let mut e = Engine::new(FS, 1);
    // 120 BPM, 1/16 steps: 6000 samples a step.
    e.set("tempo", 10.0 * (120.0f32 / 20.0).ln() / 15.0f32.ln());
    e
}

/// (notes, note_v, velocity, gate) a quarter into each of `n` steps (gate 4 is half a
/// step).
fn per_step(e: &mut Engine, n: usize) -> Vec<(f32, f32, f32, f32)> {
    let mut a = vec![0.0f32; STEP / 4];
    let mut b = vec![0.0f32; STEP - STEP / 4];
    let mut out = Vec::new();
    for _ in 0..n {
        e.process(&mut a);
        out.push((
            ind(e, "notes"),
            ind(e, "note_v"),
            ind(e, "velocity"),
            ind(e, "gate"),
        ));
        e.process(&mut b);
    }
    out
}

#[test]
fn a_note_per_gated_step_with_its_pitch_and_accent() {
    let mut e = engine();
    {
        let p = &mut e.memory_mut().active;
        p.set_end(4);
        let st = &mut p.steps;
        st[0].note_v = 0.0;
        st[0].accent = true;
        st[1].note_v = 7.0 / 12.0;
        st[1].gate = 8; // a tie into step 3
        st[2].note_v = 7.0 / 12.0; // the same pitch: the tied note goes on
        st[2].gate = 8;
        st[3].note_v = -1.0; // a new pitch under the tie: a new note
        st[3].gate = 4;
    }
    let before = ind(&e, "notes");
    e.set("run_stop", 1.0);
    e.set("run_stop", 0.0);
    let s = per_step(&mut e, 4);
    let n: Vec<f32> = s.iter().map(|x| x.0 - before).collect();
    assert_eq!(n, vec![1.0, 2.0, 2.0, 3.0], "notes per step: {s:?}");
    assert_eq!(s[0].1, 0.0);
    assert_eq!(s[0].2, 1.0, "accented");
    assert!((s[1].1 - 7.0 / 12.0).abs() < 1e-6);
    assert_eq!(s[1].2, 0.75, "not accented");
    assert_eq!(s[3].1, -1.0);
    assert!(s.iter().all(|x| x.3 == 1.0), "gate high mid-step");
}

#[test]
fn a_rest_or_stop_drops_the_gate_and_keys_count_too() {
    let mut e = engine();
    {
        let p = &mut e.memory_mut().active;
        p.set_end(2);
        p.steps[1].rest = true;
    }
    e.set("run_stop", 1.0);
    e.set("run_stop", 0.0);
    let s = per_step(&mut e, 2);
    assert_eq!(s[0].3, 1.0);
    assert_eq!(s[1].3, 0.0, "the rest has no gate");
    e.set("run_stop", 1.0);
    e.set("run_stop", 0.0);
    // Stopped: a played key is a note too (the page sends only while running, D-073).
    let k = ind(&e, "notes");
    Instrument::note_on(&mut e, 64, 100);
    e.process(&mut [0.0f32; 64]);
    assert_eq!(ind(&e, "notes"), k + 1.0);
    assert!((ind(&e, "note_v") - 4.0 / 12.0).abs() < 1e-6);
    Instrument::note_off(&mut e, 64);
    e.process(&mut [0.0f32; 64]);
    assert_eq!(ind(&e, "gate"), 0.0);
}

#[test]
fn the_counter_stays_exact_in_f32() {
    let e = engine();
    let v = ind(&e, "notes");
    assert!(v.is_finite() && (0.0..16_777_216.0).contains(&v));
}
