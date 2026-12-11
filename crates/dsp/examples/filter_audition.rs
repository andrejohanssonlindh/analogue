//! P5.10 filter audition renders: oscillator (minBLEP, 48 kHz) -> 4x (or 2x) halfband
//! upsampling -> nonlinear ladder (Newton-Raphson, internal noise, per-voice tolerances
//! where stated) with the filter CV interpolated per internal sample -> decimation.
//! The amplitude envelope is a plain exponential gate (the ADSR is Phase 6).
//!
//! Usage: filter_audition <dir>   writes <dir>/<clip>.f32 (mono, 48 kHz, raw f32 LE).

use dsp::blosc::VoiceOsc;
use dsp::filter::{FilterTolerance, NlLadder4, SELF_NOISE_RMS};
use dsp::filter_cv::{PMOD_BUS_MAX_V, PMOD_FILTER_GAIN, cutoff_knob_v};
use dsp::osc::SAW_PEAK_V;
use dsp::oversample::{Factor, Oversampler};
use dsp::rng::ToleranceProfile;
use std::io::Write;

const FS: f32 = 48_000.0;
const SEED: u64 = 0xa0d1_5105;

/// One output sample's inputs: filter input, filter CV (V), RESONANCE knob, output gain.
struct Frame {
    x: f32,
    cv: f32,
    res: f32,
    amp: f32,
}

struct Voice {
    filt: NlLadder4,
    tol: FilterTolerance,
    os: Oversampler,
    ds: Oversampler,
    prev_cv: f32,
    ratio: usize,
}

impl Voice {
    fn new(factor: Factor, voice: u32, slop: f32) -> Self {
        let mut filt = NlLadder4::new();
        filt.set_noise(SEED ^ u64::from(voice), SELF_NOISE_RMS);
        Self {
            filt,
            tol: FilterTolerance::new(&ToleranceProfile::generate(SEED, voice), slop),
            os: Oversampler::new(factor),
            ds: Oversampler::new(factor),
            prev_cv: f32::NAN,
            ratio: factor.ratio(),
        }
    }

    fn tick(&mut self, fr: &Frame) -> f32 {
        let fs_in = FS * self.ratio as f32;
        let mut up = [0.0f32; 4];
        let mut out = [0.0f32; 1];
        let r = self.ratio;
        self.os.upsample(&[fr.x], &mut up[..r]);
        if self.prev_cv.is_nan() {
            self.prev_cv = fr.cv;
        }
        let k = self.tol.resonance_k(fr.res);
        for (j, u) in up[..r].iter_mut().enumerate() {
            let cv = self.prev_cv + (fr.cv - self.prev_cv) * (j + 1) as f32 / r as f32;
            self.filt.set(self.tol.cutoff_hz(cv), fs_in, k);
            *u = self.filt.process(*u);
        }
        self.prev_cv = fr.cv;
        self.ds.downsample(&up[..r], &mut out);
        out[0] * fr.amp
    }
}

/// Oscillator saw (volts, 0..SAW_PEAK_V) to filter input in voice units (nominal peak 1.0,
/// centred). Stand-in for the mixer until P7.1 (P5.10a: the volts went in directly before).
fn vu(saw_v: f32) -> f32 {
    saw_v / (0.5 * SAW_PEAK_V) - 1.0
}

fn write(dir: &std::path::Path, name: &str, y: &[f32]) {
    let mut f = std::fs::File::create(dir.join(format!("{name}.f32"))).unwrap();
    for v in y {
        f.write_all(&v.to_le_bytes()).unwrap();
    }
}

fn midi_hz(n: f32) -> f32 {
    440.0 * libm::exp2f((n - 69.0) / 12.0)
}

/// Keyboard CV for a MIDI note: C0 (MIDI 12) = 0 V (D-005).
fn key_v(n: f32) -> f32 {
    (n - 12.0) / 12.0
}

/// Gate envelope: 5 ms attack, 60 ms release after `len` seconds.
fn gate(t: f32, len: f32) -> f32 {
    let a = (t / 0.005).min(1.0);
    if t < len {
        a
    } else {
        a * libm::expf(-(t - len) / 0.06)
    }
}

fn render(secs: f32, factor: Factor, mut frame: impl FnMut(usize, f32) -> Frame) -> Vec<f32> {
    let mut v = Voice::new(factor, 0, 1.0);
    let n = (secs * FS) as usize;
    (0..n).map(|i| v.tick(&frame(i, i as f32 / FS))).collect()
}

