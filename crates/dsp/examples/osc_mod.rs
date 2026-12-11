//! Hard-sync and poly-mod FM renders for the alias report (P4.7, P4.8). Usage:
//!   cargo run --release -p dsp --example osc_mod -- sync <out_dir>
//! sync: OSC A (`VoiceOsc`) hard-synced to OSC B at f0 (master) and ratio * f0 (slave),
//! writes <out_dir>/<wave>_<f0>_<ratio>.wav (f32, 48 kHz, volts / 16).

use dsp::blosc::{BlOsc, VoiceOsc};
use dsp::osc::OscOut;
use std::path::{Path, PathBuf};

const FS: f32 = 48_000.0;
const N: usize = (1 << 17) + 8192;
pub const SYNC_F0S: [f32; 3] = [110.0, 440.0, 1760.0];
pub const SYNC_RATIOS: [f32; 5] = [1.5, 2.5, 3.7, 5.3, 7.9];
const WAVES: [(&str, usize); 3] = [("saw", 0), ("pulse50", 2), ("tri", 1)];

fn write(path: &Path, buf: &[OscOut], which: usize) {
    let spec = hound::WavSpec {
        channels: 1,
        sample_rate: FS as u32,
        bits_per_sample: 32,
        sample_format: hound::SampleFormat::Float,
    };
    let mut w = hound::WavWriter::create(path, spec).unwrap();
    for o in buf {
        w.write_sample([o.saw, o.tri, o.pulse][which] / 16.0)
            .unwrap();
    }
    w.finalize().unwrap();
}

fn sync(dir: &Path) {
    let mut buf = vec![OscOut::default(); N];
    for &f0 in &SYNC_F0S {
        for &ratio in &SYNC_RATIOS {
            let mut master: VoiceOsc = BlOsc::new(FS, 0.0, 2.5);
            let mut slave: VoiceOsc = BlOsc::new(FS, 0.0, 2.5);
            for o in buf.iter_mut() {
                master.step(f0, 2.5);
                *o = slave.step_sync(ratio * f0, 2.5, master.last_reset());
            }
            for &(name, which) in &WAVES {
                write(&dir.join(format!("{name}_{f0}_{ratio}.wav")), &buf, which);
            }
        }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let mode = args.get(1).expect("mode").as_str();
    let dir = PathBuf::from(args.get(2).expect("out_dir"));
    std::fs::create_dir_all(&dir).unwrap();
    match mode {
        "sync" => sync(&dir),
        _ => panic!("unknown mode {mode}"),
    }
}
