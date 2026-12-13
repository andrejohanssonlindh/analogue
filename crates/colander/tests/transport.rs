//! C3.1–C3.4: clock, rhythm generators, sequencers and transport, through the engine's
//! controls and jacks (SPEC §2, D-112 rows 19–25, D-118).

use colander::Engine;
use colander::jacks::{INPUT_IDS, OUTPUT_IDS};
use colander::transport::{Controls, Transport};
use kit::Instrument;
use kit::clockdiv::Merge;

const FS: f32 = 48_000.0;

fn inp(id: &str) -> usize {
    INPUT_IDS.iter().position(|&j| j == id).unwrap()
}

fn out(id: &str) -> usize {
    OUTPUT_IDS.iter().position(|&j| j == id).unwrap()
}

/// An engine with every rhythm generator unassigned, EG off, the sequencers' steps at
/// the centre.
fn engine() -> Engine {
    let mut e = Engine::new(FS, 3);
    for k in 1..=4 {
        e.set(&format!("rhythm{k}_seq1"), 0.0);
        e.set(&format!("rhythm{k}_seq2"), 0.0);
    }
    e
}

/// Runs `n` samples; per sample, the output jacks' volts.
fn run(e: &mut Engine, n: usize) -> Vec<[f32; 15]> {
    let mut x = [0.0f32; 1];
    (0..n)
        .map(|_| {
            e.process(&mut x);
            core::array::from_fn(|k| e.jack_out(k))
        })
        .collect()
}

/// Sample indices where output `k` rises, a high first sample counting as a rise.
fn rises0(o: &[[f32; 15]], k: usize) -> Vec<usize> {
    (0..o.len())
        .filter(|&i| o[i][k] > 2.5 && (i == 0 || o[i - 1][k] <= 2.5))
        .collect()
}

/// Sample indices where output `k` rises inside the run (a pulse still high from before
/// the run is not a rise).
fn rises(o: &[[f32; 15]], k: usize) -> Vec<usize> {
    rises0(o, k).into_iter().filter(|&i| i > 0).collect()
}

/// Lets the control smoothing settle (a few ms).
fn settle(e: &mut Engine) {
    let _ = run(e, 2400);
}

// ---- C3.1 clock ----

#[test]
fn tempo_pulses_sit_on_the_grid_at_both_ends() {
    for (knob, hz) in [(0.0, 0.333f64), (10.0, 50.0)] {
        let mut e = engine();
        e.set("tempo", knob);
        e.set("play", 1.0);
        let period = f64::from(FS) / hz;
        let o = run(&mut e, (period * 4.5) as usize);
        let r = rises0(&o, out("out_clock"));
        assert_eq!(r.len(), 5, "{hz} Hz: {r:?}");
        assert_eq!(r[0], 0, "PLAY pulses at once");
        for (k, &i) in r.iter().enumerate() {
            let want = period * k as f64;
            assert!(
                (i as f64 - want).abs() <= 1.0,
                "{hz} Hz pulse {k}: {i} vs {want:.2}"
            );
        }
    }
}

#[test]
fn no_clock_out_while_stopped_and_it_stops_with_play() {
    let mut e = engine();
    e.set("tempo", 10.0);
    let o = run(&mut e, 48_000);
    assert!(rises0(&o, out("out_clock")).is_empty());
    e.set("play", 1.0);
    let o = run(&mut e, 4800);
    assert_eq!(rises0(&o, out("out_clock")).len(), 5);
    e.set("play", 0.0);
    let o = run(&mut e, 4800);
    assert!(rises(&o, out("out_clock")).is_empty() && o[500][out("out_clock")] == 0.0);
}

