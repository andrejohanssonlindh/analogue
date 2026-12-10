//! Zipper-noise test signal for P3.1: a 440 Hz sine (amplitude 0.5) through a gain
//! that follows a knob trajectory updated once per block, via `dsp::smooth::Smoother`.
//!
//! Usage: zipper --out <wav> [--smooth-ms 5] [--levels 0] [--sr 48000] [--block 128]
//!               [--phase 0] [--jump] [--ramp <block>]
//! `--ramp` is the smoother's input ramp in samples (default: the block length; 0 = step).
//! `--levels 0` is smooth mode; N > 1 quantises the gain knob (0..1) to N levels.

use dsp::smooth::{Smoother, Steps};
use std::f64::consts::PI;

/// Knob position (0..1) at time t: hold, slow sweep (0.4 s), hold, fast twist (0.7 in
/// 30 ms), hold, very fast twist (0.4 in 10 ms), hold. With `--jump`, the last twist is
/// an instantaneous jump instead (worst case, e.g. a MIDI controller jump).
fn knob(t: f64, jump: bool) -> f32 {
    let lerp = |a: f64, b: f64, t0: f64, t1: f64| a + (b - a) * ((t - t0) / (t1 - t0));
    (if t < 0.2 {
        0.5
    } else if t < 0.6 {
        lerp(0.5, 0.9, 0.2, 0.6)
    } else if t < 0.9 {
        0.9
    } else if t < 0.93 {
        lerp(0.9, 0.2, 0.9, 0.93)
    } else if t < 1.2 {
        0.2
    } else if t < 1.21 && !jump {
        lerp(0.2, 0.6, 1.2, 1.21)
    } else {
        0.6
    }) as f32
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let get = |name: &str, default: &str| -> String {
        args.iter()
            .position(|a| a == name)
            .and_then(|i| args.get(i + 1).cloned())
            .unwrap_or_else(|| default.to_string())
    };
    let out = get("--out", "");
    if out.is_empty() {
        eprintln!(
            "usage: zipper --out <wav> [--smooth-ms 5] [--levels 0] [--sr 48000] [--block 128]"
        );
        std::process::exit(2);
    }
    let smooth_ms: f32 = get("--smooth-ms", "5").parse().expect("--smooth-ms");
    let levels: u32 = get("--levels", "0").parse().expect("--levels");
    let sr: u32 = get("--sr", "48000").parse().expect("--sr");
    let block: usize = get("--block", "128").parse().expect("--block");
    let phase: f64 = get("--phase", "0").parse().expect("--phase");
    let jump = args.iter().any(|a| a == "--jump");

    let mut gain = Smoother::new(knob(0.0, jump));
    gain.set_time(sr as f32, smooth_ms / 1000.0);
    let ramp: u32 = get("--ramp", &block.to_string()).parse().expect("--ramp");
    gain.set_ramp(ramp);
    if levels > 1 {
        gain.set_steps(Some(Steps {
            min: 0.0,
            max: 1.0,
            levels,
        }));
    }
    gain.reset(knob(0.0, jump));

    let frames = (1.5 * sr as f64) as usize;
    let spec = hound::WavSpec {
        channels: 1,
        sample_rate: sr,
        bits_per_sample: 32,
        sample_format: hound::SampleFormat::Float,
    };
    let mut w = hound::WavWriter::create(&out, spec).expect("create wav");
    let mut g = vec![0.0f32; block];
    let mut n = 0;
    while n < frames {
        let len = block.min(frames - n);
        gain.set_target(knob(n as f64 / sr as f64, jump));
        gain.fill(&mut g[..len]);
        for (i, &gi) in g[..len].iter().enumerate() {
            let t = (n + i) as f64 / sr as f64;
            let s = 0.5 * (2.0 * PI * 440.0 * t + phase).sin() as f32 * gi;
            w.write_sample(s).expect("write");
        }
        n += len;
    }
    w.finalize().expect("finalize");
}
