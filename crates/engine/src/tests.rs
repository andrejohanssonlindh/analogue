//! P9.1 engine tests: pitch, polyphony, unison, release, determinism, rates, levels.

use super::*;

const FS: f64 = 48_000.0;

fn ideal(fs: f64) -> Engine {
    Engine::with_options(
        fs,
        Options {
            slop: 0.0,
            ..Options::default()
        },
    )
}

/// Set controls, then warm up (the coupling capacitors charge).
fn ready(mut e: Engine, controls: &[(&str, f32)]) -> Engine {
    for &(id, v) in controls {
        assert_ne!(e.set(id, v), SetResult::Unknown, "{id}");
    }
    e.settle(SETTLE_S);
    e
}

fn render(e: &mut Engine, secs: f64) -> Vec<f32> {
    let mut y = vec![0.0f32; (secs * e.sample_rate()) as usize];
    for chunk in y.chunks_mut(BLOCK_FRAMES) {
        e.process(chunk);
    }
    y
}

fn rms(x: &[f32]) -> f64 {
    (x.iter().map(|&v| f64::from(v) * f64::from(v)).sum::<f64>() / x.len() as f64).sqrt()
}

/// Fundamental from upward zero crossings (linear interpolation), Hz.
fn pitch(x: &[f32], fs: f64) -> f64 {
    let mean = x.iter().map(|&v| f64::from(v)).sum::<f64>() / x.len() as f64;
    let mut t = Vec::new();
    for i in 1..x.len() {
        let (a, b) = (f64::from(x[i - 1]) - mean, f64::from(x[i]) - mean);
        if a < 0.0 && b >= 0.0 {
            t.push(i as f64 - 1.0 + a / (a - b));
        }
    }
    assert!(t.len() > 10, "too few crossings: {}", t.len());
    (t.len() - 1) as f64 * fs / (t[t.len() - 1] - t[0])
}

fn cents(hz: f64, want: f64) -> f64 {
    1200.0 * (hz / want).log2()
}

/// Equal-tempered Hz of a MIDI note with MASTER TUNE at centre (D-012) and the default
/// FREQ knob (5 → +24 semitones), D-005/D-039.
fn expected_hz(note: u8) -> f64 {
    let semis = f64::from(note) - 36.0 + 24.0 + f64::from(master_tune_semis(0.0));
    f64::from(dsp::expconv::C0_HZ) * (semis / 12.0).exp2()
}

#[test]
fn links_dsp_core() {
    assert_eq!(DSP_VERSION, dsp::VERSION);
}

#[test]
fn key_and_master_tune_maps() {
    assert_eq!(key_v(36), 0.0);
    assert!((key_v(96) - 5.0).abs() < 1e-6);
    assert!((master_tune_semis(-5.0) + 0.676).abs() < 1e-6);
    assert!((master_tune_semis(5.0) - 0.818).abs() < 1e-6);
    // Centre ≈ 7 cents sharp (D-012).
    assert!((master_tune_semis(0.0) * 100.0 - 7.1).abs() < 0.1);
}

#[test]
fn silent_without_notes() {
    let mut e = Engine::new(FS);
    let y = render(&mut e, 0.5);
    assert!(rms(&y) < 1e-4, "idle rms {}", rms(&y));
}

#[test]
fn note_plays_at_its_pitch_at_every_rate() {
    for fs in [44_100.0, 48_000.0, 96_000.0] {
        for note in [36u8, 60, 81] {
            let mut e = ready(ideal(fs), &[]);
            e.handle(Event::NoteOn {
                note,
                velocity: 100,
            });
            let y = render(&mut e, 0.6);
            let tail = &y[(0.1 * fs) as usize..];
            assert!(rms(tail) > 0.02, "fs {fs} note {note} rms {}", rms(tail));
            assert!(y.iter().all(|v| v.is_finite() && v.abs() <= 1.0));
            let c = cents(pitch(tail, fs), expected_hz(note));
            assert!(c.abs() < 1.0, "fs {fs} note {note}: {c:.3} cents");
        }
    }
}

