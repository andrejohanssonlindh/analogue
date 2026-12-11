//! P5.5a passband distortion: a 220 Hz sine through the nonlinear ladder (cutoff 1 kHz
//! and 2 kHz, RESONANCE 0 and 5), drive 0.5-8x nominal; 2nd and 3rd harmonic levels in dB
//! relative to the fundamental (DFT over whole periods after settling).
//!
//! Usage: filter_thd <rate> [<asymmetry, default STAGE_ASYM>]   prints JSON.

use dsp::filter::{NlLadder4, STAGE_ASYM, resonance_k};

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let rate: f64 = a[1].parse().unwrap();
    let asym: f32 = a.get(2).map_or(STAGE_ASYM, |v| v.parse().unwrap());
    let f0 = 220.0f64;
    let mut rows = Vec::new();
    for fc in [1000.0f32, 2000.0] {
        for knob in [0.0f32, 5.0] {
            for drive in [0.5f64, 1.0, 2.0, 4.0, 8.0] {
                let mut f = NlLadder4::new();
                f.set_asymmetry(asym);
                f.set(fc, rate as f32, resonance_k(knob));
                let per = rate / f0;
                let n0 = (0.2 * rate) as usize;
                let n = ((0.5 * rate / per).floor() * per) as usize;
                let mut h = [(0.0f64, 0.0f64); 3];
                for i in 0..n0 + n {
                    let ph = 2.0 * core::f64::consts::PI * f0 * i as f64 / rate;
                    let y = f.process((drive * ph.sin()) as f32) as f64;
                    if i >= n0 {
                        for (m, hm) in h.iter_mut().enumerate() {
                            let p = (m + 1) as f64 * ph;
                            hm.0 += y * p.cos();
                            hm.1 += y * p.sin();
                        }
                    }
                }
                let mag: Vec<f64> = h.iter().map(|(r, i)| (r * r + i * i).sqrt()).collect();
                rows.push(format!(
                    "  {{\"fc\": {fc}, \"knob\": {knob}, \"drive\": {drive}, \"h2_db\": {:.2}, \"h3_db\": {:.2}}}",
                    20.0 * (mag[1] / mag[0]).log10(),
                    20.0 * (mag[2] / mag[0]).log10()
                ));
            }
        }
    }
    println!("{{\"asym\": {asym}, \"rows\": [\n{}\n]}}", rows.join(",\n"));
}