#[test]
fn clock_input_overrides_tempo_and_midi_clock_overrides_both() {
    let mut e = engine();
    e.set("tempo", 10.0); // 50 Hz
    e.set("play", 1.0);
    // CLOCK input: a 10 ms pulse every 1000 samples.
    let clk = inp("in_clock");
    let mut o = Vec::new();
    for i in 0..10_000 {
        e.set_jack_external(clk, Some(if i % 1000 < 480 { 5.0 } else { 0.0 }));
        o.extend(run(&mut e, 1));
    }
    let r = rises(&o, out("out_clock"));
    let edges: Vec<usize> = (0..10).map(|k| k * 1000).collect();
    // The first pulse is PLAY's on TEMPO, before the input was patched; then the input's.
    assert_eq!(&r[r.len() - 9..], &edges[1..], "{r:?}");
    // MIDI clock: a tick every 100 samples, a base pulse every 6 ticks, while the input
    // keeps pulsing.
    let mut o = Vec::new();
    for i in 0..12_000 {
        if i % 100 == 0 {
            e.midi_realtime(0xF8);
        }
        e.set_jack_external(clk, Some(if i % 1000 < 480 { 5.0 } else { 0.0 }));
        o.extend(run(&mut e, 1));
    }
    let r = rises(&o, out("out_clock"));
    let gaps: Vec<usize> = r.windows(2).map(|w| w[1] - w[0]).collect();
    assert!(gaps.iter().skip(1).all(|&g| g == 600), "{r:?}");
    // MIDI stops: after the timeout the input clocks again.
    let mut o = Vec::new();
    for i in 0..48_000 {
        e.set_jack_external(clk, Some(if i % 1000 < 480 { 5.0 } else { 0.0 }));
        o.extend(run(&mut e, 1));
    }
    let r = rises(&o, out("out_clock"));
    assert!(r.iter().all(|&i| i % 1000 == 0) && r.len() >= 20, "{r:?}");
}

// ---- C3.2 rhythm generators ----

fn controls(div: [u8; 4], seq1: u32, merge: Merge) -> Controls {
    Controls {
        tempo_hz: 50.0,
        div,
        assigned: [seq1, 0],
        merge,
        clock_in: None,
    }
}

/// Per base pulse: whether sequencer 1 played.
fn plays(t: &mut Transport, c: &Controls, pulses: usize) -> Vec<bool> {
    let mut v = Vec::new();
    while v.len() < pulses {
        let k = t.tick(c);
        if k.base {
            v.push(k.played[0]);
        }
    }
    v
}

#[test]
fn generators_2_3_5_7_repeat_after_exactly_210_pulses() {
    let mut t = Transport::new(FS);
    t.set_playing(true);
    let c = controls([2, 3, 5, 7], 0b1111, Merge::Or);
    let p = plays(&mut t, &c, 420);
    assert_eq!(p[..210], p[210..], "period 210");
    for d in [2, 3, 5, 6, 7, 10, 14, 15, 21, 30, 35, 42, 70, 105] {
        assert!(p[..210 - d] != p[d..210], "no shorter period {d}");
    }
    // OR: a pulse plays when any generator fires.
    for (n, &on) in p.iter().enumerate() {
        assert_eq!(on, [2, 3, 5, 7].iter().any(|d| n % d == 0), "pulse {n}");
    }
}

#[test]
fn xor_plays_when_exactly_one_assigned_generator_fires() {
    let mut t = Transport::new(FS);
    t.set_playing(true);
    let c = controls([2, 3, 1, 1], 0b0011, Merge::Xor);
    let p = plays(&mut t, &c, 24);
    for (n, &on) in p.iter().enumerate() {
        assert_eq!(on, (n % 2 == 0) != (n % 3 == 0), "pulse {n}");
    }
    // Unassigned: never.
    let c = controls([1, 1, 1, 1], 0, Merge::Or);
    assert!(plays(&mut t, &c, 10).iter().all(|&on| !on));
}

#[test]
fn rhythm_input_plus_minus_5_v_from_the_centre_reaches_1_and_16() {
    for (v, div) in [(5.0f32, 1usize), (-5.0, 16), (0.0, 9)] {
        let mut e = engine();
        e.set("tempo", 10.0);
        e.set("rhythm1", 7.0); // /9
        e.set("rhythm1_seq1", 1.0);
        e.set_jack_external(inp("in_rhythm1"), Some(v));
        e.set("play", 1.0);
        let o = run(&mut e, 960 * 40);
        let r = rises(&o, out("out_seq1_clk"));
        let gaps: Vec<usize> = r.windows(2).map(|w| w[1] - w[0]).collect();
        assert!(
            !gaps.is_empty() && gaps.iter().all(|&g| g == 960 * div),
            "{v} V: {gaps:?}"
        );
    }
}