#[test]
fn release_falls_silent() {
    let mut e = ready(ideal(FS), &[]);
    e.handle(Event::NoteOn {
        note: 60,
        velocity: 100,
    });
    render(&mut e, 0.2);
    e.handle(Event::NoteOff { note: 60 });
    // RELEASE switch off: minimum release (≈1.5 ms time constant) [S3 2-9].
    let y = render(&mut e, 0.2);
    // What is left is the output coupling (0.6 Hz) discharging the burst's mean:
    // about −66 dBFS of slow DC, no tone.
    let peak = y[(0.05 * FS) as usize..]
        .iter()
        .fold(0.0f32, |m, v| m.max(v.abs()));
    assert!(peak < 1e-3, "release tail peak {peak}");
    // With RELEASE on and a long release, still sounding after 0.1 s.
    e.set("release", 1.0);
    e.set("amp_release", 7.0);
    e.handle(Event::NoteOn {
        note: 60,
        velocity: 100,
    });
    render(&mut e, 0.2);
    e.handle(Event::NoteOff { note: 60 });
    let y = render(&mut e, 0.2);
    assert!(rms(&y[(0.1 * FS) as usize..]) > 0.01);
}

#[test]
fn polyphony_and_stealing() {
    let mut e = ready(ideal(FS), &[]);
    for (i, k) in [60u8, 62, 64, 65, 67].into_iter().enumerate() {
        e.handle(Event::NoteOn {
            note: k,
            velocity: 100,
        });
        assert_eq!(e.voice_state(i), (Some(k), true));
    }
    let five = rms(&render(&mut e, 0.3)[(0.1 * FS) as usize..]);
    // Sixth key steals the oldest (voice 1, D-009).
    e.handle(Event::NoteOn {
        note: 69,
        velocity: 100,
    });
    assert_eq!(e.voice_state(0), (Some(69), true));
    let mut e1 = ready(ideal(FS), &[]);
    e1.handle(Event::NoteOn {
        note: 60,
        velocity: 100,
    });
    let one = rms(&render(&mut e1, 0.3)[(0.1 * FS) as usize..]);
    assert!(five > 1.8 * one, "five voices {five} vs one {one}");
}

#[test]
fn unison_plays_lowest_key_on_all_voices() {
    let mut e = ready(ideal(FS), &[("unison", 1.0)]);
    e.handle(Event::NoteOn {
        note: 60,
        velocity: 100,
    });
    e.handle(Event::NoteOn {
        note: 48,
        velocity: 100,
    });
    let y = render(&mut e, 0.6);
    let tail = &y[(0.1 * FS) as usize..];
    let c = cents(pitch(tail, FS), expected_hz(48));
    assert!(c.abs() < 1.0, "unison pitch {c:.3} cents");
    let mut e1 = ready(ideal(FS), &[]);
    e1.handle(Event::NoteOn {
        note: 48,
        velocity: 100,
    });
    let one = rms(&render(&mut e1, 0.6)[(0.1 * FS) as usize..]);
    // Five identical voices (slop 0) in phase: five times one voice's level.
    let r = rms(tail) / one;
    assert!((r - 5.0).abs() < 0.25, "unison/one = {r}");
    // Releasing 48 glides (GLIDE 0: steps) back to 60, still held.
    e.handle(Event::NoteOff { note: 48 });
    let y = render(&mut e, 0.5);
    let c = cents(pitch(&y[(0.1 * FS) as usize..], FS), expected_hz(60));
    assert!(c.abs() < 1.0, "after release {c:.3} cents");
}

