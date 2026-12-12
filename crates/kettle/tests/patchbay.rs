//! K4.1: every normal of the patch bay (SPEC §3) works unpatched and is broken by a cable;
//! CV, clock and gate inputs act as D-065 says. OUT_PITCH at step pitch 0 V is the "dead"
//! source used to show a broken normal.

use kettle::Engine;
use kettle::jacks::*;

const FS: f32 = 48_000.0;

fn run(e: &mut Engine, frames: usize) -> Vec<f32> {
    let mut v = vec![0.0f32; frames];
    for c in v.chunks_mut(128) {
        e.process(c);
    }
    v
}

fn rms(x: &[f32]) -> f32 {
    (x.iter().map(|v| v * v).sum::<f32>() / x.len() as f32).sqrt()
}

/// Hits in `frames`: rises of the VCA envelope.
fn count_hits(e: &mut Engine, frames: usize) -> usize {
    let mut buf = [0.0f32; 1];
    let (mut prev, mut falling, mut n) = (e.envelopes()[2], true, 0);
    for _ in 0..frames {
        e.process(&mut buf);
        let l = e.envelopes()[2];
        if l > prev && falling {
            n += 1;
        }
        falling = l <= prev;
        prev = l;
    }
    n
}

fn running(tempo_hz: f32) -> Engine {
    let mut e = Engine::new(FS, 1);
    let l = kettle::map::TEMPO_HZ;
    e.set(
        "tempo",
        10.0 * (tempo_hz / l.at_min).ln() / (l.at_max / l.at_min).ln(),
    );
    e.set("vca_decay", 0.0);
    e.set("run", 1.0);
    e
}

#[test]
fn trigger_normal_follows_the_sequencer_until_patched() {
    let mut e = running(10.0);
    assert!(count_hits(&mut e, 48_000) >= 9);
    assert!(e.connect(IN_TRIGGER, OUT_PITCH));
    assert_eq!(
        count_hits(&mut e, 48_000),
        0,
        "a dead cable at TRIGGER stops the hits"
    );
    // The TRIGGER output still pulses with every step, so patched back it plays again.
    assert!(e.connect(IN_TRIGGER, OUT_TRIGGER));
    assert!(count_hits(&mut e, 48_000) >= 9);
    e.disconnect(IN_TRIGGER);
    assert!(count_hits(&mut e, 48_000) >= 9);
}

#[test]
fn velocity_normal_is_the_step_velocity_until_patched() {
    let mut e = Engine::new(FS, 1);
    e.set("velocity_1", 5.0);
    e.set("trigger", 1.0);
    run(&mut e, 60);
    let v = e.envelopes()[2];
    assert!((v - 0.5).abs() < 0.03, "{v}");
    assert!((e.outputs()[OUT_VELOCITY] - 2.5).abs() < 1e-6);
    let mut e = Engine::new(FS, 1);
    e.set("velocity_1", 5.0);
    e.connect(IN_VELOCITY, OUT_PITCH); // 0 V
    run(&mut e, 1); // the outputs exist from the first sample
    e.set("trigger", 1.0);
    run(&mut e, 60);
    assert_eq!(e.envelopes()[2], 0.0, "0 V at VELOCITY: a silent hit");
}

fn noise_patch(e: &mut Engine) {
    for (id, v) in [
        ("vco1_level", 0.0),
        ("noise_level", 10.0),
        ("vcf_cutoff", 10.0),
        ("vca_decay", 10.0),
    ] {
        e.set(id, v);
    }
    run(e, 4800); // let the level smoothing settle
}

