//! K3.3 play mode: with the sequencer stopped, notes play the voice at their pitch and
//! velocity; while it runs, notes are ignored (D-067).

use kettle::Engine;
use kettle::jacks::{OUT_PITCH, OUT_TRIGGER, OUT_VELOCITY};

fn vca_after_attack(e: &mut Engine) -> f32 {
    let mut buf = [0.0f32; 60];
    e.process(&mut buf);
    e.envelopes()[2]
}

#[test]
fn stopped_notes_play_at_their_pitch_and_velocity() {
    let mut e = Engine::new(48_000.0, 1);
    e.note_on(72, 64);
    let mut one = [0.0f32; 1];
    e.process(&mut one);
    let o = e.outputs();
    assert!((o[OUT_PITCH] - 1.0).abs() < 1e-6, "C5 is +1 V");
    assert!((o[OUT_VELOCITY] - 5.0 * 64.0 / 127.0).abs() < 1e-5);
    assert_eq!(o[OUT_TRIGGER], 5.0);
    assert!((e.step_pitch_v() - 1.0).abs() < 1e-6);
    let l = vca_after_attack(&mut e);
    assert!((l - 64.0 / 127.0).abs() < 0.03, "{l}");
    // The pitch reaches the VCOs: C5 sounds an octave above C4.
    let freq = |note: u8| {
        let mut e = Engine::new(48_000.0, 1);
        for (id, v) in [
            ("vcf_cutoff", 10.0),
            ("vca_decay", 10.0),
            ("vco1_eg_amount", 5.0),
        ] {
            e.set(id, v);
        }
        e.note_on(note, 127);
        let mut x = vec![0.0f32; 48_000];
        e.process(&mut x);
        x.windows(2).filter(|w| w[0] < 0.0 && w[1] >= 0.0).count() as f32
    };
    let (c4, c5) = (freq(60), freq(72));
    assert!((c5 / c4 - 2.0).abs() < 0.02, "{c4} {c5}");
}

#[test]
fn notes_are_ignored_while_the_sequencer_runs() {
    let mut e = Engine::new(48_000.0, 1);
    e.set("tempo", 0.0); // 0.7 steps/s: only the start hit within the test
    e.set("pitch_1", 5.0);
    e.set("run", 1.0);
    let mut buf = [0.0f32; 48_000];
    e.process(&mut buf);
    let before = e.envelopes()[2];
    e.note_on(84, 127);
    e.process(&mut buf[..60]);
    assert!(e.envelopes()[2] <= before, "no hit from the note");
    assert_eq!(e.step_pitch_v(), 0.0, "the sequencer keeps the pitch");
    e.set("run", 0.0);
    e.note_on(84, 127);
    assert!(vca_after_attack(&mut e) > 0.9, "stopped again: notes play");
}
