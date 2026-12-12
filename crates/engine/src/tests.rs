//! P9.1 engine tests: pitch, polyphony, unison, release, determinism, rates, levels.

use super::*;

const FS: f64 = 48_000.0;

fn ideal(fs: f64) -> Engine {
    Engine::with_options(
        fs,
        Options {
            settings: Settings {
                slop: 0.0,
                ..Settings::default()
            },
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

// ---------------------------------------------------------------- P9.3 global settings

fn with(settings: Settings) -> Engine {
    Engine::with_options(
        FS,
        Options {
            settings,
            ..Options::default()
        },
    )
}

fn note_rms(e: &mut Engine, note: u8, velocity: u8) -> (f64, f64) {
    e.settle(SETTLE_S);
    e.handle(Event::NoteOn { note, velocity });
    let y = render(e, 0.6);
    let tail = &y[(0.1 * FS) as usize..];
    (rms(tail), pitch(tail, FS))
}

#[test]
fn setting_slop() {
    // Slop 0 (no drift, no part spread) plays and stays finite.
    let ideal = Settings {
        slop: 0.0,
        ..Settings::default()
    };
    let mut a = with(ideal);
    a.settle(0.2);
    a.handle(Event::NoteOn {
        note: 60,
        velocity: 100,
    });
    a.handle(Event::NoteOn {
        note: 60 + 12,
        velocity: 100,
    });
    let ya = render(&mut a, 0.2);
    assert!(ya.iter().all(|v| v.is_finite()));
    // Pitch spread grows with slop: voice-to-voice tuning error at slop 2 > at slop 0.
    let spread = |slop: f32| {
        let mut hz = Vec::new();
        for v in 0..5u8 {
            let mut e = with(Settings {
                slop,
                ..Settings::default()
            });
            // Occupy voices 0..v with silent-ish notes, then measure voice v on C4.
            for k in 0..v {
                e.handle(Event::NoteOn {
                    note: 20 + k,
                    velocity: 100,
                });
                e.handle(Event::NoteOff { note: 20 + k });
            }
            e.set("amp_release", 0.0);
            hz.push(note_rms(&mut e, 60, 100).1);
        }
        let m = hz.iter().sum::<f64>() / hz.len() as f64;
        hz.iter().map(|h| cents(*h, m).abs()).fold(0.0, f64::max)
    };
    let (s0, s2) = (spread(0.0), spread(2.0));
    assert!(s0 < 0.05, "slop 0 spread {s0} cents");
    assert!(s2 > 0.5, "slop 2 spread {s2} cents");
    // Changing slop at run time gives the same engine as building with it.
    let mut c = with(ideal);
    c.set_settings(&Settings { slop: 1.5, ..ideal });
    let mut d = with(Settings { slop: 1.5, ..ideal });
    assert_eq!(note_rms(&mut c, 64, 100), note_rms(&mut d, 64, 100));
}

#[test]
fn setting_stepped_knobs() {
    let cutoff_after = |stepped: bool, knob: f32| {
        let mut e = with(Settings {
            slop: 0.0,
            stepped,
            ..Settings::default()
        });
        e.set("filter_cutoff", knob);
        e.handle(Event::NoteOn {
            note: 60,
            velocity: 100,
        });
        render(&mut e, 0.05);
        e.voice_cutoff_hz(0)
    };
    // Stepped: 5.02 and 5.0 are the same code (60); smooth: they differ.
    assert_eq!(cutoff_after(true, 5.02), cutoff_after(true, 5.0));
    assert!(cutoff_after(false, 5.02) > cutoff_after(false, 5.0) * 1.0005);
    // Code 61 is one semitone above code 60 in both modes.
    let r = cutoff_after(true, 61.0 / 12.0) / cutoff_after(true, 5.0);
    assert!((r.log2() * 12.0 - 1.0).abs() < 1e-3, "{r}");
    // A knob move is smoothed (D-003): it starts at the next control block (≤ 128
    // samples), ramps over one block into a 5 ms one-pole. 6 ms after a cutoff jump the
    // ladder is on its way; after 50 ms it has arrived.
    let mut e = with(Settings {
        slop: 0.0,
        ..Settings::default()
    });
    e.set("filter_cutoff", 2.0);
    e.handle(Event::NoteOn {
        note: 60,
        velocity: 100,
    });
    render(&mut e, 0.1);
    let lo = e.voice_cutoff_hz(0);
    e.set("filter_cutoff", 8.0);
    render(&mut e, 0.006);
    let mid = e.voice_cutoff_hz(0);
    render(&mut e, 0.05);
    let hi = e.voice_cutoff_hz(0);
    assert!(
        mid > 1.5 * lo && mid < 0.5 * hi,
        "lo {lo} mid {mid} hi {hi}"
    );
    assert!((hi / cutoff_after(false, 8.0) - 1.0).abs() < 1e-3);
}

#[test]
fn setting_quality() {
    for (q, ratio) in [(Quality::Standard, 2), (Quality::High, 4)] {
        let mut e = with(Settings {
            slop: 0.0,
            quality: q,
            ..Settings::default()
        });
        assert_eq!(e.voices[0].factor().ratio(), ratio);
        let (r, hz) = note_rms(&mut e, 60, 100);
        assert!(r > 0.02);
        assert!(cents(hz, expected_hz(60)).abs() < 1.0, "{q:?}");
    }
    // Switching at run time keeps playing.
    let mut e = with(Settings {
        slop: 0.0,
        ..Settings::default()
    });
    e.handle(Event::NoteOn {
        note: 60,
        velocity: 100,
    });
    render(&mut e, 0.1);
    e.set_settings(&Settings {
        quality: Quality::Standard,
        ..*e.settings()
    });
    assert_eq!(e.voices[0].factor().ratio(), 2);
    let y = render(&mut e, 0.2);
    assert!(y.iter().all(|v| v.is_finite()) && rms(&y) > 0.02);
}

#[test]
fn setting_voice_count() {
    for n in [1usize, 8, 10] {
        let mut e = with(Settings {
            voices: n,
            ..Settings::default()
        });
        assert_eq!(e.voices(), n);
        for k in 0..n as u8 {
            e.handle(Event::NoteOn {
                note: 48 + k,
                velocity: 100,
            });
        }
        assert_eq!(e.voice_state(n - 1), (Some(48 + n as u8 - 1), true));
        // One more key steals voice 1.
        e.handle(Event::NoteOn {
            note: 100,
            velocity: 100,
        });
        assert_eq!(e.voice_state(0), (Some(100), true));
    }
    let mut e = with(Settings::default());
    e.set_settings(&Settings {
        voices: 99,
        ..Settings::default()
    });
    assert_eq!(e.voices(), alloc::MAX_VOICES);
}

#[test]
fn setting_tuning_reference() {
    for a4 in [432.0f32, 442.0] {
        let mut e = with(Settings {
            slop: 0.0,
            a4_hz: a4,
            ..Settings::default()
        });
        let (_, hz) = note_rms(&mut e, 60, 100);
        let want = expected_hz(60) * f64::from(a4) / 440.0;
        assert!(
            cents(hz, want).abs() < 1.0,
            "A4 {a4}: {:.3} cents",
            cents(hz, want)
        );
    }
    // Clamped to about ±1 semitone; the A-440 reference tone is the crystal, unchanged.
    let s = Settings {
        a4_hz: 500.0,
        ..Settings::default()
    }
    .clamped();
    assert_eq!(s.a4_hz, settings::A4_MAX_HZ);
}

#[test]
fn setting_midi_channel() {
    let omni = Settings::default();
    assert!((1..=16).all(|ch| omni.accepts_channel(ch)));
    let ch3 = Settings {
        midi_channel: 3,
        ..Settings::default()
    };
    assert!(ch3.accepts_channel(3) && !ch3.accepts_channel(4));
    assert_eq!(
        Settings {
            midi_channel: 40,
            ..Settings::default()
        }
        .clamped()
        .midi_channel,
        16
    );
}

#[test]
fn setting_velocity() {
    let level = |velocity_on: bool, vel: u8| {
        let mut e = with(Settings {
            slop: 0.0,
            velocity: velocity_on,
            ..Settings::default()
        });
        note_rms(&mut e, 60, vel).0
    };
    // Off (rev3 default): velocity does nothing.
    assert_eq!(level(false, 20), level(false, 127));
    // On: level proportional to velocity (D-041).
    let r = level(true, 32) / level(true, 127);
    assert!((r - 32.0 / 127.0).abs() < 0.01, "ratio {r}");
}

// ---------------------------------------------------------------- P9.4 Retune

/// Retune puts every oscillator's drift back to zero and re-measures the tuning, so the
/// pitch returns to what TUNE leaves (the calibration residual), whatever drift had built
/// up; voice assignment restarts at voice 1 (D-009, SPEC §3.6).
#[test]
fn retune_covers_voices_above_the_count() {
    // P9.6 verifier note: Retune with the voice count lowered must still zero the drift
    // of the voices above it, or they come back detuned when the count is raised.
    let five = Settings {
        slop: 2.0,
        ..Settings::default()
    };
    let mut e = with(five);
    e.settle(8.0);
    assert!(e.voice_drift_v(4) != (0.0, 0.0));
    e.set_settings(&Settings { voices: 2, ..five });
    e.handle(Event::Retune);
    e.set_settings(&five);
    for i in 0..5 {
        assert_eq!(e.voice_drift_v(i), (0.0, 0.0), "voice {i}");
    }
}

#[test]
fn retune_resets_drift() {
    let settings = Settings {
        slop: 2.0,
        voices: 2,
        ..Settings::default()
    };
    let mut e = with(settings);
    // Let drift build up (random walk, τ = 60 s): 8 s at slop 2 is a few cents.
    e.settle(8.0);
    let worst = (0..2)
        .map(|i| {
            let (a, b) = e.voice_drift_v(i);
            a.abs().max(b.abs())
        })
        .fold(0.0f32, f32::max);
    assert!(
        worst * 1200.0 > 0.3,
        "drift built up only {:.3} cents",
        worst * 1200.0
    );
    e.handle(Event::NoteOn {
        note: 60,
        velocity: 100,
    });
    e.handle(Event::NoteOn {
        note: 62,
        velocity: 100,
    });
    e.handle(Event::Retune);
    for i in 0..2 {
        assert_eq!(e.voice_drift_v(i), (0.0, 0.0), "voice {i}");
        assert_eq!(e.voice_state(i), (None, false));
    }
    // After Retune, C4 (CV 4 V, an octave point TUNE measures) sounds within the
    // calibration residual (≤ 0.39 cents at slop 2, reports/osc-tuning.json) plus the
    // drift that builds up again during the 0.3 s window.
    e.handle(Event::NoteOn {
        note: 60,
        velocity: 100,
    });
    let y = render(&mut e, 0.35);
    let c = cents(pitch(&y[(0.05 * FS) as usize..], FS), expected_hz(60));
    assert!(c.abs() < 1.0, "after retune {c:.3} cents");
}

// ---------------------------------------------------------------- P9.5 lane ladders

/// D-042: the engine runs the voices' ladders four to a SIMD vector. Against the same
/// engine with each voice's scalar ladder, a full-modulation patch with five notes and
/// resonance near self-oscillation, at both qualities, differs by less than -60 dB re peak.
#[test]
fn lane_ladders_match_scalar_ladders() {
    for q in [Quality::High, Quality::Standard] {
        let mk = |scalar: bool| {
            let mut e = with(Settings {
                quality: q,
                voices: 5,
                ..Settings::default()
            });
            e.scalar_ladders = scalar;
            for (id, v) in [
                ("osc_a_saw", 1.0),
                ("osc_a_pulse", 1.0),
                ("osc_a_sync", 1.0),
                ("osc_b_saw", 1.0),
                ("osc_b_tri", 1.0),
                ("mix_osc_b", 7.0),
                ("mix_noise", 3.0),
                ("filter_cutoff", 5.0),
                ("filter_resonance", 7.5),
                ("filter_env_amount", 5.0),
                ("pmod_osc_b", 4.0),
                ("pmod_filt_env", 4.0),
                ("pmod_freq_a", 1.0),
                ("pmod_filter", 1.0),
                ("wmod_filter", 1.0),
                ("lfo_freq", 6.0),
                ("mod_wheel", 0.4),
            ] {
                e.set(id, v);
            }
            e.settle(0.2);
            for k in [48u8, 55, 60, 64, 67] {
                e.handle(Event::NoteOn {
                    note: k,
                    velocity: 100,
                });
            }
            render(&mut e, 1.0)
        };
        let (a, b) = (mk(false), mk(true));
        let peak = b.iter().fold(0.0f32, |m, v| m.max(v.abs()));
        let err = a
            .iter()
            .zip(&b)
            .fold(0.0f32, |m, (x, y)| m.max((x - y).abs()));
        let db = 20.0 * (err / peak).log10();
        assert!(
            peak > 0.05 && db < -60.0,
            "{q:?}: peak {peak} diff {db:.1} dB"
        );
    }
}

/// P13.3: the lane-wise resamplers give the same output, bit for bit, as each voice's
/// own resamplers. Both qualities, full modulation, 5 and 7 voices (a partly filled
/// second lane group), a quality switch and a slop change on the way.
#[test]
fn lane_resamplers_match_voice_resamplers_bit_for_bit() {
    for voices in [5usize, 7] {
        let mk = |per_voice: bool| {
            let mut e = with(Settings {
                quality: Quality::High,
                voices,
                ..Settings::default()
            });
            e.voice_resamplers = per_voice;
            for (id, v) in [
                ("osc_a_saw", 1.0),
                ("osc_a_pulse", 1.0),
                ("osc_a_sync", 1.0),
                ("osc_b_saw", 1.0),
                ("osc_b_tri", 1.0),
                ("mix_osc_b", 7.0),
                ("mix_noise", 3.0),
                ("filter_cutoff", 5.0),
                ("filter_resonance", 7.5),
                ("filter_env_amount", 5.0),
                ("pmod_osc_b", 4.0),
                ("pmod_filt_env", 4.0),
                ("pmod_freq_a", 1.0),
                ("pmod_filter", 1.0),
                ("wmod_filter", 1.0),
                ("lfo_freq", 6.0),
                ("mod_wheel", 0.4),
            ] {
                e.set(id, v);
            }
            e.settle(0.1);
            let notes = [48u8, 55, 60, 64, 67, 71, 74];
            for &k in &notes[..voices] {
                e.handle(Event::NoteOn {
                    note: k,
                    velocity: 100,
                });
            }
            let mut y = render(&mut e, 0.3);
            let s = *e.settings();
            e.set_settings(&Settings {
                quality: Quality::Standard,
                ..s
            });
            for &k in &notes[..voices] {
                e.handle(Event::NoteOn {
                    note: k,
                    velocity: 100,
                });
            }
            y.extend(render(&mut e, 0.3));
            e.set_settings(&Settings {
                quality: Quality::High,
                slop: 0.5,
                ..s
            });
            for &k in &notes[..voices] {
                e.handle(Event::NoteOn {
                    note: k,
                    velocity: 100,
                });
            }
            y.extend(render(&mut e, 0.3));
            y
        };
        let (a, b) = (mk(false), mk(true));
        assert_eq!(a.len(), b.len());
        let peak = b.iter().fold(0.0f32, |m, v| m.max(v.abs()));
        assert!(peak > 0.05, "{voices} voices: silent ({peak})");
        let first = a
            .iter()
            .zip(&b)
            .position(|(x, y)| x.to_bits() != y.to_bits());
        assert_eq!(
            first, None,
            "{voices} voices: first difference at sample {first:?}"
        );
    }
}

// P15.3: the arpeggiator in the engine (D-053).

/// Keys of the voices with an open gate.
fn gated(e: &Engine) -> Vec<u8> {
    let mut v: Vec<u8> = (0..e.voices())
        .filter_map(|i| match e.voice_state(i) {
            (Some(k), true) => Some(k),
            _ => None,
        })
        .collect();
    v.sort_unstable();
    v
}

/// Render `samples` one at a time, recording the gated keys after each sample.
fn gated_track(e: &mut Engine, samples: usize) -> Vec<Vec<u8>> {
    let mut buf = [0.0f32; 1];
    (0..samples)
        .map(|_| {
            e.process(&mut buf);
            gated(e)
        })
        .collect()
}

#[test]
fn arp_plays_the_held_keys_in_steps() {
    // 120 BPM 1/16 = 6000 samples per step at 48 kHz; gate 50 %: 3000 on.
    let mut e = ready(ideal(FS), &[("arp_on", 1.0)]);
    for k in [64u8, 60, 67] {
        e.handle(Event::NoteOn {
            note: k,
            velocity: 100,
        });
    }
    let t = gated_track(&mut e, 18_001);
    assert_eq!(t[0], [60]);
    assert_eq!(t[2_998], [60]);
    assert_eq!(t[3_000], Vec::<u8>::new());
    assert_eq!(t[6_000], [64]);
    assert_eq!(t[12_000], [67]);
    assert_eq!(t[18_000], [60]);
    // The keys never sound as a chord while the arp has them.
    assert!(t.iter().all(|g| g.len() <= 1));
}

#[test]
fn arp_on_and_off_hand_the_keys_over() {
    let mut e = ready(ideal(FS), &[]);
    for k in [60u8, 64] {
        e.handle(Event::NoteOn {
            note: k,
            velocity: 100,
        });
    }
    let mut buf = [0.0f32; 64];
    e.process(&mut buf);
    assert_eq!(gated(&e), [60, 64], "played as a chord");
    e.set("arp_on", 1.0);
    e.process(&mut buf);
    assert_eq!(gated(&e), [60], "the arp took the keys");
    e.set("arp_on", 0.0);
    e.process(&mut buf);
    assert_eq!(gated(&e), [60, 64], "the held keys sound again");
    e.handle(Event::NoteOff { note: 60 });
    e.handle(Event::NoteOff { note: 64 });
    e.process(&mut buf);
    assert_eq!(gated(&e), Vec::<u8>::new());
}

#[test]
fn arp_on_releases_every_held_voice_also_past_the_arps_key_limit() {
    // Verifier P15.5 finding 4: the arp tracks 16 keys; a 17th held voice must not stay
    // gated after the handover (with the arp on, its note-off never reaches the voices).
    for unison in [0.0, 1.0] {
        let mut e = ready(ideal(FS), &[("unison", unison)]);
        for k in 40u8..57 {
            e.handle(Event::NoteOn {
                note: k,
                velocity: 100,
            });
        }
        let mut buf = [0.0f32; 64];
        e.process(&mut buf);
        e.set("arp_on", 1.0);
        e.process(&mut buf);
        for k in 40u8..57 {
            e.handle(Event::NoteOff { note: k });
        }
        e.process(&mut buf);
        assert_eq!(gated(&e), Vec::<u8>::new(), "unison {unison}");
    }
}

#[test]
fn arp_latch_keeps_playing_after_release() {
    let mut e = ready(
        ideal(FS),
        &[("arp_on", 1.0), ("arp_latch", 1.0), ("arp_gate", 100.0)],
    );
    e.handle(Event::NoteOn {
        note: 60,
        velocity: 100,
    });
    e.handle(Event::NoteOff { note: 60 });
    let t = gated_track(&mut e, 12_001);
    assert_eq!(t[100], [60]);
    assert_eq!(t[12_000], [60], "still playing");
    e.set("arp_latch", 0.0);
    let t = gated_track(&mut e, 10);
    assert_eq!(t[9], Vec::<u8>::new(), "latch off: released notes stop");
}

#[test]
fn arp_render_is_reproducible() {
    let run = || {
        let mut e = ready(
            Engine::new(FS),
            &[("arp_on", 1.0), ("arp_pattern", 6.0), ("arp_octaves", 3.0)],
        );
        for k in [48u8, 55, 60, 63] {
            e.handle(Event::NoteOn {
                note: k,
                velocity: 100,
            });
        }
        render(&mut e, 2.0)
    };
    assert_eq!(run(), run());
}
