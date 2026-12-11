//! P6.4 click cases: a sine (the click detector's valid source, D-002) through the final
//! VCA driven by the amplifier ADSR, 48 kHz. Every case is rendered with its events shifted
//! by 0, 1/8, 1/4 and 3/8 of a cycle (P6.4a: unshifted, every event fell on a zero
//! crossing). Writes <dir>/<case>_<f0>_p<k>.f32 for tools/env_click_report.py and prints
//! JSON: for each render, the times of the envelope's stage changes (segment boundaries).
//!
//! Usage: env_clicks <dir>

use dsp::env::{Adsr, Stage, effective_release_knob};
use dsp::vca::FinalVca;
use std::io::Write;

const FS: f32 = 48_000.0;

/// (case, attack, decay, sustain, release knobs, gate events in seconds: (time, on)).
type Case = (&'static str, f32, f32, f32, f32, &'static [(f32, bool)]);

const CASES: &[Case] = &[
    // Moderate settings: no clicks.
    ("moderate", 2.0, 4.0, 5.0, 3.0, &[(0.1, true), (0.6, false)]),
    // Retrigger in the middle of a long release: the attack starts from the current level.
    (
        "retrigger_in_release",
        2.0,
        4.0,
        5.0,
        6.0,
        &[(0.1, true), (0.4, false), (0.6, true), (0.9, false)],
    ),
    // New gate edge in the middle of the attack and the decay.
    (
        "retrigger_in_attack",
        4.0,
        4.0,
        5.0,
        3.0,
        &[(0.1, true), (0.15, false), (0.1501, true), (0.5, false)],
    ),
    // RELEASE switch off: minimal release, "no audible whack" [S3 2-9].
    (
        "release_switch_off",
        2.0,
        4.0,
        10.0,
        7.0,
        &[(0.1, true), (0.6, false)],
    ),
    // Fastest attack (knob 0): allowed to click (PLAN Phase 6).
    (
        "fastest_attack",
        0.0,
        4.0,
        10.0,
        3.0,
        &[(0.1, true), (0.6, false)],
    ),
];

fn main() {
    let dir = std::path::PathBuf::from(std::env::args().nth(1).expect("dir"));
    let mut json = Vec::new();
    for &f0 in &[110.0f32, 440.0, 880.0] {
        for k in 0..4usize {
            let shift = k as f32 / 8.0 / f0;
            for &(name, a, d, s, r, events) in CASES {
                let release = if name == "release_switch_off" {
                    effective_release_knob(false, false, r)
                } else {
                    r
                };
                let mut env = Adsr::new(FS);
                env.set_knobs(a, d, s, release);
                let vca = FinalVca::new();
                let n = (1.2 * FS) as usize;
                let mut y = Vec::with_capacity(n);
                let mut bounds = Vec::new();
                let mut stage = Stage::Idle;
                for i in 0..n {
                    let t = i as f32 / FS;
                    for &(te, on) in events {
                        if i == ((te + shift) * FS) as usize {
                            env.gate(on);
                        }
                    }
                    let x = 0.5 * libm::sinf(2.0 * core::f32::consts::PI * f0 * t);
                    y.push(vca.process(x, env.process()));
                    if env.stage() != stage {
                        stage = env.stage();
                        bounds.push(format!("{t:.5}"));
                    }
                }
                let id = format!("{name}_{f0}_p{k}");
                json.push(format!("  \"{id}\": [{}]", bounds.join(", ")));
                write(&dir, &id, &y);
            }
            // Reference: the VCA opened and closed instantly (the "whack" of S3 2-9).
            let vca = FinalVca::new();
            let (on, off) = (0.1 + shift, 0.6 + shift);
            let y: Vec<f32> = (0..(1.2 * FS) as usize)
                .map(|i| {
                    let t = i as f32 / FS;
                    let env = if (on..off).contains(&t) { 1.0 } else { 0.0 };
                    vca.process(0.5 * libm::sinf(2.0 * core::f32::consts::PI * f0 * t), env)
                })
                .collect();
            let id = format!("instant_gate_{f0}_p{k}");
            json.push(format!("  \"{id}\": [{on:.5}, {off:.5}]"));
            write(&dir, &id, &y);
        }
    }
    println!("{{\n{}\n}}", json.join(",\n"));
}

fn write(dir: &std::path::Path, name: &str, y: &[f32]) {
    let mut f = std::fs::File::create(dir.join(format!("{name}.f32"))).unwrap();
    for v in y {
        f.write_all(&v.to_le_bytes()).unwrap();
    }
}