#[test]
fn unison_glide_takes_time() {
    let mut e = ready(ideal(FS), &[("unison", 1.0), ("glide", 8.0)]);
    e.handle(Event::NoteOn {
        note: 48,
        velocity: 100,
    });
    render(&mut e, 2.0);
    e.handle(Event::NoteOff { note: 48 });
    e.handle(Event::NoteOn {
        note: 72,
        velocity: 100,
    });
    let y = render(&mut e, 0.25);
    // Still well below the target in the first 0.25 s of a two-octave glide.
    let c = cents(pitch(&y, FS), expected_hz(72));
    assert!(c < -200.0, "glide too fast: {c:.1} cents");
}

#[test]
fn seeded_and_reproducible() {
    let play = |seed| {
        let mut e = ready(
            Engine::with_options(
                FS,
                Options {
                    seed,
                    ..Options::default()
                },
            ),
            &[("mix_noise", 5.0)],
        );
        e.handle(Event::NoteOn {
            note: 60,
            velocity: 100,
        });
        e.handle(Event::NoteOn {
            note: 64,
            velocity: 100,
        });
        render(&mut e, 0.3)
    };
    let (a, b, c) = (play(1), play(1), play(2));
    assert_eq!(a, b);
    assert_ne!(a, c);
}

#[test]
fn a440_reference() {
    let mut e = ready(ideal(FS), &[("a440", 1.0)]);
    let y = render(&mut e, 0.5);
    let tail = &y[(0.1 * FS) as usize..];
    assert!(cents(pitch(tail, FS), f64::from(A440_HZ)).abs() < 0.5);
    assert!((f64::from(A440_HZ) - 439.99).abs() < 0.01);
}

#[test]
fn set_by_id() {
    let mut e = Engine::new(FS);
    assert_eq!(e.set("filter_cutoff", 3.0), SetResult::Patch);
    assert_eq!(e.patch().filter_cutoff, 3.0);
    assert_eq!(e.set("volume", 4.0), SetResult::Live);
    assert_eq!(e.set("osc_a_pw", 99.0), SetResult::Patch);
    assert_eq!(e.patch().osc_a_pw, 10.0);
    assert_eq!(e.set("no_such_control", 1.0), SetResult::Unknown);
    e.handle(Event::NoteOn {
        note: 60,
        velocity: 100,
    });
    e.handle(Event::NoteOn {
        note: 62,
        velocity: 100,
    });
    assert_eq!(e.set("retune", 1.0), SetResult::Retune);
    assert_eq!(e.voice_state(1), (None, false));
}

/// Worst case for level: five voices, every source at full, resonance at the top.
#[test]
fn full_patch_stays_below_full_scale() {
    for fs in [44_100.0, 96_000.0] {
        let e = Engine::new(fs);
        let controls = [
            ("osc_a_saw", 1.0),
            ("osc_a_pulse", 1.0),
            ("osc_b_saw", 1.0),
            ("osc_b_tri", 1.0),
            ("osc_b_pulse", 1.0),
            ("mix_osc_b", 10.0),
            ("mix_noise", 10.0),
            ("filter_resonance", 10.0),
            ("filter_env_amount", 10.0),
            ("pmod_osc_b", 10.0),
            ("pmod_filt_env", 10.0),
            ("pmod_freq_a", 1.0),
            ("pmod_pw_a", 1.0),
            ("pmod_filter", 1.0),
            ("wmod_freq_a", 1.0),
            ("wmod_filter", 1.0),
            ("mod_wheel", 1.0),
            ("volume", 10.0),
            ("a440", 1.0),
            ("osc_a_sync", 1.0),
        ];
        let mut e = ready(e, &controls);
        for k in [36u8, 48, 60, 72, 84] {
            e.handle(Event::NoteOn {
                note: k,
                velocity: 127,
            });
        }
        let y = render(&mut e, 1.0);
        let peak = y.iter().fold(0.0f32, |m, v| m.max(v.abs()));
        assert!(y.iter().all(|v| v.is_finite()));
        assert!(peak < 1.0, "fs {fs}: peak {peak}");
        assert!(rms(&y) > 0.05);
    }
}