// ---- C3.3 sequencers ----

fn cents(a: f32, b: f32) -> f32 {
    1200.0 * (a / b).log2()
}

#[test]
fn steps_move_the_assigned_vco_by_the_seq_oct_span() {
    let mut e = engine();
    e.set("tempo", 10.0);
    e.set("rhythm1_seq1", 1.0);
    e.set("seq1_assign_osc", 1.0);
    e.set("vco1_freq", 0.0); // C4
    e.set("vco2_freq", 0.0);
    // Steps +1, −1, +0.5, 0 of the span.
    for (k, v) in [10.0, 0.0, 7.5, 5.0].iter().enumerate() {
        e.set(&format!("seq1_step{}", k + 1), *v);
    }
    settle(&mut e);
    for (oct, span) in [(0.0, 5.0f32), (1.0, 2.0), (2.0, 1.0)] {
        e.set("seq_oct", oct);
        e.set("play", 0.0);
        e.set("play", 1.0);
        for (k, frac) in [1.0f32, -1.0, 0.5, 0.0].iter().enumerate() {
            let _ = run(&mut e, 480);
            assert_eq!(e.transport().step(0), k);
            assert_eq!(Instrument::indicator(&e, 3), k as f32);
            let want = 261.625_58 * 2f32.powf(frac * span).min(10_000.0 / 261.625_58);
            let [hz1, hz2] = e.vco_hz();
            assert!(
                cents(hz1, want).abs() < 0.5,
                "span {span} step {k}: {hz1} vs {want}"
            );
            assert!(cents(hz2, 261.625_58).abs() < 0.5, "VCO 2 is not assigned");
            let seq = e.jack_out(out("out_seq1"));
            assert!((seq - frac * span).abs() < 1e-5, "SEQ 1 out {seq}");
            let _ = run(&mut e, 480);
        }
    }
}

#[test]
fn quantize_applies_to_the_step_and_the_seq_output() {
    let mut e = engine();
    e.set("tempo", 10.0);
    e.set("rhythm1_seq1", 1.0);
    e.set("seq1_assign_osc", 1.0);
    e.set("vco1_freq", 0.0);
    e.set("seq_oct", 2.0); // ±1 octave
    e.set("seq1_step1", 6.5); // +0.3 V = 3.6 semitones
    e.set("quantize", 1.0); // 12-ET
    settle(&mut e);
    e.set("play", 1.0);
    let _ = run(&mut e, 100);
    let want = 261.625_58 * 2f32.powf(4.0 / 12.0);
    assert!(cents(e.vco_hz()[0], want).abs() < 0.5, "{}", e.vco_hz()[0]);
    assert!((e.jack_out(out("out_seq1")) - 4.0 / 12.0).abs() < 1e-5);
    // The QUANTIZE hold: the SEQ output unquantized, the VCO still quantized.
    e.set("seq_out_unquantized", 1.0);
    let _ = run(&mut e, 10);
    assert!((e.jack_out(out("out_seq1")) - 0.3).abs() < 1e-5);
    assert!(cents(e.vco_hz()[0], want).abs() < 0.5);
    // The SEQ OCT hold: the SEQ output over ±5 V, the VCO still over ±1.
    e.set("seq_out_wide", 1.0);
    let _ = run(&mut e, 10);
    assert!((e.jack_out(out("out_seq1")) - 1.5).abs() < 1e-5);
    assert!(cents(e.vco_hz()[0], want).abs() < 0.5);
}

