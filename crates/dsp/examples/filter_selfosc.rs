//! P5.5 resonance report: the nonlinear ladder (Newton-Raphson, D-021) driven through the
//! filter control law (`cutoff_hz`, `resonance_k`).
//!
//! - Self-oscillation at a RESONANCE setting, started from silence by the internal noise
//!   (`SELF_NOISE_RMS`, seeded): for target pitches 50 Hz-10 kHz (CV = 5.75 V + log2(f/440)),
//!   pitch error in cents vs the control law (zero crossings, linear interpolation, over
//!   1 s after settling), RMS level, THD from the 2nd-5th harmonics, and onset time (first
//!   sample at half the settled peak).
//! - Passband loss: gain of a small 50 Hz sine with the cutoff at 2 kHz, per RESONANCE
//!   setting below self-oscillation.
//!
//! Usage: filter_selfosc <rate> [<resonance knob, default 10>]   prints JSON.

use dsp::filter::{CAL_CV_V, NlLadder4, SELF_NOISE_RMS, cutoff_hz, resonance_k};

const TARGETS: [f64; 10] = [
    50.0, 100.0, 220.0, 440.0, 880.0, 1760.0, 3520.0, 5000.0, 7040.0, 10_000.0,
];

fn selfosc(rate: f32, knob: f32, target: f64) -> String {
    let cv = CAL_CV_V + (target / 440.0).log2() as f32;
    let mut f = NlLadder4::new();
    f.set_noise(0x5e1f_0505, SELF_NOISE_RMS);
    f.set(cutoff_hz(cv), rate, resonance_k(knob));
    // Run until the level has settled: the onset plus 0.5 s or 200 periods.
    let max_n = (8.0 * rate) as usize;
    let mut y_all = Vec::with_capacity(max_n);
    let mut onset_rough = None;
    for i in 0..max_n {
        let y = f.process(0.0);
        y_all.push(y);
        if onset_rough.is_none() && y.abs() > 0.05 {
            onset_rough = Some(i);
        }
        if let Some(o) = onset_rough {
            let settle = (0.5 * rate as f64).max(200.0 * rate as f64 / target) as usize;
            if i >= o + settle + rate as usize {
                break;
            }
        }
    }
    let Some(o) = onset_rough else {
        return format!("  \"{target}\": null");
    };
    let n = rate as usize;
    let buf = &y_all[y_all.len() - n..];
    let peak = buf.iter().fold(0.0f32, |m, v| m.max(v.abs()));
    let onset = y_all
        .iter()
        .position(|v| v.abs() >= 0.5 * peak)
        .unwrap_or(o);
    let (mut first, mut last, mut cross) = (None, 0.0f64, 0usize);
    for i in 1..n {
        let (a, b) = (buf[i - 1], buf[i]);
        if a < 0.0 && b >= 0.0 {
            let t = (i - 1) as f64 + (-a / (b - a)) as f64;
            if first.is_none() {
                first = Some(t);
            } else {
                cross += 1;
            }
            last = t;
        }
    }
    let hz = cross as f64 * rate as f64 / (last - first.unwrap());
    let per = rate as f64 / hz;
    let m = ((n as f64 / per).floor() * per) as usize;
    let h = |k: f64| {
        let (mut re, mut im) = (0.0f64, 0.0f64);
        for (i, &v) in buf[..m].iter().enumerate() {
            let ph = 2.0 * core::f64::consts::PI * k * hz * i as f64 / rate as f64;
            re += v as f64 * ph.cos();
            im += v as f64 * ph.sin();
        }
        re * re + im * im
    };
    let thd = 100.0 * ((2..=5).map(|k| h(k as f64)).sum::<f64>() / h(1.0)).sqrt();
    let rms = (buf.iter().map(|&v| (v as f64) * (v as f64)).sum::<f64>() / n as f64).sqrt();
    format!(
        "  \"{target}\": {{\"hz\": {hz:.4}, \"cents\": {:.3}, \"rms\": {rms:.5}, \"peak\": {peak:.5}, \"thd_pct\": {thd:.3}, \"onset_s\": {:.4}}}",
        1200.0 * (hz / target).log2(),
        onset as f64 / rate as f64
    )
}

fn passband_db(rate: f32, knob: f32) -> f64 {
    let mut f = NlLadder4::new();
    f.set(2000.0, rate, resonance_k(knob));
    let (n0, n) = ((0.2 * rate) as usize, rate as usize);
    let (mut re, mut im) = (0.0f64, 0.0f64);
    for i in 0..n0 + n {
        let ph = 2.0 * core::f64::consts::PI * 50.0 * i as f64 / rate as f64;
        let y = f.process((1.0e-2 * ph.sin()) as f32) as f64;
        if i >= n0 {
            re += y * ph.sin();
            im += y * ph.cos();
        }
    }
    20.0 * ((re * re + im * im).sqrt() * 2.0 / n as f64 / 1.0e-2).log10()
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let rate: f32 = a[1].parse().unwrap();
    let knob: f32 = a.get(2).map_or(10.0, |v| v.parse().unwrap());
    let rows: Vec<String> = TARGETS.iter().map(|&t| selfosc(rate, knob, t)).collect();
    let pass: Vec<String> = (0..=13)
        .map(|i| i as f32 * 0.5)
        .map(|kn| format!("\"{kn}\": {:.3}", passband_db(rate, kn)))
        .collect();
    println!(
        "{{\"knob\": {knob}, \"k\": {}, \"selfosc\": {{\n{}\n}},\n\"passband_db\": {{{}}}}}",
        resonance_k(knob),
        rows.join(",\n"),
        pass.join(", ")
    );
}
