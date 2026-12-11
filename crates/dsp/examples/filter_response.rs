//! P5.1 linear response report: impulse responses of the linear ladder plus its warp
//! correction (`dsp::filter`, D-019)
//! at the internal rates 96 kHz (2x) and 192 kHz (4x), cutoffs 100 Hz-10 kHz, k = 0..3,
//! excited at -60 dBFS. Writes raw little-endian f32 files `ir_<rate>_<fc>_<k>.f32` to the
//! directory given as the first argument (read by tools/filter_response_report.py).

use std::io::Write;

use dsp::filter::{Ladder4, WarpEq};

const RATES: [f32; 2] = [96_000.0, 192_000.0];
const FCS: [f32; 6] = [100.0, 300.0, 1000.0, 3000.0, 5000.0, 10_000.0];
const KS: [f32; 4] = [0.0, 1.0, 2.0, 3.0];
const LEVEL: f32 = 1.0e-3; // -60 dBFS
const N: usize = 1 << 17;

fn main() {
    let dir = std::env::args().nth(1).expect("output directory");
    for &fs in &RATES {
        for &fc in &FCS {
            for &k in &KS {
                let mut f = Ladder4::new();
                let mut eq = WarpEq::new();
                f.set(fc, fs, k);
                let mut bytes = Vec::with_capacity(N * 4);
                for n in 0..N {
                    let y = eq.process(f.process(if n == 0 { LEVEL } else { 0.0 })) / LEVEL;
                    bytes.extend_from_slice(&y.to_le_bytes());
                }
                let path = format!("{dir}/ir_{fs}_{fc}_{k}.f32");
                std::fs::File::create(&path)
                    .and_then(|mut file| file.write_all(&bytes))
                    .expect("write");
            }
        }
    }
}
