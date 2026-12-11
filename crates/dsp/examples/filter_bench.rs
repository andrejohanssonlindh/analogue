//! P5.9a filter CPU benchmark (native, one core): ns per internal sample for the NR ladder
//! in several conditions. Usage: filter_bench   prints JSON.

use dsp::filter::{NlLadder4, NlLadder4x4, NlLadder4xN};
use std::hint::black_box;
use std::time::Instant;

const N: usize = 2_000_000;
const FS: f32 = 192_000.0;

fn input(drive: f32) -> Vec<f32> {
    (0..N)
        .map(|i| drive * (((i as f32) * 0.002_3).fract() * 2.0 - 1.0))
        .collect()
}

fn time<F: FnMut(usize, f32) -> f32>(x: &[f32], mut f: F) -> f64 {
    let mut acc = 0.0f32;
    let t = Instant::now();
    for (i, &v) in x.iter().enumerate() {
        acc += f(i, v);
    }
    black_box(acc);
    t.elapsed().as_nanos() as f64 / x.len() as f64
}

fn main() {
    let nominal = input(1.0);
    let driven = input(4.0);
    let mut rows = Vec::new();
    // Coefficient update only.
    let mut f = NlLadder4::new();
    let set_only = time(&nominal, |i, _| {
        f.set(500.0 + (i % 1000) as f32 * 5.0, FS, 3.5);
        0.0
    });
    rows.push(("set_only", set_only));
    for (name, x, k, modulate) in [
        ("fixed_nominal_k0", &nominal, 0.0f32, false),
        ("fixed_nominal_k3.5", &nominal, 3.5, false),
        ("fixed_driven_k3.5", &driven, 3.5, false),
        ("mod_nominal_k3.5", &nominal, 3.5, true),
        ("mod_driven_k3.5", &driven, 3.5, true),
    ] {
        let mut f = NlLadder4::new();
        f.set(2000.0, FS, k);
        let ns = time(x, |i, v| {
            if modulate {
                f.set(500.0 + (i % 1000) as f32 * 5.0, FS, k);
            }
            f.process(v)
        });
        rows.push((name, ns));
        // Iteration histogram for the same run (not timed).
        let mut g = NlLadder4::new();
        g.set(2000.0, FS, k);
        let mut hist = [0usize; 17];
        for (i, &v) in x.iter().enumerate().take(400_000) {
            if modulate {
                g.set(500.0 + (i % 1000) as f32 * 5.0, FS, k);
            }
            g.process(v);
            hist[g.last_solve().0 as usize] += 1;
        }
        eprintln!("{name}: iterations {:?}", &hist[..6]);
    }
    // Four voices in lanes: ns per voice-sample (time per 4-lane sample / 4).
    for (name, x, k, modulate) in [
        ("x4_fixed_nominal_k3.5", &nominal, 3.5f32, false),
        ("x4_mod_driven_k3.5", &driven, 3.5, true),
    ] {
        let mut f = NlLadder4x4::new();
        f.set([2000.0, 2100.0, 2200.0, 2300.0], FS, [k; 4]);
        let mut acc = 0.0f32;
        let t = Instant::now();
        for (i, &v) in x.iter().enumerate() {
            if modulate {
                let fc = 500.0 + (i % 1000) as f32 * 5.0;
                f.set([fc, fc * 1.01, fc * 1.02, fc * 1.03], FS, [k; 4]);
            }
            let y = f.process([v, 0.9 * v, 0.8 * v, 0.7 * v]);
            acc += y[0] + y[1] + y[2] + y[3];
        }
        black_box(acc);
        rows.push((name, t.elapsed().as_nanos() as f64 / x.len() as f64 / 4.0));
    }
    // Eight lanes (one AVX vector on native builds with AVX enabled).
    for (name, x, k, modulate) in [
        ("x8_fixed_nominal_k3.5", &nominal, 3.5f32, false),
        ("x8_mod_driven_k3.5", &driven, 3.5, true),
    ] {
        let mut f = NlLadder4xN::<8>::new();
        f.set(
            core::array::from_fn(|l| 2000.0 + 100.0 * l as f32),
            FS,
            [k; 8],
        );
        let mut acc = 0.0f32;
        let t = Instant::now();
        for (i, &v) in x.iter().enumerate() {
            if modulate {
                let fc = 500.0 + (i % 1000) as f32 * 5.0;
                f.set(
                    core::array::from_fn(|l| fc * (1.0 + 0.01 * l as f32)),
                    FS,
                    [k; 8],
                );
            }
            let y = f.process(core::array::from_fn(|l| v * (1.0 - 0.05 * l as f32)));
            acc += y.iter().sum::<f32>();
        }
        black_box(acc);
        rows.push((name, t.elapsed().as_nanos() as f64 / x.len() as f64 / 8.0));
    }
    let body: Vec<String> = rows
        .iter()
        .map(|(n, v)| format!("  \"{n}\": {v:.2}"))
        .collect();
    println!("{{\n{}\n}}", body.join(",\n"));
}
