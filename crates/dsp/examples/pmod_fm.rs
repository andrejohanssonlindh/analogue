//! P8.3 audio-rate cutoff FM through the real poly-mod path: OSC B (band-limited triangle
//! or saw in chip volts, harmonics below 20 kHz) → `pmod::bus_v` (OTA tanh, swing limit)
//! → `filter_cv` → nonlinear ladder at the given rate, saw input. Same periodic grid as
//! filter_fm.rs (every frequency a multiple of g = rate / 1000.5, output periodic in 2001
//! samples), analysed by tools/pmod_fm_report.py.
//!
//! Usage: pmod_fm <dir> <rate>. Writes <dir>/<case>.f32 and prints JSON per case.

use dsp::filter::{NlLadder4, RES_KNOB_SELF_OSC, cutoff_hz, resonance_k};
use dsp::filter_cv::{FilterCvIn, filter_cv};
use dsp::pmod::{Dest, OscBWaves, bus_v, route};
use std::f64::consts::PI;
use std::io::Write;

const PERIOD: usize = 2001;

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let dir = std::path::Path::new(&a[1]);
    let rate: f64 = a[2].parse().unwrap();
    let g = rate / 1000.5;
    let code = (12.0 * (1000.0f32 / cutoff_hz(0.0)).log2()).round() as u8;
    let nh = (20_000.0 / g).floor() as usize;
    let dest = Dest {
        filter: true,
        ..Dest::default()
    };
    let mut rows = Vec::new();
    for (wave, w) in [
        (
            "tri",
            OscBWaves {
                tri: true,
                ..OscBWaves::default()
            },
        ),
        (
            "saw",
            OscBWaves {
                saw: true,
                ..OscBWaves::default()
            },
        ),
    ] {
        for fm_target in [190.0f64, 770.0, 1920.0] {
            let nm = (fm_target / g).round().max(1.0) as usize;
            // Modulator harmonics below 20 kHz, as the band-limited oscillator.
            let mh = (20_000.0 / (nm as f64 * g)).floor().max(1.0) as usize;
            for amt in [5.0f32, 10.0] {
                for frac in [0.0f32, 0.95] {
                    let knob = frac * RES_KNOB_SELF_OSC;
                    let name = format!("{wave}{fm_target}_a{amt}_r{knob}");
                    let mut f = NlLadder4::new();
                    let settle = 60 * PERIOD;
                    let n = 50 * PERIOD;
                    let mut out = Vec::with_capacity(n);
                    let (mut peak, mut finite) = (0.0f32, true);
                    let cv_lp: f32 = std::env::var("CV_LP_HZ").ok().and_then(|v| v.parse().ok()).unwrap_or(0.0);
                    let cv_a = 1.0 - (-2.0 * core::f32::consts::PI * cv_lp / rate as f32).exp();
                    let mut lp_s = 0.0f32;
                    let hz_lp: f32 = std::env::var("HZ_LP_HZ").ok().and_then(|v| v.parse().ok()).unwrap_or(0.0);
                    let hz_a = 1.0 - (-2.0 * core::f32::consts::PI * hz_lp / rate as f32).exp();
                    let (mut h1, mut h2) = (cutoff_hz(0.0), cutoff_hz(0.0));
                    for i in 0..settle + n {
                        let ph =
                            |j: usize| 2.0 * PI * ((2 * j * i) % PERIOD) as f64 / PERIOD as f64;
                        let x: f64 =
                            (1..=nh).map(|j| ph(j).sin() / j as f64).sum::<f64>() * (2.0 / PI);
                        // OSC B: rising saw 0..10 V, triangle 0..5 V.
                        let saw_v = 5.0
                            - (10.0 / PI)
                                * (1..=mh).map(|k| ph(k * nm).sin() / k as f64).sum::<f64>();
                        let tri_v = 2.5
                            - (20.0 / (PI * PI))
                                * (1..=mh)
                                    .step_by(2)
                                    .map(|k| ph(k * nm).cos() / (k * k) as f64)
                                    .sum::<f64>();
                        let v = bus_v(saw_v as f32, 0.0, tri_v as f32, w, amt, 0.0, 0.0);
                        let cv = filter_cv(&FilterCvIn {
                            cutoff_code: code,
                            pmod: route(v, dest).filter_bus,
                            ..Default::default()
                        });
                        // Experiment: one-pole low-pass on the CV (octaves) at CV_LP_HZ.
                        let cv = if cv_lp > 0.0 {
                            lp_s += cv_a * (cv - lp_s);
                            lp_s
                        } else {
                            cv
                        };
                        let mut fc = cutoff_hz(cv);
                        if hz_lp > 0.0 {
                            h1 += hz_a * (fc - h1);
                            h2 += hz_a * (h1 - h2);
                            fc = h2;
                        }
                        f.set(fc, rate as f32, resonance_k(knob));
                        let y = f.process(x as f32);
                        finite &= y.is_finite();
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
                        "  \"{name}\": {{\"wave\": \"{wave}\", \"fm_hz\": {:.3}, \"amount\": {amt}, \"knob\": {knob}, \"peak\": {peak:.4}, \"finite\": {finite}}}",
                        nm as f64 * g
                    ));
                }
            }
        }
    }
    println!("{{\n{}\n}}", rows.join(",\n"));
}
