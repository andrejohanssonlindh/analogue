//! Measures dsp::fastmath against f64 references over dense grids and times each
//! function against its libm f32 counterpart. Prints JSON (P3.6 error table).

use dsp::fastmath;
use std::hint::black_box;
use std::time::Instant;

struct Err {
    max_abs: f64,
    max_rel: f64,
    at_abs: f64,
    at_rel: f64,
}

fn measure(xs: impl Iterator<Item = f32>, fast: fn(f32) -> f32, exact: fn(f64) -> f64) -> Err {
    let mut e = Err {
        max_abs: 0.0,
        max_rel: 0.0,
        at_abs: 0.0,
        at_rel: 0.0,
    };
    for x in xs {
        let y = fast(x) as f64;
        let r = exact(x as f64);
        let abs = (y - r).abs();
        if abs > e.max_abs {
            e.max_abs = abs;
            e.at_abs = x as f64;
        }
        if r != 0.0 {
            let rel = abs / r.abs();
            if rel > e.max_rel {
                e.max_rel = rel;
                e.at_rel = x as f64;
            }
        }
    }
    e
}

fn grid(lo: f32, hi: f32, n: usize) -> impl Iterator<Item = f32> {
    (0..=n).map(move |i| lo + (hi - lo) * (i as f32 / n as f32))
}

fn bench(f: fn(f32) -> f32, lo: f32, hi: f32) -> f64 {
    let xs: Vec<f32> = grid(lo, hi, 1 << 20).collect();
    let mut best = f64::MAX;
    for _ in 0..5 {
        let t = Instant::now();
        let mut acc = 0.0f32;
        for &x in &xs {
            acc += f(black_box(x));
        }
        black_box(acc);
        best = best.min(t.elapsed().as_nanos() as f64 / xs.len() as f64);
    }
    best
}

/// ns per value when mapping a whole 128-sample block (lets the compiler vectorise).
fn bench_block(f: fn(f32) -> f32, lo: f32, hi: f32) -> f64 {
    let xs: Vec<f32> = grid(lo, hi, (1 << 20) - 1).collect();
    let mut out = vec![0.0f32; 128];
    let mut best = f64::MAX;
    for _ in 0..5 {
        let t = Instant::now();
        for chunk in xs.as_chunks::<128>().0 {
            for (o, &x) in out.iter_mut().zip(black_box(chunk)) {
                *o = f(x);
            }
            black_box(&out);
        }
        best = best.min(t.elapsed().as_nanos() as f64 / xs.len() as f64);
    }
    best
}

fn row(name: &str, domain: &str, e: Err, speed: [f64; 4]) -> String {
    format!(
        "\"{name}\": {{\"domain\": \"{domain}\", \"max_abs_err\": {:e}, \"at_abs\": {}, \"max_rel_err\": {:e}, \"at_rel\": {}, \"fast_ns\": {:.3}, \"libm_ns\": {:.3}, \"fast_block_ns\": {:.3}, \"libm_block_ns\": {:.3}}}",
        e.max_abs, e.at_abs, e.max_rel, e.at_rel, speed[0], speed[1], speed[2], speed[3]
    )
}

fn speed(fast: fn(f32) -> f32, exact: fn(f32) -> f32, lo: f32, hi: f32) -> [f64; 4] {
    [
        bench(fast, lo, hi),
        bench(exact, lo, hi),
        bench_block(fast, lo, hi),
        bench_block(exact, lo, hi),
    ]
}

fn main() {
    let mut rows = Vec::new();
    rows.push(row(
        "exp2",
        "[-126, 126]",
        measure(grid(-126.0, 126.0, 4_000_000), fastmath::exp2, libm::exp2),
        speed(fastmath::exp2, libm::exp2f, -10.0, 10.0),
    ));
    rows.push(row(
        "exp",
        "[-87, 87]",
        measure(grid(-87.0, 87.0, 4_000_000), fastmath::exp, libm::exp),
        speed(fastmath::exp, libm::expf, -10.0, 10.0),
    ));
    rows.push(row(
        "tanh",
        "[-20, 20]",
        measure(grid(-20.0, 20.0, 4_000_000), fastmath::tanh, libm::tanh),
        speed(fastmath::tanh, libm::tanhf, -4.0, 4.0),
    ));
    // Small-signal relative accuracy: log grid 1e-30 .. 1/16.
    let small =
        (0..=200_000).map(|i| 10f32.powf(-30.0 + (i as f32 / 200_000.0) * (30.0 - 1.204_12)));
    rows.push(row(
        "tanh_small",
        "[1e-30, 0.0625]",
        measure(small, fastmath::tanh, libm::tanh),
        [0.0; 4],
    ));
    rows.push(row(
        "tan",
        "[-1.5, 1.5]",
        measure(grid(-1.5, 1.5, 3_000_000), fastmath::tan, libm::tan),
        speed(fastmath::tan, libm::tanf, 0.0, 1.5),
    ));
    println!("{{{}}}", rows.join(", "));
}
