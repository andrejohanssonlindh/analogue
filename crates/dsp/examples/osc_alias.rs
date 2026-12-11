//! Oscillator alias renders (P4.3-P4.6). Usage:
//!   cargo run --release -p dsp --example osc_alias -- <method> <out_dir>
//! Writes <out_dir>/<wave>_<f0>.wav (32-bit float, 48 kHz, volts / 16) for every wave in
//! WAVES and f0 in F0S, and prints JSON {"method", "latency", "ns_per_sample"} (time to
//! produce all three outputs for one sample, averaged over the renders, and per f0).

use dsp::blep::{Bandlimiter, MinBlep, NoBlep, PolyBlep4};
use dsp::blosc::{BlOsc, Os2Osc};
use dsp::osc::OscOut;
use std::path::PathBuf;
use std::time::Instant;

const FS: f32 = 48_000.0;
const N: usize = (1 << 17) + 8192;
const F0S: [f32; 5] = [110.0, 440.0, 1760.0, 3520.0, 7040.0];
/// (name, PWM volts, which output)
const WAVES: [(&str, f32, usize); 4] = [
    ("saw", 2.5, 0),
    ("pulse50", 2.5, 2),
    ("pulse10", 0.5, 2),
    ("tri", 2.5, 1),
];

trait Render {
    fn latency(&self) -> usize;
    fn block(&mut self, f: f32, pw: f32, out: &mut [OscOut]);
}

struct Bl<B: Bandlimiter>(BlOsc<B>);

impl<B: Bandlimiter> Render for Bl<B> {
    fn latency(&self) -> usize {
        B::LATENCY
    }
    fn block(&mut self, f: f32, pw: f32, out: &mut [OscOut]) {
        for o in out.iter_mut() {
            *o = self.0.step(f, pw);
        }
    }
}

struct Os(Os2Osc);

impl Render for Os {
    fn latency(&self) -> usize {
        self.0.latency().round() as usize
    }
    fn block(&mut self, f: f32, pw: f32, out: &mut [OscOut]) {
        for o in out.iter_mut() {
            *o = self.0.step(f, pw);
        }
    }
}

fn make(method: &str, pw: f32) -> Box<dyn Render> {
    match method {
        "naive" => Box::new(Bl(BlOsc::<NoBlep>::new(FS, 0.0, pw))),
        "polyblep4" => Box::new(Bl(BlOsc::<PolyBlep4>::new(FS, 0.0, pw))),
        "minblep" => Box::new(Bl(BlOsc::<MinBlep>::new(FS, 0.0, pw))),
        "os2" => Box::new(Os(Os2Osc::new(FS, 0.0, pw))),
        _ => panic!("unknown method {method}"),
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let method = args.get(1).expect("method").as_str();
    let dir = PathBuf::from(args.get(2).expect("out_dir"));
    std::fs::create_dir_all(&dir).unwrap();
    let spec = hound::WavSpec {
        channels: 1,
        sample_rate: FS as u32,
        bits_per_sample: 32,
        sample_format: hound::SampleFormat::Float,
    };
    let mut buf = vec![OscOut::default(); N];
    let (mut ns, mut samples, mut latency) = (0.0f64, 0usize, 0);
    let mut by_f0 = [0.0f64; F0S.len()];
    for &(name, pw, which) in &WAVES {
        for (fi, &f0) in F0S.iter().enumerate() {
            let mut osc = make(method, pw);
            latency = osc.latency();
            let t = Instant::now();
            for chunk in buf.chunks_mut(128) {
                osc.block(f0, pw, chunk);
            }
            let el = t.elapsed().as_nanos() as f64;
            ns += el;
            by_f0[fi] += el / (N * WAVES.len()) as f64;
            samples += N;
            let path = dir.join(format!("{name}_{f0}.wav"));
            let mut w = hound::WavWriter::create(path, spec).unwrap();
            for o in &buf {
                let v = [o.saw, o.tri, o.pulse][which];
                w.write_sample(v / 16.0).unwrap();
            }
            w.finalize().unwrap();
        }
    }
    let per_f0: Vec<String> = F0S
        .iter()
        .zip(by_f0)
        .map(|(f, v)| format!("\"{f}\": {v:.3}"))
        .collect();
    println!(
        "{{\"method\": \"{method}\", \"latency\": {latency}, \"ns_per_sample\": {:.3}, \"ns_per_sample_by_f0\": {{{}}}}}",
        ns / samples as f64,
        per_f0.join(", ")
    );
}
