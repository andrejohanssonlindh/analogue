//! P9.5 native CPU benchmark: the whole engine, 5 voices, 4x filter oversampling, full
//! modulation (poly-mod to all destinations, wheel-mod to all destinations at full wheel,
//! all waveforms, resonance, filter envelope), five held notes, 48 kHz, one core.
//!
//! Usage: engine_bench [--seconds S] [--quality 2|4] [--voices N] [--metrics path]
//! Prints JSON; with --metrics also writes {"cpu.native_realtime_factor": x}.
//! The figure is machine-dependent: the threshold is for one core of the dev PC.

use engine::{BLOCK_FRAMES, Engine, Event, Options, Quality, Settings};
use std::hint::black_box;
use std::time::Instant;

const FS: f64 = 48_000.0;

/// Full-modulation patch (controls.json ids).
pub const FULL_MOD: &[(&str, f32)] = &[
    ("osc_a_saw", 1.0),
    ("osc_a_pulse", 1.0),
    ("osc_a_sync", 1.0),
    ("osc_b_saw", 1.0),
    ("osc_b_tri", 1.0),
    ("osc_b_pulse", 1.0),
    ("mix_osc_b", 7.0),
    ("mix_noise", 3.0),
    ("filter_cutoff", 5.0),
    ("filter_resonance", 7.0),
    ("filter_env_amount", 5.0),
    ("filter_kbd", 1.0),
    ("filter_attack", 3.0),
    ("filter_decay", 6.0),
    ("filter_sustain", 4.0),
    ("pmod_osc_b", 4.0),
    ("pmod_filt_env", 4.0),
    ("pmod_freq_a", 1.0),
    ("pmod_pw_a", 1.0),
    ("pmod_filter", 1.0),
    ("wmod_freq_a", 1.0),
    ("wmod_freq_b", 1.0),
    ("wmod_pw_a", 1.0),
    ("wmod_pw_b", 1.0),
    ("wmod_filter", 1.0),
    ("wmod_source_mix", 3.0),
    ("lfo_freq", 6.0),
    ("lfo_tri", 1.0),
    ("lfo_saw", 1.0),
    ("mod_wheel", 0.3),
];

fn run(seconds: f64, settings: Settings) -> (f64, f32) {
    let mut e = Engine::with_options(
        FS,
        Options {
            settings,
            ..Options::default()
        },
    );
    for &(id, v) in FULL_MOD {
        e.set(id, v);
    }
    e.settle(0.2);
    for k in [48u8, 55, 60, 64, 67, 71, 74, 79, 83, 86]
        .iter()
        .take(settings.voices)
    {
        e.handle(Event::NoteOn {
            note: *k,
            velocity: 100,
        });
    }
    let mut buf = [0.0f32; BLOCK_FRAMES];
    let blocks = (seconds * FS) as usize / BLOCK_FRAMES;
    let mut acc = 0.0f32;
    let t = Instant::now();
    for _ in 0..blocks {
        e.process(&mut buf);
        acc += buf[0];
    }
    let wall = t.elapsed().as_secs_f64();
    black_box(acc);
    ((blocks * BLOCK_FRAMES) as f64 / FS / wall, acc)
}

fn main() {
    let mut seconds = 10.0;
    let mut settings = Settings::default();
    let mut metrics = None;
    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        let mut v = || args.next().expect("value");
        match a.as_str() {
            "--seconds" => seconds = v().parse().unwrap(),
            "--voices" => settings.voices = v().parse().unwrap(),
            "--quality" => {
                settings.quality = if v() == "2" {
                    Quality::Standard
                } else {
                    Quality::High
                }
            }
            "--metrics" => metrics = Some(v()),
            _ => panic!("unknown argument {a}"),
        }
    }
    // Best of three, after a warm-up run.
    run(1.0, settings);
    let factor = (0..3).map(|_| run(seconds, settings).0).fold(0.0, f64::max);
    let per_sample_ns = 1e9 / (factor * FS);
    println!(
        "{{\"voices\": {}, \"quality\": \"{:?}\", \"seconds\": {seconds}, \
         \"realtime_factor\": {factor:.2}, \"ns_per_output_sample\": {per_sample_ns:.1}, \
         \"ns_per_voice_sample\": {:.1}}}",
        settings.voices,
        settings.quality,
        per_sample_ns / settings.voices as f64
    );
    if let Some(path) = metrics {
        std::fs::write(
            path,
            format!("{{\"cpu.native_realtime_factor\": {factor:.2}}}\n"),
        )
        .unwrap();
    }
}
