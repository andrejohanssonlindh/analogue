//! Benchmark for P3.3: cost of denormal protection on a resonant 4-pole filter
//! (8 voices at 48 kHz, 10 s). Scenarios: "decay" (impulse, then silence: the state
//! falls into the subnormal range) and "signal" (continuous noise: no subnormals, so
//! only the protection's own cost shows). Prints JSON, ns per voice-sample, median
//! of 5 runs.

use dsp::denormal::{OFFSET, flush};
use std::hint::black_box;
use std::time::Instant;

const VOICES: usize = 8;
const FRAMES: usize = 480_000;

#[derive(Clone, Copy)]
enum Mode {
    None,
    Flush,
    Offset,
}

fn run(mode: Mode, signal: bool) -> f64 {
    let c = black_box(0.05f32);
    let k = black_box(3.5f32);
    let mut s = [[0.0f32; 4]; VOICES];
    let mut rng = 0x1234_5678u32;
    let inject = if matches!(mode, Mode::Offset) {
        OFFSET
    } else {
        0.0
    };
    let t0 = Instant::now();
    let mut acc = 0.0f32;
    for i in 0..FRAMES {
        let x = if signal {
            rng ^= rng << 13;
            rng ^= rng >> 17;
            rng ^= rng << 5;
            (rng as f32 / u32::MAX as f32 - 0.5) * 0.1
        } else if i == 0 {
            1.0
        } else {
            0.0
        };
        for v in s.iter_mut() {
            let mut u = x - k * v[3] + inject;
            for st in v.iter_mut() {
                let y = *st + c * (u - *st);
                *st = if matches!(mode, Mode::Flush) {
                    flush(y)
                } else {
                    y
                };
                u = *st;
            }
            acc += u;
        }
    }
    black_box(acc);
    t0.elapsed().as_nanos() as f64 / (FRAMES * VOICES) as f64
}

/// Fraction of state values that are subnormal over the unprotected decay.
fn subnormal_fraction() -> f64 {
    let (c, k) = (0.05f32, 3.5f32);
    let mut s = [0.0f32; 4];
    let mut n = 0usize;
    for i in 0..FRAMES {
        let mut u = if i == 0 { 1.0 } else { 0.0 } - k * s[3];
        for st in s.iter_mut() {
            *st += c * (u - *st);
            u = *st;
        }
        n += s.iter().filter(|v| v.is_subnormal()).count();
    }
    n as f64 / (4 * FRAMES) as f64
}

fn main() {
    let mut out = vec![format!(
        "\"decay_none_subnormal_fraction\": {:.4}",
        subnormal_fraction()
    )];
    for (scenario, signal) in [("decay", false), ("signal", true)] {
        for (name, mode) in [
            ("none", Mode::None),
            ("flush", Mode::Flush),
            ("offset", Mode::Offset),
        ] {
            let mut t: Vec<f64> = (0..5).map(|_| run(mode, signal)).collect();
            t.sort_by(|a, b| a.partial_cmp(b).unwrap());
            out.push(format!("\"{scenario}_{name}_ns\": {:.3}", t[2]));
        }
    }
    println!("{{{}}}", out.join(", "));
}
