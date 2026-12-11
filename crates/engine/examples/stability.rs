//! P13.2 long-run stability: a held four-note chord with slow modulation for `--minutes`
//! (60 for the task), 48 kHz, slop 1, default settings.
//!
//! Records, as JSON on stdout (or `--out path`):
//! - per minute: RMS and mean (DC) of the output;
//! - per second: the pitch drift of every oscillator of the held voices, cents.
//!
//! tools/stability_report.py turns it into the pass/fail figures.
//! Usage: stability [--minutes M] [--seed S] [--out path]

use engine::{BLOCK_FRAMES, Engine, Event, Options, Settings};
use std::fmt::Write as _;

const FS: f64 = 48_000.0;
const CHORD: [u8; 4] = [48, 55, 60, 64];

/// Slow modulation: a 0.1 Hz-ish LFO on cutoff and both pulse widths through the wheel,
/// poly-mod from Osc B (slow, in LO FREQ) on Osc A pulse width, resonance, detune.
const PATCH: &[(&str, f32)] = &[
    ("osc_a_saw", 1.0),
    ("osc_a_pulse", 1.0),
    ("osc_b_saw", 1.0),
    ("osc_b_fine", 0.5),
    ("mix_osc_a", 7.0),
    ("mix_osc_b", 7.0),
    ("mix_noise", 0.5),
    ("filter_cutoff", 6.0),
    ("filter_resonance", 4.0),
    ("filter_kbd", 1.0),
    ("filter_sustain", 10.0),
    ("lfo_freq", 1.0),
    ("lfo_tri", 1.0),
    ("wmod_filter", 1.0),
    ("wmod_pw_a", 1.0),
    ("wmod_source_mix", 0.0),
    ("mod_wheel", 0.4),
];

fn main() {
    let mut minutes = 60usize;
    let mut seed = 1u64;
    let mut out = None;
    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        let mut v = || args.next().expect("value");
        match a.as_str() {
            "--minutes" => minutes = v().parse().unwrap(),
            "--seed" => seed = v().parse().unwrap(),
            "--out" => out = Some(v()),
            _ => panic!("unknown argument {a}"),
        }
    }
    let mut e = Engine::with_options(
        FS,
        Options {
            seed,
            settings: Settings::default(),
        },
    );
    for &(id, v) in PATCH {
        e.set(id, v);
    }
    e.settle(1.0);
    for k in CHORD {
        e.handle(Event::NoteOn {
            note: k,
            velocity: 100,
        });
    }
    let voices = CHORD.len();
    let mut buf = [0.0f32; BLOCK_FRAMES];
    let blocks_per_s = FS as usize / BLOCK_FRAMES; // 375
    let (mut s1, mut s2, mut n) = (0.0f64, 0.0f64, 0usize);
    let mut minute_rms = Vec::with_capacity(minutes);
    let mut minute_dc = Vec::with_capacity(minutes);
    let mut drift: Vec<Vec<f32>> = vec![Vec::with_capacity(minutes * 60); voices * 2];
    let mut non_finite = 0u64;
    for sec in 0..minutes * 60 {
        for _ in 0..blocks_per_s {
            e.process(&mut buf);
            for &x in &buf {
                if !x.is_finite() {
                    non_finite += 1;
                    continue;
                }
                let x = f64::from(x);
                s1 += x;
                s2 += x * x;
                n += 1;
            }
        }
        for v in 0..voices {
            let (a, b) = e.voice_drift_v(v);
            drift[2 * v].push(a * 1200.0);
            drift[2 * v + 1].push(b * 1200.0);
        }
        if (sec + 1) % 60 == 0 {
            let c = n.max(1) as f64;
            minute_rms.push((s2 / c).sqrt());
            minute_dc.push(s1 / c);
            (s1, s2, n) = (0.0, 0.0, 0);
        }
    }
    let list = |xs: &[f64]| {
        xs.iter()
            .map(|x| format!("{x:.7}"))
            .collect::<Vec<_>>()
            .join(", ")
    };
    let mut j = String::new();
    write!(
        j,
        "{{\"minutes\": {minutes}, \"seed\": {seed}, \"slop\": 1.0, \"voices\": {voices}, \
         \"non_finite\": {non_finite},\n \"minute_rms\": [{}],\n \"minute_dc\": [{}],\n \"drift_cents\": [",
        list(&minute_rms),
        list(&minute_dc)
    )
    .unwrap();
    for (i, d) in drift.iter().enumerate() {
        let xs: Vec<f64> = d.iter().map(|&x| f64::from(x)).collect();
        write!(j, "{}\n  [{}]", if i > 0 { "," } else { "" }, list(&xs)).unwrap();
    }
    j.push_str("]}\n");
    match out {
        Some(p) => std::fs::write(p, j).unwrap(),
        None => print!("{j}"),
    }
}
