//! Prints the oversampler's measured impulse responses as JSON (for P3.2's analysis).
//!
//! up_x{2,4}: response of `upsample` to a unit impulse at base rate (high-rate samples).
//! down_x{2,4}_phase{p}: response of `downsample` to a unit impulse at high-rate index
//! OFFSET * ratio + p (base-rate samples); the phases together give the full
//! decimation filter.

use dsp::oversample::{Factor, Oversampler};

const LEN: usize = 256;
const OFFSET: usize = 8;

fn main() {
    let mut parts = Vec::new();
    for (name, f) in [("x2", Factor::X2), ("x4", Factor::X4)] {
        let r = f.ratio();
        let mut os = Oversampler::new(f);
        let mut x = vec![0.0f32; LEN];
        x[0] = 1.0;
        let mut up = vec![0.0f32; LEN * r];
        os.upsample(&x, &mut up);
        parts.push(format!("\"up_{name}\": {:?}", up));
        for p in 0..r {
            let mut os = Oversampler::new(f);
            let mut v = vec![0.0f32; LEN * r];
            v[OFFSET * r + p] = 1.0;
            let mut y = vec![0.0f32; LEN];
            os.downsample(&v, &mut y);
            parts.push(format!("\"down_{name}_phase{p}\": {:?}", y));
        }
        parts.push(format!("\"latency_{name}\": {}", os.latency()));
    }
    println!("{{\"offset\": {OFFSET}, {}}}", parts.join(", "));
}
