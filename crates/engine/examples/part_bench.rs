//! P9.5 diagnostic: ns per call of each part of the voice and engine chain, in isolation,
//! with representative inputs. Usage: part_bench   prints one line per part.

use dsp::blosc::VoiceOsc;
use dsp::drift::OscDrift;
use dsp::env::Adsr;
use dsp::expconv::{BiasTable, ExpConverter};
use dsp::filter::{FilterTolerance, NlLadder4};
use dsp::filter_cv::{CutoffSmoother, FilterCvIn, filter_cv};
use dsp::lfo::{Lfo, Shapes};
use dsp::mixer::{self, Waves};
use dsp::noise::{AudioNoise, WheelNoise, wheel_rms};
use dsp::oversample::{Factor, Oversampler, OversamplerN};
use dsp::perf::{Glide, pitch_bend_semis};
use dsp::pmod::{self, OscBWaves};
use dsp::rng::ToleranceProfile;
use dsp::smooth::Smoother;
use dsp::vca::FinalVca;
use dsp::wmod::{self, WheelMod};
use std::hint::black_box;
use std::time::Instant;

const N: usize = 2_000_000;
const FS: f32 = 48_000.0;

fn time(name: &str, mut f: impl FnMut(usize) -> f32) {
    let mut acc = 0.0f32;
    for i in 0..N / 10 {
        acc += f(i);
    }
    let t = Instant::now();
    for i in 0..N {
        acc += f(i);
    }
    let ns = t.elapsed().as_nanos() as f64 / N as f64;
    black_box(acc);
    println!("{name:28} {ns:7.1} ns");
}