#[test]
fn a_sub_assigned_step_moves_the_divisor_by_1_6_per_volt() {
    let mut e = engine();
    e.set("tempo", 10.0);
    e.set("rhythm1_seq2", 1.0);
    e.set("seq2_assign_sub2", 1.0);
    e.set("vco2_sub1_freq", 7.0); // /9
    e.set("vco2_sub2_freq", 7.0);
    e.set("seq_oct", 2.0); // ±1 V
    e.set("seq2_step1", 10.0); // +1 V: 1.6 → 2 steps smaller
    e.set("seq2_step2", 0.0); // −1 V: 2 steps larger
    let _ = run(&mut e, 10);
    let vco1 = e.sub_divs()[0];
    let hz = e.vco_hz()[1];
    e.set("play", 1.0);
    let _ = run(&mut e, 100);
    assert_eq!(e.sub_divs()[1], [9, 7]);
    let _ = run(&mut e, 960);
    assert_eq!(e.sub_divs()[1], [9, 11]);
    assert_eq!(e.sub_divs()[0], vco1, "sequencer 2 leaves VCO 1's subs");
    assert_eq!(e.vco_hz()[1], hz, "ASSIGN OSC off: the VCO stays");
}

// ---- C3.4 transport and triggers ----

#[test]
fn reset_rewinds_and_the_next_pulse_plays_step_1() {
    let mut e = engine();
    e.set("tempo", 10.0);
    e.set("rhythm1_seq1", 1.0);
    e.set("rhythm1_seq2", 1.0);
    e.set("play", 1.0);
    let _ = run(&mut e, 960 * 2 + 10); // steps 1, 2, 3
    assert_eq!(e.transport().step(0), 2);
    e.set("reset", 1.0);
    e.set("reset", 0.0);
    assert_eq!((e.transport().step(0), e.transport().step(1)), (0, 0));
    let o = run(&mut e, 960);
    // The next pulse plays step 1 (SEQ CLK fires) without moving.
    assert_eq!(rises(&o, out("out_seq1_clk")).len(), 1);
    assert_eq!(e.transport().step(0), 0);
    let _ = run(&mut e, 960);
    assert_eq!(e.transport().step(0), 1);
    // Stopped: RESET rewinds and nothing moves until PLAY.
    e.set("play", 0.0);
    e.set("reset", 1.0);
    e.set("reset", 0.0);
    let o = run(&mut e, 960 * 3);
    assert!(rises(&o, out("out_seq1_clk")).is_empty() && e.transport().step(0) == 0);
}

#[test]
fn reset_held_replays_step_1_with_eg_triggers_and_next_moves_on() {
    let mut e = engine();
    e.set("tempo", 10.0);
    e.set("rhythm1_seq1", 1.0);
    e.set("eg", 1.0);
    e.set("play", 1.0);
    let _ = run(&mut e, 960 + 10);
    e.set("reset", 1.0);
    let o = run(&mut e, 960 * 4);
    assert_eq!(e.transport().step(0), 0);
    assert_eq!(
        rises(&o, out("out_trigger")).len(),
        4,
        "EGs keep triggering"
    );
    e.set("next", 1.0);
    e.set("next", 0.0);
    assert_eq!(e.transport().step(0), 1);
    let o = run(&mut e, 960 * 2);
    assert_eq!(
        e.transport().step(0),
        1,
        "held: stays on the step NEXT chose"
    );
    assert_eq!(
        rises0(&o, out("out_trigger"))[0],
        0,
        "NEXT while held triggers"
    );
    e.set("reset", 0.0);
    let _ = run(&mut e, 960);
    assert_eq!(e.transport().step(0), 2);
}

#[test]
fn next_moves_at_once_running_or_stopped_without_triggering() {
    let mut e = engine();
    e.set("eg", 1.0);
    for k in 1..=4 {
        let o = {
            e.set("next", 1.0);
            e.set("next", 0.0);
            run(&mut e, 200)
        };
        assert_eq!(e.transport().step(0), k % 4);
        assert_eq!(e.transport().step(1), k % 4);
        assert!(rises(&o, out("out_trigger")).is_empty());
    }
}