#[test]
fn ext_audio_normal_is_the_noise_until_patched() {
    let mut e = Engine::new(FS, 1);
    noise_patch(&mut e);
    e.set("trigger", 1.0);
    assert!(rms(&run(&mut e, 4800)) > 0.05);
    let mut e = Engine::new(FS, 1);
    noise_patch(&mut e);
    e.connect(IN_EXT_AUDIO, OUT_PITCH);
    e.set("trigger", 1.0);
    assert!(
        rms(&run(&mut e, 4800)) < 1e-4,
        "the cable replaces the noise"
    );
    // A real signal at EXT AUDIO goes through.
    let mut e = Engine::new(FS, 1);
    noise_patch(&mut e);
    e.connect(IN_EXT_AUDIO, OUT_VCO1);
    e.set("trigger", 1.0);
    assert!(rms(&run(&mut e, 4800)) > 0.05);
}

#[test]
fn vcf_mod_normal_is_the_noise_until_patched() {
    // VCO 1 through a low-pass whose cutoff the noise modulates.
    let render = |mod_knob: f32, patched: bool| {
        let mut e = Engine::new(FS, 1);
        for (id, v) in [
            ("vcf_cutoff", 4.0),
            ("vca_decay", 10.0),
            ("vcf_eg_amount", 5.0),
            ("vcf_noise_mod", mod_knob),
        ] {
            e.set(id, v);
        }
        if patched {
            e.connect(IN_VCF_MOD, OUT_PITCH);
        }
        e.set("trigger", 1.0);
        run(&mut e, 4800)
    };
    let plain = render(0.0, false);
    let modded = render(10.0, false);
    let broken = render(10.0, true);
    let diff = |a: &[f32], b: &[f32]| rms(&a.iter().zip(b).map(|(x, y)| x - y).collect::<Vec<_>>());
    assert!(
        diff(&plain, &modded) > 1e-3,
        "noise moves the cutoff unpatched"
    );
    assert!(
        diff(&plain, &broken) < 1e-6,
        "a 0 V cable replaces the noise"
    );
}

#[test]
fn pitch_cv_adds_volts_per_octave() {
    // VCO 1 CV from the PITCH output at +1 V (step 1 at +12 semitones): an octave up.
    let freq = |patched: bool| {
        let mut e = Engine::new(FS, 1);
        for (id, v) in [
            ("vcf_cutoff", 10.0),
            ("vca_decay", 10.0),
            ("seq_pitch_mod", 1.0),
            ("pitch_1", 6.0),
        ] {
            e.set(id, v);
        }
        if patched {
            e.connect(IN_VCO1_CV, OUT_PITCH);
        }
        e.set("trigger", 1.0);
        let x = run(&mut e, 48_000);
        let ups = x.windows(2).filter(|w| w[0] < 0.0 && w[1] >= 0.0).count();
        ups as f32
    };
    let (a, b) = (freq(false), freq(true));
    assert!((b / a - 2.0).abs() < 0.02, "{a} -> {b}");
}

#[test]
fn adv_clock_replaces_the_tempo() {
    // VCO 1 as a 10 Hz square clock: 10 steps per second whatever TEMPO says.
    let mut e = running(50.0);
    let law = kettle::map::VCO_FREQ_HZ;
    e.set(
        "vco1_freq",
        10.0 * (10.0 / law.at_min).ln() / (law.at_max / law.at_min).ln(),
    );
    e.set("vco1_square", 1.0);
    e.connect(IN_ADV_CLOCK, OUT_VCO1);
    let n = count_hits(&mut e, 96_000);
    assert!((19..=21).contains(&n), "{n} steps in 2 s at a 10 Hz clock");
    e.disconnect(IN_ADV_CLOCK);
    assert!(
        count_hits(&mut e, 48_000) > 40,
        "TEMPO back after unpatching"
    );
}

#[test]
fn run_stop_gate_starts_without_a_hit_and_stops() {
    // RUN/STOP from the VELOCITY output: 5 V on step 1, 0 V on step 2 (velocity 0).
    let mut e = Engine::new(FS, 1);
    let l = kettle::map::TEMPO_HZ;
    e.set(
        "tempo",
        10.0 * (1.0 / l.at_min).ln() / (l.at_max / l.at_min).ln(),
    ); // 1 step/s
    e.set("velocity_2", 0.0);
    e.connect(IN_RUN_STOP, OUT_VELOCITY);
    run(&mut e, 24_000);
    assert_eq!(e.envelopes(), [0.0; 3], "a gate start plays nothing");
    assert_eq!(e.current_step(), 0);
    run(&mut e, 48_000);
    assert_eq!(e.current_step(), 1, "the clock ran to step 2");
    run(&mut e, 144_000);
    assert_eq!(e.current_step(), 1, "0 V at step 2 stopped it there");
}

