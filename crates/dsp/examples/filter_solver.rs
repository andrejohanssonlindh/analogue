//! P5.4 solver comparison: runs the nonlinear ladder solvers over input files and writes
//! their outputs, and measures CPU per sample.
//!
//! Usage: filter_solver <dir>
//! Reads `<dir>/cases.txt`, one case per line: `name rate fc k solver`, where solver is
//! `ref` (Newton-Raphson, tolerance 1e-7, cap 64), `nr` (P5.2 defaults) or `lin` (P5.3).
//! Input `<dir>/<name>.in.f32` (raw little-endian f32 at `rate`), output
//! `<dir>/<name>.<solver>.f32`. Then prints JSON with ns/sample for nr and lin.

use std::time::Instant;

use dsp::filter::{LinNlLadder4, NlLadder4};

fn read_f32(path: &str) -> Vec<f32> {
    let b = std::fs::read(path).expect("read input");
    b.as_chunks::<4>()
        .0
        .iter()
        .map(|c| f32::from_le_bytes(*c))
        .collect()
}

fn write_f32(path: &str, x: &[f32]) {
    let b: Vec<u8> = x.iter().flat_map(|v| v.to_le_bytes()).collect();
    std::fs::write(path, b).expect("write output");
}

fn main() {
    let dir = std::env::args().nth(1).expect("directory");
    let cases = std::fs::read_to_string(format!("{dir}/cases.txt")).expect("cases.txt");
    for line in cases.lines().filter(|l| !l.trim().is_empty()) {
        let f: Vec<&str> = line.split_whitespace().collect();
        let (name, rate, fc, k, solver) = (
            f[0],
            f[1].parse::<f32>().unwrap(),
            f[2].parse::<f32>().unwrap(),
            f[3].parse::<f32>().unwrap(),
            f[4],
        );
        let x = read_f32(&format!("{dir}/{name}.in.f32"));
        let y: Vec<f32> = match solver {
            "lin" => {
                let mut l = LinNlLadder4::new();
                l.set(fc, rate, k);
                x.iter().map(|&v| l.process(v)).collect()
            }
            _ => {
                let mut l = NlLadder4::new();
                if solver == "ref" {
                    l.set_solver(1.0e-7, 64);
                }
                l.set(fc, rate, k);
                x.iter().map(|&v| l.process(v)).collect()
            }
        };
        write_f32(&format!("{dir}/{name}.{solver}.f32"), &y);
    }

    // CPU: a modulated, driven, resonant run per solver at 96 kHz.
    let n = 2_000_000;
    let input: Vec<f32> = (0..n)
        .map(|i| 2.0 * (((i as f32) * 0.004_6).fract() * 2.0 - 1.0))
        .collect();
    let mut nr = NlLadder4::new();
    let mut lin = LinNlLadder4::new();
    let mut acc = 0.0f32;
    let t = Instant::now();
    for (i, &v) in input.iter().enumerate() {
        nr.set(500.0 + (i % 1000) as f32 * 5.0, 96_000.0, 3.5);
        acc += nr.process(v);
    }
    let ns_nr = t.elapsed().as_nanos() as f64 / n as f64;
    let t = Instant::now();
    for (i, &v) in input.iter().enumerate() {
        lin.set(500.0 + (i % 1000) as f32 * 5.0, 96_000.0, 3.5);
        acc += lin.process(v);
    }
    let ns_lin = t.elapsed().as_nanos() as f64 / n as f64;
    println!(
        "{{\"ns_per_sample\": {{\"nr\": {ns_nr:.2}, \"lin\": {ns_lin:.2}}}, \"checksum\": {acc:.3}}}"
    );
}
