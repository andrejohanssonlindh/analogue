//! Allocation-guard test (P3.5; CLAUDE.md hard rule): no real-time path allocates.
//! Every `process()`-path function is run under the counting allocator after its
//! objects are built; the total goes to reports/metrics/realtime.json as
//! `realtime.allocations_in_process` (threshold: max 0). Extend this test whenever a
//! new real-time path is added.

use alloc_guard::{GuardAlloc, count_allocations, is_installed};
use dsp::blep::PolyBlep4;
use dsp::blosc::{BlOsc, FmBreak, Os2Osc, VoiceOsc};
use dsp::drift::OscDrift;
use dsp::expconv::{BiasTable, ExpConverter};
use dsp::filter::{Ladder4, LinNlLadder4, NlLadder4, WarpEq, cutoff_hz, resonance_k};
use dsp::oversample::{Factor, Oversampler};
use dsp::pitch::{OscBMode, osc_a_cv, osc_b_cv};
use dsp::rng::ToleranceProfile;
use dsp::rng::{RandomWalk, WhiteNoise};
use dsp::smooth::{Smoother, Steps};
use engine::{BLOCK_FRAMES, Engine, Event, Options, Quality, Settings};

#[global_allocator]
static ALLOC: GuardAlloc = GuardAlloc;

fn guarded(name: &str, total: &mut Vec<(String, usize)>, f: impl FnOnce()) {
    let (_, n) = count_allocations(f);
    total.push((name.to_string(), n));
}

