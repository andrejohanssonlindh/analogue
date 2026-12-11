//! P5.6 audio-rate cutoff FM: a band-limited saw (harmonics below 20 kHz) through the
//! nonlinear ladder while the filter CV is modulated by a sine through the poly-mod path,
//! with coefficients recomputed every sample from `filter_cv` + `cutoff_hz`, through the
//! cutoff smoother as in the voice (P8.3, D-038).
//!
//! Every input frequency is a multiple of g = fs / 1000.5, so the output is periodic in
//! 2001 samples: correct components lie on multiples of g, and anything folded once
//! around fs/2 lands on odd multiples of g/2 (tools/filter_fm_report.py separates them).
//!
//! Usage: filter_fm <dir> <rate>. Writes <dir>/<case>.f32 (settled output, whole periods)
//! and prints JSON per case: peak |y|, worst Newton iterations, all finite.

use dsp::filter::{NR_MAX_ITER, NlLadder4, RES_KNOB_SELF_OSC, cutoff_hz, resonance_k};
use dsp::filter_cv::{CutoffSmoother, FilterCvIn, PMOD_BUS_MAX_V, PMOD_FILTER_GAIN, filter_cv};
use std::io::Write;

const PERIOD: usize = 2001;

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let dir = std::path::Path::new(&a[1]);
    let rate: f64 = a[2].parse().unwrap();
    // Optional cutoff limit (fraction of the rate) and knee ("soft" / "hard").
    let limit: Option<(f32, bool)> = a
        .get(3)
        .map(|r| (r.parse().unwrap(), a.get(4).is_some_and(|m| m == "soft")));
    let g = rate / 1000.5;
    let full_oct = PMOD_BUS_MAX_V * PMOD_FILTER_GAIN;
    let mut rows = Vec::new();
    // Centre cutoff 1 kHz (CUTOFF code for the nearest semitone, KBD off).
    let code = (12.0 * (1000.0f32 / cutoff_hz(0.0)).log2()).round() as u8;
    for fm_target in [190.0f64, 770.0, 1920.0] {
        let nm = (fm_target / g).round().max(1.0) as usize;
        for depth_oct in [1.0f32, 3.0, 0.5 * full_oct, full_oct] {
            // RESONANCE relative to the nominal self-oscillation knob (P5.12a): 0, 45 %,
            // 80 % and 95 % of it (k = 0, 1.8, 3.2, 3.8 at threshold 8).
            for frac in [0.0f32, 0.45, 0.8, 0.95] {
                let knob = frac * RES_KNOB_SELF_OSC;
                let name = format!("fm{fm_target}_d{depth_oct:.2}_r{knob}");
                let mut f = NlLadder4::new();
                let mut sm = CutoffSmoother::new(rate as f32, cutoff_hz(0.0));
                if let Some((r, soft)) = limit {
                    f.set_cutoff_limit(r, soft);
                }
                let settle = 60 * PERIOD;
                let n = 50 * PERIOD;
                let mut out = Vec::with_capacity(n);
                let (mut peak, mut worst_it, mut finite) = (0.0f32, 0u32, true);
                let nh = (20_000.0 / g).floor() as usize;
                for i in 0..settle + n {
                    // Exact phases: sample i of a component at j*g is 2*pi*(2 j i mod 2001)/2001.
                    let ph = |j: usize| {
                        2.0 * core::f64::consts::PI * ((2 * j * i) % PERIOD) as f64 / PERIOD as f64
                    };
                    let x: f64 = (1..=nh).map(|j| ph(j).sin() / j as f64).sum::<f64>()
                        * (2.0 / core::f64::consts::PI);
                    let m = ph(nm).sin() as f32;
                    let cv = filter_cv(&FilterCvIn {
                        cutoff_knob: dsp::filter_cv::code_knob(code),
                        pmod: m * depth_oct / full_oct,
                        ..Default::default()
                    });
                    f.set(sm.process(cutoff_hz(cv)), rate as f32, resonance_k(knob));
                    let y = f.process(x as f32);
                    finite &= y.is_finite();
                    worst_it = worst_it.max(f.last_solve().0);
                    if i >= settle {
                        peak = peak.max(y.abs());
                        out.push(y);
                    }
                }
                let mut file = std::fs::File::create(dir.join(format!("{name}.f32"))).unwrap();
                for v in &out {
                    file.write_all(&v.to_le_bytes()).unwrap();
                }
                rows.push(format!(
                    "  \"{name}\": {{\"fm_hz\": {:.3}, \"depth_oct\": {depth_oct}, \"knob\": {knob}, \"peak\": {peak:.4}, \"worst_iters\": {worst_it}, \"cap\": {NR_MAX_ITER}, \"finite\": {finite}}}",
                    nm as f64 * g
                ));
            }
        }
    }
    println!("{{\n{}\n}}", rows.join(",\n"));
}