#[test]
fn eg_modes_gate_the_step_triggers_and_trigger_follows_the_mode() {
    // EG on: each step triggers; TRIGGER out 5 V for 1 ms.
    let mut e = engine();
    e.set("tempo", 10.0);
    e.set("rhythm1_seq1", 1.0);
    e.set("eg", 1.0);
    e.set("play", 1.0);
    let o = run(&mut e, 960 * 3);
    let r = rises0(&o, out("out_trigger"));
    assert_eq!(r, vec![0, 960, 1920]);
    let high = o
        .iter()
        .take(960)
        .filter(|s| s[out("out_trigger")] == 5.0)
        .count();
    assert!((47..=49).contains(&high), "{high} samples");
    assert!(e.eg_volts().1 > 0.0);
    // EG off: steps do not trigger; TRIGGER is a gate held while pressed.
    e.set("eg", 0.0);
    let o = run(&mut e, 48_000);
    assert!(rises(&o, out("out_trigger")).is_empty());
    assert!(e.eg_volts().1 < 0.01, "decayed");
    e.set("trigger", 1.0);
    let o = run(&mut e, 48_000);
    assert_eq!(rises0(&o, out("out_trigger")), vec![0]);
    assert!(
        (e.eg_volts().1 - 8.0).abs() < 0.05,
        "held at the peak: {:?}",
        e.eg_volts()
    );
    e.set("trigger", 0.0);
    let _ = run(&mut e, 48_000);
    assert!(e.eg_volts().1 < 0.01);
    // The TRIGGER input does the same.
    e.set_jack_external(inp("in_trigger"), Some(5.0));
    let _ = run(&mut e, 24_000);
    assert!((e.eg_volts().1 - 8.0).abs() < 0.05);
    e.set_jack_external(inp("in_trigger"), Some(0.0));
    let _ = run(&mut e, 48_000);
    // Held: both EGs at the peak; TRIGGER ignored (1.1.0).
    e.set("eg", 2.0);
    let _ = run(&mut e, 24_000);
    assert!((e.eg_volts().0 - 8.0).abs() < 0.05 && (e.eg_volts().1 - 8.0).abs() < 0.05);
    e.set("trigger", 1.0);
    let o = run(&mut e, 2000);
    e.set("trigger", 0.0);
    assert!(rises(&o, out("out_trigger")).is_empty());
    // EG on: TRIGGER restarts both EGs.
    e.set("play", 0.0);
    e.set("eg", 1.0);
    let _ = run(&mut e, 48_000 * 3);
    e.set("trigger", 1.0);
    let o = run(&mut e, 480);
    e.set("trigger", 0.0);
    assert_eq!(rises0(&o, out("out_trigger")), vec![0]);
    assert!(e.eg_volts().1 > 1.0);
}

#[test]
fn the_play_input_follows_its_gate_and_the_button_still_works() {
    // [CM p.33]: rising edge = PLAY begins, falling edge = PLAY stops.
    let mut e = engine();
    e.set("tempo", 10.0);
    let play = inp("in_play");
    let idx = <Engine as Instrument>::index_of("play").unwrap();
    e.set_jack_external(play, Some(5.0));
    let o = run(&mut e, 2000);
    assert!(e.transport().playing() && Instrument::get(&e, idx) == 1.0);
    assert!(!rises0(&o, out("out_clock")).is_empty());
    e.set_jack_external(play, Some(0.0));
    let o = run(&mut e, 2000);
    assert!(!e.transport().playing() && Instrument::get(&e, idx) == 0.0);
    assert!(rises(&o, out("out_clock")).is_empty());
    // The button between edges: pressing PLAY while the gate is high stops.
    e.set_jack_external(play, Some(5.0));
    let _ = run(&mut e, 100);
    e.set("play", 0.0);
    let _ = run(&mut e, 2000);
    assert!(!e.transport().playing(), "the button overrides a high gate");
    e.set("play", 1.0);
    let _ = run(&mut e, 100);
    assert!(e.transport().playing());
}