#[test]
fn outputs_carry_the_documented_signals() {
    let mut e = Engine::new(FS, 1);
    e.set("pitch_1", 7.5); // +30 semitones = 2.5 V
    e.set("trigger", 1.0);
    run(&mut e, 10);
    let o = e.outputs();
    assert!((o[OUT_PITCH] - 2.5).abs() < 1e-5, "{o:?}");
    assert_eq!(
        o[OUT_TRIGGER], TRIGGER_OUT_V,
        "pulse while the hit is fresh"
    );
    assert!(o[OUT_VCA_EG] > 0.0 && o[OUT_VCA_EG] <= EG_OUT_V);
    run(&mut e, 480);
    assert_eq!(e.outputs()[OUT_TRIGGER], 0.0, "about 1 ms long");
}

#[test]
fn unplugging_a_gate_input_reads_as_0_v() {
    // K4.4: a removed cable leaves the input at 0 V, so a high gate falls.
    use kit::Instrument;
    // RUN/STOP held high by VELOCITY (5 V): running; unplugged: stopped.
    let mut e = Engine::new(FS, 1);
    e.connect(IN_RUN_STOP, OUT_VELOCITY);
    run(&mut e, 480);
    assert_eq!(e.indicator(1), 1.0, "a high gate runs the sequencer");
    e.disconnect(IN_RUN_STOP);
    run(&mut e, 480);
    assert_eq!(e.indicator(1), 0.0, "unplugged RUN/STOP stops it");
    // TRIGGER held high, unplugged, patched again: the new cable's rise is a hit.
    let mut e = Engine::new(FS, 1);
    e.connect(IN_TRIGGER, OUT_VELOCITY);
    assert_eq!(count_hits(&mut e, 4800), 1);
    e.disconnect(IN_TRIGGER);
    run(&mut e, 48_000);
    e.connect(IN_TRIGGER, OUT_VELOCITY);
    assert_eq!(
        count_hits(&mut e, 4800),
        1,
        "re-patching gives a rising edge"
    );
}

/// R2a: an input driven from outside (another instrument's output in the rack) acts as a
/// cable carrying that value; clearing it restores the normal; `jack_out` reports outputs.
#[test]
fn an_external_value_at_an_input_acts_as_a_cable() {
    use kit::Instrument;
    let mut e = running(10.0);
    assert!(count_hits(&mut e, 24_000) >= 4);
    e.set_jack_external(IN_TRIGGER, Some(0.0));
    assert_eq!(
        count_hits(&mut e, 48_000),
        0,
        "a 0 V source at TRIGGER stops the hits"
    );
    // A 10 Hz pulse from outside plays it again, one hit a pulse.
    let mut hits = 0;
    for k in 0..10 {
        e.set_jack_external(IN_TRIGGER, Some(if k % 2 == 0 { 5.0 } else { 0.0 }));
        hits += count_hits(&mut e, 2_400);
        e.set_jack_external(IN_TRIGGER, Some(0.0));
        hits += count_hits(&mut e, 2_400);
    }
    assert_eq!(hits, 5);
    e.set_jack_external(IN_TRIGGER, None);
    assert!(count_hits(&mut e, 48_000) >= 9, "back to the sequencer");
    run(&mut e, 64);
    let outs = e.outputs();
    for (k, &v) in outs.iter().enumerate() {
        assert_eq!(e.jack_out(k).to_bits(), v.to_bits(), "output {k}");
    }
    assert!(e.jack_out(OUTPUTS).is_nan());
}
