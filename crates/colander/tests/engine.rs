//! C2.7: the engine plays notes through the voice (SPEC §1, D-112 rows 17, 18, 27).
use colander::Engine;
use kit::Instrument;

const FS: f32 = 48_000.0;

/// VCO 1 alone (saw), filter open, VCA EG fast, VOLUME full.
fn engine() -> Engine {
    let mut e = <Engine as Instrument>::new(FS, 1).unwrap();
    for (id, v) in [
        ("vco1_wave", 2.0),
        ("vco1_freq", 0.0),
        ("vco1_level", 10.0),
        ("cutoff", 10.0),
        ("volume", 10.0),
        ("vca_attack", 0.0),
        ("vca_decay", 5.0),
    ] {
        assert!(e.set(id, v) != colander::params::SetResult::Unknown, "{id}");
    }
    e
}

fn render(e: &mut Engine, secs: f32) -> Vec<f32> {
    let mut out = vec![0.0f32; (secs * FS) as usize];
    for c in out.chunks_mut(128) {
        e.process(c);
    }
    out
}

fn rms(x: &[f32]) -> f32 {
    (x.iter().map(|v| v * v).sum::<f32>() / x.len() as f32).sqrt()
}

/// Mean frequency from rising zero crossings, Hz.
fn zc_hz(x: &[f32]) -> f32 {
    let c: Vec<f32> = (1..x.len())
        .filter(|&i| x[i - 1] < 0.0 && x[i] >= 0.0)
        .map(|i| i as f32 - 1.0 + -x[i - 1] / (x[i] - x[i - 1]))
        .collect();
    (c.len() - 1) as f32 * FS / (c[c.len() - 1] - c[0])
}

#[test]
fn silent_until_a_note_and_a_held_note_sustains_then_decays() {
    let mut e = engine();
    assert!(rms(&render(&mut e, 0.2)) < 1e-4);
    Instrument::note_on(&mut e, 60, 100);
    let held = render(&mut e, 1.0);
    let r = rms(&held[24_000..]);
    eprintln!("held: rms {r}");
    assert!(r > 0.1, "{r}");
    assert!(held.iter().all(|v| v.is_finite() && v.abs() < 1.0));
    assert!(e.gate());
    Instrument::note_off(&mut e, 60);
    let tail = render(&mut e, 4.0);
    assert!(rms(&tail[tail.len() - 4800..]) < 1e-3);
}

#[test]
fn notes_play_both_vcos_from_c4_with_last_note_priority() {
    let mut e = engine();
    Instrument::note_on(&mut e, 72, 100); // C5
    let f = zc_hz(&render(&mut e, 0.5)[4800..]);
    assert!((f / 523.25 - 1.0).abs() < 0.003, "{f}");
    Instrument::note_on(&mut e, 67, 100); // G4, last note wins
    let f = zc_hz(&render(&mut e, 0.5)[4800..]);
    assert!((f / 392.0 - 1.0).abs() < 0.003, "{f}");
    Instrument::note_off(&mut e, 67); // back to C5
    let f = zc_hz(&render(&mut e, 0.5)[4800..]);
    assert!((f / 523.25 - 1.0).abs() < 0.003, "{f}");
    // VCO 2 follows the note too.
    e.set("vco1_level", 0.0);
    e.set("vco2_level", 10.0);
    e.set("vco2_wave", 2.0);
    e.set("vco2_freq", 2.5); // C5 at the knob
    let f = zc_hz(&render(&mut e, 0.5)[4800..]);
    assert!((f / 1046.5 - 1.0).abs() < 0.003, "{f}");
}

#[test]
fn quantize_and_the_subs_reach_the_output() {
    let mut e = engine();
    e.set("vco1_freq", 0.1); // 48 cents above C4: 12-ET snaps it to C4
    e.set("quantize", 1.0);
    Instrument::note_on(&mut e, 60, 100);
    let f = zc_hz(&render(&mut e, 0.5)[4800..]);
    assert!((f / 261.63 - 1.0).abs() < 0.003, "{f}");
    // SUB 1 alone at /3 (knob index 13).
    e.set("vco1_level", 0.0);
    e.set("vco1_sub1_level", 10.0);
    e.set("vco1_sub1_freq", 13.0);
    let f = zc_hz(&render(&mut e, 1.0)[9600..]);
    assert!((f / (261.63 / 3.0) - 1.0).abs() < 0.003, "{f}");
}

#[test]
fn eg_held_sounds_without_a_note_and_volume_scales() {
    let mut e = engine();
    e.set("eg", 2.0);
    let r = rms(&render(&mut e, 0.5)[12_000..]);
    assert!(r > 0.1, "{r}");
    e.set("volume", 5.0);
    let h = rms(&render(&mut e, 0.5)[12_000..]);
    assert!((h / r - 0.5).abs() < 0.02, "{h} vs {r}");
    e.set("eg", 1.0);
    let tail = render(&mut e, 4.0);
    assert!(rms(&tail[tail.len() - 4800..]) < 1e-3);
}

#[test]
fn renders_are_reproducible_per_seed() {
    let run = |seed| {
        let mut e = <Engine as Instrument>::new(FS, seed).unwrap();
        e.set("volume", 10.0);
        Instrument::note_on(&mut e, 64, 100);
        render(&mut e, 0.3)
    };
    assert_eq!(run(3), run(3));
    assert_ne!(run(3), run(4));
}