#[test]
fn realtime_paths_do_not_allocate() {
    assert!(
        is_installed(),
        "guard allocator not active: the test would prove nothing"
    );
    let mut results = Vec::new();

    // Engine.
    let mut engine = Engine::new(48_000.0);
    let mut block = [0.0f32; BLOCK_FRAMES];
    guarded("engine.handle+process", &mut results, || {
        engine.handle(Event::NoteOn {
            note: 60,
            velocity: 100,
        });
        for _ in 0..100 {
            engine.process(&mut block);
        }
        engine.handle(Event::NoteOff { note: 60 });
        engine.process(&mut block);
    });

    // Full engine (P9.1): every control set by id, chords, unison and glide, wheels,
    // A-440, Retune (recalibrates the oscillators) and the warm-up.
    let mut engine = Engine::with_options(
        96_000.0,
        Options {
            settings: Settings {
                voices: 10,
                stepped: true,
                velocity: true,
                ..Settings::default()
            },
            ..Options::default()
        },
    );
    guarded("engine full patch", &mut results, || {
        for (id, v) in [
            ("osc_a_pulse", 1.0),
            ("osc_a_sync", 1.0),
            ("osc_b_saw", 1.0),
            ("osc_b_tri", 1.0),
            ("osc_b_pulse", 1.0),
            ("mix_osc_b", 7.0),
            ("mix_noise", 3.0),
            ("filter_resonance", 9.0),
            ("filter_env_amount", 6.0),
            ("filter_kbd", 1.0),
            ("pmod_osc_b", 5.0),
            ("pmod_filt_env", 5.0),
            ("pmod_freq_a", 1.0),
            ("pmod_pw_a", 1.0),
            ("pmod_filter", 1.0),
            ("wmod_freq_a", 1.0),
            ("wmod_freq_b", 1.0),
            ("wmod_pw_a", 1.0),
            ("wmod_pw_b", 1.0),
            ("wmod_filter", 1.0),
            ("wmod_source_mix", 5.0),
            ("lfo_saw", 1.0),
            ("lfo_square", 1.0),
            ("mod_wheel", 0.7),
            ("pitch_wheel", -0.6),
            ("master_tune", 2.0),
            ("a440", 1.0),
            ("release", 1.0),
            ("release_pedal", 1.0),
            ("osc_b_lo_freq", 1.0),
        ] {
            engine.set(id, v);
        }
        engine.settle(0.01);
        for k in [36u8, 40, 43, 47, 50, 55, 60, 64, 67, 71, 74] {
            engine.handle(Event::NoteOn {
                note: k,
                velocity: 100,
            });
        }
        for _ in 0..20 {
            engine.process(&mut block);
        }
        engine.set("unison", 1.0);
        engine.set("glide", 6.0);
        engine.handle(Event::NoteOn {
            note: 30,
            velocity: 100,
        });
        engine.process(&mut block);
        engine.handle(Event::NoteOff { note: 30 });
        engine.handle(Event::Retune);
        engine.set("retune", 1.0);
        engine.process(&mut block);
        // Global settings (P9.3): quality, voices, slop (rebuilds voices), tuning.
        let s = *engine.settings();
        engine.set_settings(&Settings {
            quality: Quality::Standard,
            voices: 6,
            slop: 1.5,
            a4_hz: 442.0,
            stepped: false,
            ..s
        });
        engine.handle(Event::NoteOn {
            note: 60,
            velocity: 30,
        });
        engine.process(&mut block);
        // Arpeggiator (P15.3): handover, every pattern, chord, latch, off again.
        engine.set("unison", 0.0);
        engine.set("arp_on", 1.0);
        engine.set("arp_tempo", 240.0);
        engine.set("arp_division", 5.0);
        engine.set("arp_octaves", 4.0);
        for k in [48u8, 52, 55, 59, 62] {
            engine.handle(Event::NoteOn {
                note: k,
                velocity: 90,
            });
        }
        for pattern in 0..13 {
            engine.set("arp_pattern", pattern as f32);
            for _ in 0..30 {
                engine.process(&mut block);
            }
        }
        engine.set("arp_latch", 1.0);
        engine.handle(Event::NoteOff { note: 48 });
        engine.process(&mut block);
        engine.set("arp_latch", 0.0);
        engine.process(&mut block);
        engine.set("arp_on", 0.0);
        engine.process(&mut block);
    });

    // Smoother, smooth and stepped.
    let mut s = Smoother::new(0.0);
    s.set_time(48_000.0, 0.005);
    s.set_ramp(BLOCK_FRAMES as u32);
    guarded("smoother", &mut results, || {
        for i in 0..100 {
            s.set_target((i % 7) as f32 / 7.0);
            s.fill(&mut block);
        }
        s.set_steps(Some(Steps {
            min: 0.0,
            max: 1.0,
            levels: 128,
        }));
        s.set_target(0.3);
        s.fill(&mut block);
    });

    // Oversampler, every factor, up and down.
    let mut hi = [0.0f32; 4 * BLOCK_FRAMES];
    for f in [Factor::X1, Factor::X2, Factor::X4] {
        let mut os = Oversampler::new(f);
        let n = BLOCK_FRAMES * f.ratio();
        guarded(&format!("oversampler {f:?}"), &mut results, || {
            for _ in 0..50 {
                os.upsample(&block, &mut hi[..n]);
                os.downsample(&hi[..n], &mut block);
            }
        });
    }

    // Random sources.
    let mut noise = WhiteNoise::new(1);
    let mut walk = RandomWalk::new(2, 0.1, 1.0, 1000.0);
    guarded("noise+walk", &mut results, || {
        for _ in 0..100 {
            noise.fill_uniform(&mut block);
            block[0] += noise.gaussian() + walk.next_value();
        }
    });

    // Oscillators (Phase 4): every step variant of the chosen VoiceOsc and the candidates.
    let mut a: VoiceOsc = BlOsc::new(48_000.0, 0.3, 2.5);
    let mut b: VoiceOsc = BlOsc::new(48_000.0, 0.7, 2.5);
    let mut p4: BlOsc<PolyBlep4> = BlOsc::new(48_000.0, 0.1, 2.5);
    let mut os2 = Os2Osc::new(48_000.0, 0.2, 2.5);
    let brk = [FmBreak {
        x: 0.4,
        before_hz: 600.0,
        after_hz: 300.0,
    }];
    guarded("oscillators", &mut results, || {
        let mut acc = 0.0f32;
        for i in 0..20_000 {
            let ob = b.step(173.0, 2.5);
            let fa = 440.0 + (i % 50) as f32;
            let oa = a.step_sync(fa, 1.0 + (i % 3) as f32, b.last_reset());
            let of = a.step_full(fa, 2.5, Some(0.5), if i % 9 == 0 { &brk } else { &[] });
            acc += ob.saw + oa.tri + of.pulse;
            acc += p4.step(fa, 2.5).saw + os2.step(fa, 2.5).pulse;
        }
        block[0] = acc;
    });

    // Pitch path (Phase 4): panel CVs, drift, converter with TUNE biases.
    let profile = ToleranceProfile::generate(5, 0);
    let conv = ExpConverter::new(&profile, 0, 1.0);
    let table = BiasTable::calibrate(|cv| conv.hz(cv));
    let mut drift = OscDrift::new(5, 0, 0, 1.0, 375.0);
    guarded("pitch path", &mut results, || {
        let mut acc = 0.0f32;
        for i in 0..10_000 {
            let key = (i % 61) as f32 / 12.0;
            let mode = OscBMode {
                keyboard: i % 2 == 0,
                lo_freq: i % 3 == 0,
            };
            let cv = osc_a_cv(key, (i % 121) as u8) + drift.next_v();
            acc += conv.hz(osc_b_cv(key, 60, 7, mode));
            acc += conv.hz(cv + table.bias_v(cv));
        }
        block[0] = acc;
    });

    // Filter core (P5.1, P5.2).
    let mut nl = NlLadder4::new();
    let mut eq = WarpEq::new();
    guarded("filter nonlinear", &mut results, || {
        for i in 0..20_000 {
            nl.set(200.0 + (i % 100) as f32 * 50.0, 96_000.0, 3.8);
            block[0] = eq.process(nl.process(if i % 50 < 25 { 2.0 } else { -2.0 }));
        }
    });
    // Self-oscillation with internal noise through the control laws (P5.5).
    let mut so = NlLadder4::new();
    so.set_noise(3, dsp::filter::SELF_NOISE_RMS);
    guarded("filter self-osc", &mut results, || {
        for i in 0..20_000 {
            let cv = dsp::filter_cv::filter_cv(&dsp::filter_cv::FilterCvIn {
                cutoff_knob: 40.0 / 12.0,
                kbd: true,
                key_v: (i % 64) as f32 * 0.05,
                env_amount: 5.0,
                env: (i % 100) as f32 / 100.0,
                pmod: if i % 7 < 3 { 0.5 } else { -0.5 },
                wmod: 0.1,
            });
            so.set(cutoff_hz(cv), 96_000.0, resonance_k(10.0));
            block[0] = so.process(0.0);
        }
    });
    // Final VCA (P6.3).
    let vca = dsp::vca::FinalVca::new();
    guarded("final vca", &mut results, || {
        for i in 0..20_000 {
            let x = if i % 50 < 25 { 3.0 } else { -3.0 };
            block[0] = vca.process(x, (i % 100) as f32 / 100.0);
        }
    });
    // ADSR (P6.1): gates, retriggers and knob changes.
    let mut env = dsp::env::Adsr::new(48_000.0);
    guarded("adsr", &mut results, || {
        for i in 0..20_000 {
            if i % 500 == 0 {
                env.set_knobs((i % 11) as f32, 3.0, 5.0, 4.0);
                env.gate(i % 1000 == 0);
            }
            block[0] = env.process();
        }
    });
    // Glide and pitch bend (P8.4).
    let mut glide = dsp::perf::Glide::new(48_000.0, 0.0);
    guarded("glide and bend", &mut results, || {
        for i in 0..20_000 {
            block[0] = glide.process((i / 5000) as f32, (i % 11) as f32)
                + dsp::perf::pitch_bend_semis((i % 201) as f32 / 100.0 - 1.0);
        }
    });
    // Voice assignment and unison (P8.5).
    let mut va = engine::alloc::Allocator::new(5);
    guarded("voice assignment", &mut results, || {
        for i in 0..20_000u32 {
            let k = (i * 7 % 61) as u8 + 30;
            if i % 1000 == 0 {
                va.set_unison(i % 2000 == 0);
            }
            if i % 3 == 0 {
                va.note_off(k);
            } else {
                va.note_on(k);
            }
        }
    });
    // Poly-mod bus, routing and the cutoff smoother (P8.3).
    let mut sm = dsp::filter_cv::CutoffSmoother::new(192_000.0, 1000.0);
    let pw = dsp::pmod::OscBWaves {
        saw: true,
        pulse: false,
        tri: true,
    };
    let pd = dsp::pmod::Dest {
        freq_a: true,
        pw_a: true,
        filter: true,
    };
    guarded("poly-mod", &mut results, || {
        for i in 0..20_000 {
            let v = dsp::pmod::bus_v((i % 10) as f32, 0.0, (i % 5) as f32, pw, 7.0, 0.5, 3.0);
            let r = dsp::pmod::route(v, pd);
            block[0] = sm.process(1000.0 * (1.0 + r.filter_bus)) + r.freq_a_oct + r.pw_a_v;
        }
    });
    // Wheel-mod source mix, wheel VCA and routing (P8.2).
    let wm = dsp::wmod::WheelMod::new(dsp::noise::wheel_rms());
    let mut wnoise = dsp::noise::WheelNoise::new(9, 48_000.0);
    let dest = dsp::wmod::Dest {
        freq_a: true,
        freq_b: true,
        pw_a: true,
        pw_b: true,
        filter: true,
    };
    guarded("wheel-mod", &mut results, || {
        for i in 0..20_000 {
            let bus = wm.process((i % 3) as f32 - 1.0, wnoise.process(), (i % 11) as f32, 0.7);
            block[0] = dsp::wmod::route(bus, dest).freq_a_oct;
        }
    });
    // LFO (P8.1).
    let mut lfo = dsp::lfo::Lfo::new(48_000.0, 0.1);
    let all = dsp::lfo::Shapes {
        saw: true,
        tri: true,
        square: true,
    };
    guarded("lfo", &mut results, || {
        for i in 0..20_000 {
            block[0] = lfo.process((i % 11) as f32, all);
        }
    });
    // Output stage (P7.3), hiss on.
    let mut out = dsp::output::OutputStage::new(48_000.0);
    out.set_hiss(Some(4));
    guarded("output stage", &mut results, || {
        for i in 0..20_000 {
            block[0] = out.process((i % 7) as f32 - 3.0, (i % 11) as f32);
        }
    });
    // Noise sources (P7.2).
    let mut an = dsp::noise::AudioNoise::new(1, 48_000.0);
    let mut wn = dsp::noise::WheelNoise::new(2, 48_000.0);
    guarded("noise", &mut results, || {
        for _ in 0..20_000 {
            block[0] = an.process() + wn.process();
        }
    });
    // Four voices in lanes (P5.9a).
    let mut v4 = dsp::filter::NlLadder4x4::new();
    guarded("filter lanes", &mut results, || {
        for i in 0..20_000 {
            let fc = 200.0 + (i % 100) as f32 * 50.0;
            v4.set([fc, fc * 1.1, fc * 1.2, fc * 1.3], 192_000.0, [3.8; 4]);
            let x = if i % 50 < 25 { 2.0 } else { -2.0 };
            block[0] = v4.process([x, -x, 0.5 * x, x])[0];
        }
    });
    let mut lnl = LinNlLadder4::new();
    guarded("filter linearised", &mut results, || {
        for i in 0..20_000 {
            lnl.set(200.0 + (i % 100) as f32 * 50.0, 96_000.0, 3.8);
            block[0] = lnl.process(if i % 50 < 25 { 2.0 } else { -2.0 });
        }
    });
    let mut lad = Ladder4::new();
    guarded("filter ladder", &mut results, || {
        for i in 0..20_000 {
            lad.set(200.0 + (i % 100) as f32 * 50.0, 96_000.0, 3.0);
            block[0] = lad.process(if i % 50 < 25 { 1.0 } else { -1.0 });
        }
    });

    let total: usize = results.iter().map(|(_, n)| n).sum();
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../reports/metrics");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(
        dir.join("realtime.json"),
        format!("{{\n  \"realtime.allocations_in_process\": {total}\n}}\n"),
    )
    .unwrap();
    assert_eq!(total, 0, "allocations in real-time paths: {results:?}");
}