fn main() {
    let dir = std::path::PathBuf::from(std::env::args().nth(1).expect("dir"));
    // Cutoff sweeps: saw 110 Hz, CUTOFF 0.5 -> 9.5 V over 6 s (KBD off), three resonances,
    // and the 7.5 one again at 2x for the oversampling comparison.
    for (name, res, factor) in [
        ("sweep_res0", 0.0f32, Factor::X4),
        ("sweep_res5", 5.0, Factor::X4),
        ("sweep_res7_5", 7.5, Factor::X4),
        ("sweep_res7_5_2x", 7.5, Factor::X2),
    ] {
        let mut osc = VoiceOsc::new(FS, 0.0, 2.5);
        let y = render(6.5, factor, |_, t| Frame {
            x: vu(osc.step(110.0, 2.5).saw),
            cv: 0.5 + 9.0 * (t / 6.0).min(1.0),
            res,
            amp: gate(t, 6.2),
        });
        write(&dir, name, &y);
    }
    // Self-oscillation glide: no input, RESONANCE 10; hold A3 (5.75 V), glide up two
    // octaves, down three, back.
    let y = render(7.0, Factor::X4, |_, t| {
        let cv = match t {
            t if t < 1.0 => 5.75,
            t if t < 3.0 => 5.75 + 2.0 * (t - 1.0) / 2.0,
            t if t < 5.0 => 7.75 - 3.0 * (t - 3.0) / 2.0,
            t => 4.75 + (t - 5.0).min(1.0),
        };
        Frame {
            x: 0.0,
            cv,
            res: 10.0,
            amp: gate(t, 6.8),
        }
    });
    write(&dir, "selfosc_glide", &y);
    // Self-oscillation played from the keyboard: CUTOFF 2.000 V, KBD on, RESONANCE 10.
    let notes = [57.0f32, 61.0, 64.0, 69.0, 64.0, 61.0, 57.0, 52.0];
    let y = render(4.2, Factor::X4, |_, t| {
        let i = ((t / 0.5) as usize).min(notes.len() - 1);
        Frame {
            x: 0.0,
            cv: cutoff_knob_v(24) + key_v(notes[i]),
            res: 10.0,
            amp: gate(t, 4.0),
        }
    });
    write(&dir, "selfosc_keyboard", &y);
    // Drive: saw 110 Hz at 0.25 / 1 / 4 x nominal, cutoff 800 Hz, RESONANCE 5.
    let cv800 = 5.75 + (800.0f32 / 440.0).log2();
    for (name, drive) in [("drive_0_25", 0.25f32), ("drive_1", 1.0), ("drive_4", 4.0)] {
        let mut osc = VoiceOsc::new(FS, 0.0, 2.5);
        let y = render(3.0, Factor::X4, |_, t| Frame {
            x: drive * vu(osc.step(110.0, 2.5).saw),
            cv: cv800,
            res: 5.0,
            amp: gate(t, 2.8),
        });
        write(&dir, name, &y);
    }
    // Resonant bass line: 120 BPM eighths, saw, CUTOFF code 30, KBD on, RESONANCE 7,
    // filter envelope (decay 0.15 s) at 5 octaves.
    let line = [
        33.0f32, 33.0, 45.0, 33.0, 36.0, 33.0, 38.0, 40.0, 33.0, 33.0, 45.0, 43.0, 41.0, 40.0,
        38.0, 36.0,
    ];
    let mut osc = VoiceOsc::new(FS, 0.0, 2.5);
    let y = render(8.4, Factor::X4, |_, t| {
        let step = 0.25;
        let i = ((t / step) as usize) % line.len();
        let tn = t % step;
        let env = libm::expf(-tn / 0.15);
        let n = line[i];
        let amp = if t < 8.0 {
            (tn / 0.003).min(1.0)
                * if tn > 0.2 {
                    libm::expf(-(tn - 0.2) / 0.01)
                } else {
                    1.0
                }
        } else {
            0.0
        };
        Frame {
            x: vu(osc.step(midi_hz(n), 2.5).saw),
            cv: cutoff_knob_v(30) + key_v(n) + 5.0 * env,
            res: 7.0,
            amp,
        }
    });
    write(&dir, "bass_line", &y);
    // Audio-rate cutoff FM: saw 110 Hz, poly-mod from a 330 Hz sine (OSC B stand-in),
    // amount ramping 0 -> 5 over 4 s, cutoff 1 kHz, RESONANCE 5.
    let mut osc = VoiceOsc::new(FS, 0.0, 2.5);
    let cv1k = 5.75 + (1000.0f32 / 440.0).log2();
    let y = render(4.5, Factor::X4, |_, t| {
        let m = libm::sinf(2.0 * core::f32::consts::PI * 330.0 * t);
        let amount = 0.5 * (t / 4.0).min(1.0);
        Frame {
            x: vu(osc.step(110.0, 2.5).saw),
            cv: cv1k + amount * m * PMOD_BUS_MAX_V * PMOD_FILTER_GAIN,
            res: 5.0,
            amp: gate(t, 4.3),
        }
    });
    write(&dir, "cutoff_fm", &y);
    // Five voices on A2 near the self-oscillation threshold (RESONANCE 7.8), cutoff
    // 600 Hz: slop 0 (identical voices) vs slop 1 (per-voice tolerances).
    let cv600 = 5.75 + (600.0f32 / 440.0).log2();
    for (name, slop) in [("unison_slop0", 0.0f32), ("unison_slop1", 1.0)] {
        let mut voices: Vec<(Voice, VoiceOsc)> = (0..5)
            .map(|v| {
                (
                    Voice::new(Factor::X4, v, slop),
                    VoiceOsc::new(FS, 0.2 * v as f32, 2.5),
                )
            })
            .collect();
        let n = (4.0 * FS) as usize;
        let y: Vec<f32> = (0..n)
            .map(|i| {
                let t = i as f32 / FS;
                voices
                    .iter_mut()
                    .enumerate()
                    .map(|(v, (vo, o))| {
                        let f = midi_hz(45.0) * (1.0 + 0.0007 * (v as f32 - 2.0));
                        vo.tick(&Frame {
                            x: vu(o.step(f, 2.5).saw),
                            cv: cv600,
                            res: 7.8,
                            amp: gate(t, 3.8),
                        })
                    })
                    .sum::<f32>()
                    / 5.0
            })
            .collect();
        write(&dir, name, &y);
    }
}
