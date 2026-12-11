//! P4.10 drift report: walks the pitch drift of 10 oscillators (5 voices x A/B) for one
//! hour at the 128-sample control rate at slop 0, 1 and 2, and renders voice 0 OSC A at
//! 440 Hz with drift for 10 minutes to check that the measured pitch follows it. Prints
//! JSON (read by tests/python/test_p4_drift.py).

use dsp::blosc::{BlOsc, VoiceOsc};
use dsp::drift::{OscDrift, start_phase};

const SEED: u64 = 0x5eed_0410;
const FS: f32 = 48_000.0;
const BLOCK: usize = 128;

fn main() {
    let rate = FS / BLOCK as f32;
    let steps = (3600.0 * rate) as usize;
    let mut rows = Vec::new();
    for (key, slop) in [("slop_0", 0.0f32), ("slop_1", 1.0), ("slop_2", 2.0)] {
        let (mut sum2, mut n, mut max_abs) = (0.0f64, 0usize, 0.0f64);
        let mut phases = Vec::new();
        for voice in 0..5u32 {
            for osc in 0..2 {
                let mut d = OscDrift::new(SEED, voice, osc, slop, rate);
                for _ in 0..steps {
                    let c = d.next_v() as f64 * 1200.0;
                    sum2 += c * c;
                    max_abs = max_abs.max(c.abs());
                    n += 1;
                }
                phases.push(format!("{:.6}", start_phase(SEED, voice, osc, slop)));
            }
        }
        rows.push(format!(
            "  \"{key}\": {{\"rms_cents\": {:.6}, \"max_abs_cents\": {max_abs:.6}, \"start_phases\": [{}]}}",
            (sum2 / n as f64).sqrt(),
            phases.join(", ")
        ));
    }

    // Audio: measured pitch per 1 s window vs the mean drift in that window.
    let mut d = OscDrift::new(SEED, 0, 0, 1.0, rate);
    let mut o: VoiceOsc = BlOsc::new(FS, start_phase(SEED, 0, 0, 1.0), 2.5);
    let secs = 600usize;
    let (mut worst, mut f) = (0.0f64, 440.0f32);
    let (mut drift_sum, mut drift_n) = (0.0f64, 0usize);
    let (mut first, mut last, mut count) = (None::<f64>, 0.0f64, 0usize);
    let mut sec = 0usize;
    for i in 0..secs * FS as usize {
        if i % BLOCK == 0 {
            let v = d.next_v();
            f = 440.0 * libm::exp2f(v);
        }
        drift_sum += (f as f64 / 440.0).log2() * 1200.0;
        drift_n += 1;
        o.step(f, 2.5);
        if let Some(x) = o.last_reset() {
            let t = i as f64 + x as f64;
            if first.is_none() {
                first = Some(t);
            } else {
                count += 1;
            }
            last = t;
        }
        if (i + 1) % FS as usize == 0 {
            if let Some(t0) = first {
                let hz = count as f64 * FS as f64 / (last - t0);
                let cents = (hz / 440.0).log2() * 1200.0;
                let expect = drift_sum / drift_n as f64;
                if sec > 0 {
                    worst = worst.max((cents - expect).abs());
                }
            }
            first = None;
            count = 0;
            drift_sum = 0.0;
            drift_n = 0;
            sec += 1;
        }
    }
    rows.push(format!(
        "  \"audio\": {{\"seconds\": {secs}, \"max_window_error_cents\": {worst:.6}}}"
    ));
    println!("{{\n{}\n}}", rows.join(",\n"));
}
