//! Hard-sync and poly-mod FM renders for the alias report (P4.7, P4.8). Usage:
//!   cargo run --release -p dsp --example osc_mod -- sync <out_dir>
//!   cargo run --release -p dsp --example osc_mod -- polymod <out_dir>
//! sync: OSC A (`VoiceOsc`) hard-synced to OSC B at f0 (master) and ratio * f0 (slave),
//! writes <out_dir>/<wave>_<f0>_<ratio>.wav (f32, 48 kHz, volts / 16).
//! polymod: OSC A frequency-modulated through the exponential converter by OSC B (saw or
//! triangle, as a +-1 signal) at depth * POLYMOD_FULL_OCT octaves; OSC B at f0, OSC A's
//! base frequency set so that its average is exactly 2 * f0 (periodic output). The
//! modulator is OSC B's naive (analog) value, piecewise linear: its saw resets (jumps) and
//! triangle corners reach OSC A as exact-time `FmBreak`s. OSC A's base frequency is set by
//! a calibration pass that measures its phase advance over whole modulator periods.
//! Writes
//! <out_dir>/<wave>_<mod>_<f0>_<depth%>.wav.

use dsp::blep::NoBlep;
use dsp::blosc::{BlOsc, FmBreak, VoiceOsc};
use dsp::fastmath;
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

pub const PM_F0S: [f32; 3] = [110.0, 440.0, 1760.0];
pub const PM_DEPTHS: [f32; 4] = [0.0, 0.25, 0.5, 1.0];
/// Poly-mod OSC B -> FREQ A depth at amount 10, octaves (spec/routing.json, D-008).
const POLYMOD_FULL_OCT: f32 = 1.993;

fn polymod(dir: &Path) {
    let mut buf = vec![OscOut::default(); N];
    let mut m = vec![0.0f32; N];
    let mut brk: Vec<Vec<(f32, f32, f32)>> = vec![Vec::new(); N];
    for (mod_name, use_tri) in [("saw", false), ("tri", true)] {
        for &f0 in &PM_F0S {
            for &depth in &PM_DEPTHS {
                let d = depth * POLYMOD_FULL_OCT;
                // Modulator: naive m(t) at each sample, plus breakpoints (x, m-, m+).
                let mut b: BlOsc<NoBlep> = BlOsc::new(FS, 0.0, 2.5);
                let dpb = f0 / FS;
                let mut p_prev = b.phase();
                let val = |p: f32| {
                    if use_tri {
                        2.0 * (2.0 * p - 1.0).abs() - 1.0
                    } else {
                        2.0 * p - 1.0
                    }
                };
                for (v, bk) in m.iter_mut().zip(brk.iter_mut()) {
                    b.step(f0, 2.5);
                    bk.clear();
                    if use_tri && p_prev < 0.5 && p_prev + dpb >= 0.5 {
                        bk.push(((0.5 - p_prev) / dpb, -1.0, -1.0));
                    }
                    if let Some(x) = b.last_reset() {
                        bk.push((x, 1.0, if use_tri { 1.0 } else { -1.0 }));
                    }
                    bk.sort_by(|a, b| a.0.total_cmp(&b.0));
                    p_prev = b.phase();
                    *v = val(p_prev);
                }
                let run = |base: f32, out: Option<&mut [OscOut]>| -> f64 {
                    let f = |mv: f32| base * fastmath::exp2(d * mv);
                    let mut cal: BlOsc<NoBlep> = BlOsc::new(FS, 0.0, 2.5);
                    let mut a: VoiceOsc = BlOsc::new(FS, 0.0, 2.5);
                    let mut advance = 0.0f64;
                    let mut fb = [FmBreak {
                        x: 0.0,
                        before_hz: 0.0,
                        after_hz: 0.0,
                    }; 2];
                    let mut out = out;
                    for (n, (&v, bk)) in m.iter().zip(&brk).enumerate() {
                        for (slot, &(x, mb, ma)) in fb.iter_mut().zip(bk) {
                            *slot = FmBreak {
                                x,
                                before_hz: f(mb),
                                after_hz: f(ma),
                            };
                        }
                        let breaks = &fb[..bk.len()];
                        match out.as_deref_mut() {
                            Some(buf) => buf[n] = a.step_full(f(v), 2.5, None, breaks),
                            None => {
                                let p0 = cal.phase();
                                cal.step_full(f(v), 2.5, None, breaks);
                                if (8192..8192 + 48_000).contains(&n) {
                                    let wrap = cal.last_reset().is_some() as u32 as f64;
                                    advance += (cal.phase() - p0) as f64 + wrap;
                                }
                            }
                        }
                    }
                    advance
                };
                // 48000 samples = 1100 / 4400 / 17600 periods of 110 / 440 / 1760 Hz; the
                // phase advance there must be 2 cycles per modulator period.
                let trial = 2.0 * f0;
                let adv = run(trial, None);
                let base =
                    (trial as f64 * (2.0 * f0 as f64 * 1.0) / (adv * FS as f64 / 48_000.0)) as f32;
                run(base, Some(&mut buf));
                let pct = (depth * 100.0) as u32;
                for &(name, which) in &WAVES {
                    write(
                        &dir.join(format!("{name}_{mod_name}_{f0}_{pct}.wav")),
                        &buf,
                        which,
                    );
                }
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
        "polymod" => polymod(&dir),
        _ => panic!("unknown mode {mode}"),
    }
}
