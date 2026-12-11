//! P7.2: 60 s of each noise source at 48 kHz, raw f32 LE, for tools/noise_report.py.
//! Usage: noise_spectrum <dir>
use dsp::noise::{AudioNoise, WheelNoise};
use std::io::Write;

fn main() {
    let dir = std::path::PathBuf::from(std::env::args().nth(1).expect("dir"));
    let fs = 48_000.0;
    let n = 60 * 48_000;
    let mut a = AudioNoise::new(0x5837_0001, fs);
    let mut w = WheelNoise::new(0x5837_0002, fs);
    for (name, f) in [
        ("audio", &mut (|| a.process()) as &mut dyn FnMut() -> f32),
        ("wheel", &mut || w.process()),
    ] {
        let mut out = std::fs::File::create(dir.join(format!("{name}.f32"))).unwrap();
        let buf: Vec<u8> = (0..n).flat_map(|_| f().to_le_bytes()).collect();
        out.write_all(&buf).unwrap();
    }
}