fn main() {
    let profile = ToleranceProfile::generate(1, 0);
    let conv = ExpConverter::new(&profile, 0, 1.0);
    let reset = dsp::osc::reset_time(&profile, 0, 1.0);
    let bias = BiasTable::calibrate(|cv| dsp::osc::effective_hz(conv.hz(cv), reset));
    time("osc hz (bias+exp+reset)", |i| {
        let cv = 4.0 + (i % 100) as f32 * 1e-4;
        let v = cv + bias.bias_v(cv) + 0.001;
        dsp::osc::effective_hz(conv.hz(v), reset)
    });
    let mut osc = VoiceOsc::new(FS, 0.3, 2.5);
    time("osc step", |i| {
        let o = osc.step(261.0 + (i % 7) as f32 * 0.01, 2.5);
        o.saw + o.pulse + o.tri
    });
    let mut osc2 = VoiceOsc::new(FS, 0.3, 2.5);
    let mut osc3 = VoiceOsc::new(FS, 0.1, 2.5);
    time("osc pair with sync", |i| {
        let b = osc3.step(130.0, 2.5);
        let s = osc3.last_reset();
        let a = osc2.step_sync(261.0 + (i % 7) as f32 * 0.01, 2.5, s);
        a.saw + b.saw
    });
    time("pmod bus + route", |i| {
        let w = OscBWaves {
            saw: true,
            pulse: true,
            tri: true,
        };
        let v = pmod::bus_v(5.0 + (i % 10) as f32 * 0.1, 13.5, 2.5, w, 4.0, 0.6, 4.0);
        let r = pmod::route(
            v,
            pmod::Dest {
                freq_a: true,
                pw_a: true,
                filter: true,
            },
        );
        r.freq_a_oct + r.pw_a_v + r.filter_bus
    });
    time("mixer a+b+noise", |i| {
        let x = (i % 100) as f32 * 0.1;
        let w = Waves {
            saw: true,
            pulse: true,
            tri: true,
        };
        mixer::osc_a(x, 13.5, w, 10.0) + mixer::osc_b(x, 0.0, 2.5, w, 7.0) + mixer::noise(0.3, 3.0)
    });
    let ftol = FilterTolerance::new(&profile, 1.0);
    time("filter_cv + cutoff_hz", |i| {
        let c = filter_cv(&FilterCvIn {
            cutoff_knob: 5.0,
            kbd: true,
            key_v: 2.0,
            env_amount: 5.0,
            env: (i % 100) as f32 * 0.01,
            pmod: 0.3,
            wmod: 0.1,
        });
        ftol.cutoff_hz(c)
    });
    let mut sm = CutoffSmoother::new(4.0 * FS, 1000.0);
    time("cutoff smoother", |i| sm.process(1000.0 + (i % 50) as f32));
    let mut lad = NlLadder4::new();
    time("ladder set+process (1 sub)", |i| {
        lad.set(1000.0 + (i % 50) as f32 * 10.0, 4.0 * FS, 3.0);
        lad.process(((i % 97) as f32 / 48.0) - 1.0)
    });
    let mut up = Oversampler::new(Factor::X4);
    let mut down = Oversampler::new(Factor::X4);
    time("oversampler up+down 4x", |i| {
        let mut b = [0.0f32; 4];
        let mut y = [0.0f32; 1];
        up.upsample(&[((i % 97) as f32 / 48.0) - 1.0], &mut b);
        down.downsample(&b, &mut y);
        y[0]
    });
    // P13.3: the same work for four voices in lanes (one call = four voices).
    let mut os4 = OversamplerN::<4>::new(Factor::X4);
    time("lane oversampler 4x (4 voices)", |i| {
        let x = ((i % 97) as f32 / 48.0) - 1.0;
        let mut b = [[0.0f32; 4]; 4];
        os4.upsample([x, -x, 0.5 * x, 0.25], &mut b);
        os4.downsample(&b)[0]
    });
    let vca = FinalVca::new();
    time("final vca", |i| {
        vca.process(0.3 + (i % 10) as f32 * 0.01, 0.7)
    });
    let mut env = Adsr::new(FS);
    env.set_knobs(3.0, 6.0, 4.0, 3.0);
    env.gate(true);
    time("adsr", |_| env.process());
    let mut lfo = Lfo::new(FS, 0.2);
    let sh = Shapes {
        saw: true,
        tri: true,
        square: false,
    };
    time("lfo", |_| lfo.process(6.0, sh));
    let mut wn = WheelNoise::new(3, FS);
    let mut an = AudioNoise::new(3, FS);
    time("noise wheel+audio", |_| wn.process() + an.process());
    let wm = WheelMod::new(wheel_rms());
    time("wheel mod + route", |i| {
        let b = wm.process(0.5, 0.1, 3.0, 0.3 + (i % 3) as f32 * 0.01);
        wmod::route(
            b,
            wmod::Dest {
                freq_a: true,
                freq_b: true,
                pw_a: true,
                pw_b: true,
                filter: true,
            },
        )
        .freq_a_oct
    });
    let mut g = Glide::new(FS, 0.0);
    time("glide", |i| g.process((i % 2) as f32, 5.0));
    time("pitch bend", |i| pitch_bend_semis((i % 100) as f32 * 0.01));
    let mut smoothers: Vec<Smoother> = (0..28).map(|_| Smoother::new(0.0)).collect();
    for s in &mut smoothers {
        s.set_time(FS, 0.005);
        s.set_ramp(128);
        s.set_target(1.0);
    }
    time("28 knob smoothers", |_| {
        smoothers.iter_mut().map(|s| s.next_value()).sum()
    });
    let mut d = OscDrift::new(1, 0, 0, 1.0, FS / 128.0);
    time("drift step (per block)", |_| d.next_v());
    // A whole voice, full-modulation patch, gate open.
    let mut e = engine::Engine::new(48_000.0);
    for &(id, v) in FULL {
        e.set(id, v);
    }
    let p = *e.patch();
    let mut v = engine::voice::Voice::new(FS, 1, 0, 1.0);
    v.control(&p, false);
    v.gate(true);
    let sh = engine::voice::Shared::default();
    time("voice.process (4x)", |_| v.process(&p, &sh));
    let mut v2 = engine::voice::Voice::new(FS, 1, 0, 1.0);
    v2.set_factor(Factor::X2);
    v2.control(&p, false);
    v2.gate(true);
    time("voice.process (2x)", |_| v2.process(&p, &sh));
    let mut v3 = engine::voice::Voice::new(FS, 1, 0, 1.0);
    v3.control(&p, false);
    v3.gate(true);
    time("voice.filter_in (4x)", |_| v3.filter_in(&p, &sh).x[1]);
    let mut v4 = engine::voice::Voice::new(FS, 1, 0, 1.0);
    v4.control(&p, false);
    v4.gate(true);
    time("voice.filter_out (4x)", |i| {
        v4.filter_out(&[(i % 7) as f32 * 0.1; 4], 0.5)
    });
    let mut lane = dsp::filter::NlLadder4x4::new();
    time("lane set+process (1 sub)", |i| {
        let x = ((i % 97) as f32 / 48.0) - 1.0;
        lane.set([1000.0 + (i % 50) as f32 * 10.0; 4], 4.0 * FS, [3.0; 4]);
        lane.process([x, -x, 0.5 * x, 0.1])[0]
    });
}

const FULL: &[(&str, f32)] = &[
    ("osc_a_saw", 1.0),
    ("osc_a_pulse", 1.0),
    ("osc_a_sync", 1.0),
    ("osc_b_saw", 1.0),
    ("osc_b_tri", 1.0),
    ("osc_b_pulse", 1.0),
    ("mix_osc_b", 7.0),
    ("mix_noise", 3.0),
    ("filter_cutoff", 5.0),
    ("filter_resonance", 7.0),
    ("filter_env_amount", 5.0),
    ("pmod_osc_b", 4.0),
    ("pmod_filt_env", 4.0),
    ("pmod_freq_a", 1.0),
    ("pmod_pw_a", 1.0),
    ("pmod_filter", 1.0),
];

#[allow(dead_code)]
fn unused() {}