#[test]
fn the_reset_input_rewinds_on_a_trigger_and_holds_while_high() {
    let mut e = engine();
    e.set("tempo", 10.0);
    e.set("rhythm1_seq1", 1.0);
    e.set("eg", 1.0);
    e.set("play", 1.0);
    let rst = inp("in_reset");
    let _ = run(&mut e, 960 * 2 + 10);
    assert_eq!(e.transport().step(0), 2);
    // A trigger: rewind, the next pulse plays step 1.
    e.set_jack_external(rst, Some(5.0));
    let _ = run(&mut e, 48);
    e.set_jack_external(rst, Some(0.0));
    assert_eq!(e.transport().step(0), 0);
    let _ = run(&mut e, 960);
    assert_eq!(e.transport().step(0), 0);
    let _ = run(&mut e, 960);
    assert_eq!(e.transport().step(0), 1);
    // A gate: hold on step 1 with the EGs triggering; NEXT moves on.
    e.set_jack_external(rst, Some(5.0));
    let o = run(&mut e, 960 * 4);
    assert_eq!(e.transport().step(0), 0);
    assert_eq!(rises(&o, out("out_trigger")).len(), 4);
    e.set("next", 1.0);
    e.set("next", 0.0);
    let _ = run(&mut e, 960 * 2);
    assert_eq!(e.transport().step(0), 1);
    e.set_jack_external(rst, Some(0.0));
    let _ = run(&mut e, 960);
    assert_eq!(
        e.transport().step(0),
        2,
        "after the release the next pulse moves on"
    );
}

#[test]
fn one_pulse_on_both_sequencers_triggers_the_egs_once() {
    let mut e = engine();
    e.set("tempo", 10.0);
    e.set("rhythm1_seq1", 1.0);
    e.set("rhythm1_seq2", 1.0);
    e.set("eg", 1.0);
    e.set("play", 1.0);
    let o = run(&mut e, 960 * 4);
    assert_eq!(rises0(&o, out("out_trigger")), vec![0, 960, 1920, 2880]);
}

#[test]
fn a_sequencer_assigned_after_play_starts_on_step_1() {
    let mut e = engine();
    e.set("tempo", 10.0);
    e.set("rhythm1_seq1", 1.0);
    e.set("play", 1.0);
    let _ = run(&mut e, 960 * 2 + 10);
    e.set("rhythm1_seq2", 1.0);
    let o = run(&mut e, 960);
    assert_eq!(rises(&o, out("out_seq2_clk")).len(), 1);
    assert_eq!(e.transport().step(1), 0, "its first advance plays step 1");
}

#[test]
fn midi_start_waits_for_its_first_tick_even_with_a_clock_patched() {
    let mut e = engine();
    e.set("rhythm1_seq1", 1.0);
    let clk = inp("in_clock");
    e.set_jack_external(clk, Some(0.0));
    let _ = run(&mut e, 10);
    e.midi_realtime(0xFA);
    // An edge at the CLOCK input before the first tick does not take the downbeat.
    e.set_jack_external(clk, Some(5.0));
    let _ = run(&mut e, 100);
    e.set_jack_external(clk, Some(0.0));
    let _ = run(&mut e, 100);
    assert_eq!(e.transport().step(0), 0);
    e.midi_realtime(0xF8);
    let o = run(&mut e, 10);
    assert_eq!(rises0(&o, out("out_seq1_clk")), vec![0]);
    assert_eq!(e.transport().step(0), 0, "the downbeat plays step 1");
}

/// C4.1c: a plug with nothing at the other end (a dummy plug, 0 V) in CLOCK breaks the
/// TEMPO normal: the clock stops; unplugged, TEMPO clocks again.
#[test]
fn a_dummy_plug_in_clock_stops_the_internal_clock() {
    let mut e = engine();
    e.set("tempo", 10.0); // 50 Hz
    e.set("play", 1.0);
    let o = run(&mut e, 4800);
    assert!(rises(&o, out("out_clock")).len() >= 4, "TEMPO clocks");
    let dummy = <Engine as Instrument>::JACKS_OUT.len();
    Instrument::set_cable(&mut e, inp("in_clock"), Some(dummy));
    let _ = run(&mut e, 480);
    let o = run(&mut e, 9600);
    assert!(
        rises(&o, out("out_clock")).is_empty(),
        "a 0 V plug: no clock"
    );
    Instrument::set_cable(&mut e, inp("in_clock"), None);
    let o = run(&mut e, 4800);
    assert!(
        rises(&o, out("out_clock")).len() >= 4,
        "unplugged: TEMPO again"
    );
}
