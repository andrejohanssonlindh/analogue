//! C3.5: MIDI per SPEC §4 (D-112 rows 26–29, D-119): notes stopped and running, the CC
//! table, START/STOP/CONTINUE with the transport setting, a 24-ppqn clock.

use colander::Engine;
use colander::engine::cc_freq_v;
use colander::jacks::OUTPUT_IDS;
use kit::Instrument;

const FS: f32 = 48_000.0;
const C4: f32 = 261.625_58;

fn engine() -> Engine {
    let mut e = Engine::new(FS, 5);
    for k in 1..=4 {
        e.set(&format!("rhythm{k}_seq1"), 0.0);
        e.set(&format!("rhythm{k}_seq2"), 0.0);
    }
    e.set("vco1_freq", 0.0);
    e.set("vco2_freq", 0.0);
    run(&mut e, 2400);
    e
}

fn run(e: &mut Engine, n: usize) {
    let mut x = vec![0.0f32; n];
    e.process(&mut x);
}

fn cents(a: f32, b: f32) -> f32 {
    1200.0 * (a / b).log2()
}

fn cc(e: &mut Engine, n: u8, v: u8) {
    Instrument::midi_message(e, 0xB0, n, v);
}

#[test]
fn sub_freq_ccs_use_8_values_per_integer() {
    let mut e = engine();
    for (n, k) in [(103u8, (0, 0)), (104, (0, 1)), (105, (1, 0)), (106, (1, 1))] {
        for (v, div) in [
            (0u8, 16u32),
            (7, 16),
            (8, 15),
            (64, 8),
            (119, 2),
            (120, 1),
            (127, 1),
        ] {
            cc(&mut e, n, v);
            run(&mut e, 64);
            assert_eq!(e.sub_divs()[k.0][k.1], div, "CC {n} = {v}");
        }
    }
}

#[test]
fn vco_frequency_ccs_add_plus_minus_2_5_octaves() {
    assert_eq!(cc_freq_v(8192), 0.0);
    assert_eq!(cc_freq_v(0), -2.5);
    assert_eq!(cc_freq_v(16383), 2.5);
    let mut e = engine();
    e.set("vco1_freq", 5.0); // the centre: the CC sweeps the knob's range
    run(&mut e, 2400);
    let centre = e.vco_hz()[0];
    for (msb, lsb, oct) in [(127u8, 127u8, 2.5f32), (0, 0, -2.5), (64, 0, 0.0)] {
        cc(&mut e, 4, msb);
        cc(&mut e, 36, lsb);
        run(&mut e, 64);
        assert!(
            cents(e.vco_hz()[0], centre * 2f32.powf(oct)).abs() < 0.5,
            "{msb}/{lsb}"
        );
        assert!(cents(e.vco_hz()[1], C4).abs() < 0.5, "VCO 2 stays");
    }
    cc(&mut e, 12, 127);
    cc(&mut e, 44, 127);
    run(&mut e, 64);
    assert!(cents(e.vco_hz()[1], C4 * 2f32.powf(2.5)).abs() < 0.5);
}

#[test]
fn eg_time_ccs_replace_the_knobs() {
    let mut e = engine();
    for (n, id) in [
        (23u8, "vcf_attack"),
        (24, "vcf_decay"),
        (28, "vca_attack"),
        (29, "vca_decay"),
    ] {
        cc(&mut e, n, 127);
        cc(&mut e, n + 32, 127);
        assert_eq!(e.get_value(id), 10.0, "{id}");
        cc(&mut e, n, 64);
        assert!(
            (e.get_value(id) - 10.0 * 8192.0 / 16383.0).abs() < 1e-3,
            "{id}"
        );
        e.set(id, 2.0);
        assert_eq!(e.get_value(id), 2.0, "the knob overrides");
    }
}

#[test]
fn cc_113_sets_the_rhythm_logic_and_cc_91_the_note_priority() {
    let mut e = engine();
    let logic = 2;
    let prio = 3;
    cc(&mut e, 113, 64);
    assert_eq!(Instrument::setting(&e, logic), 1.0);
    cc(&mut e, 113, 63);
    assert_eq!(Instrument::setting(&e, logic), 0.0);
    for (v, p) in [
        (0u8, 1.0),
        (42, 1.0),
        (43, 2.0),
        (85, 2.0),
        (86, 0.0),
        (127, 0.0),
    ] {
        cc(&mut e, 91, v);
        assert_eq!(Instrument::setting(&e, prio), p, "CC 91 = {v}");
    }
    // Low priority: of two held notes the lower sounds.
    cc(&mut e, 91, 0);
    Instrument::note_on(&mut e, 72, 100);
    Instrument::note_on(&mut e, 64, 100);
    Instrument::note_on(&mut e, 67, 100);
    run(&mut e, 2400);
    assert!(cents(e.vco_hz()[0], C4 * 2f32.powf(4.0 / 12.0)).abs() < 0.5);
}

#[test]
fn notes_gate_while_stopped_and_transpose_while_running() {
    let mut e = engine();
    e.set("eg", 0.0);
    Instrument::note_on(&mut e, 67, 100);
    run(&mut e, 2400);
    assert!(e.gate() && e.eg_volts().1 > 1.0);
    assert!(cents(e.vco_hz()[0], C4 * 2f32.powf(7.0 / 12.0)).abs() < 0.5);
    Instrument::note_off(&mut e, 67);
    run(&mut e, 48_000);
    assert!(!e.gate() && e.eg_volts().1 < 0.01);
    // Running: a note moves both VCOs, before the quantizer, and gates nothing.
    e.set("quantize", 1.0);
    e.set("tempo", 10.0);
    e.set("rhythm1_seq1", 1.0);
    e.set("play", 1.0);
    Instrument::note_on(&mut e, 62, 100);
    run(&mut e, 4800);
    assert!(!e.gate() && e.eg_volts().1 < 0.01, "EG off: nothing sounds");
    for hz in e.vco_hz() {
        assert!(cents(hz, C4 * 2f32.powf(2.0 / 12.0)).abs() < 0.5, "{hz}");
    }
    Instrument::note_off(&mut e, 62);
    run(&mut e, 480);
    assert!(
        cents(e.vco_hz()[0], C4 * 2f32.powf(2.0 / 12.0)).abs() < 0.5,
        "held after release"
    );
}

fn clock_rises(e: &mut Engine, ticks: usize, every: usize) -> Vec<usize> {
    let k = OUTPUT_IDS.iter().position(|&j| j == "out_clock").unwrap();
    let mut prev = false;
    let mut v = Vec::new();
    let mut x = [0.0f32; 1];
    for t in 0..ticks * every {
        if t % every == 0 {
            e.midi_realtime(0xF8);
        }
        e.process(&mut x);
        let high = e.jack_out(k) > 2.5;
        if high && !prev {
            v.push(t);
        }
        prev = high;
    }
    v
}

#[test]
fn start_plays_on_the_first_tick_and_every_6th_tick_steps() {
    let mut e = engine();
    e.set("rhythm1_seq1", 1.0);
    e.set("tempo", 0.0);
    // Clock running before START: nothing moves while stopped.
    assert!(clock_rises(&mut e, 24, 200).is_empty());
    e.midi_realtime(0xFA);
    assert_eq!(
        Instrument::get(&e, <Engine as Instrument>::index_of("play").unwrap()),
        1.0
    );
    let r = clock_rises(&mut e, 48, 200);
    assert_eq!(r, (0..8).map(|k| k * 6 * 200).collect::<Vec<_>>());
    assert_eq!(e.transport().step(0), 3, "steps 1, 2, 3, 4, 1, 2, 3, 4");
    // STOP stops in place; CONTINUE plays on; START rewinds.
    e.midi_realtime(0xFC);
    assert!(clock_rises(&mut e, 24, 200).is_empty() && e.transport().step(0) == 3);
    e.midi_realtime(0xFB);
    let r = clock_rises(&mut e, 12, 200);
    assert_eq!(r.len(), 2);
    assert_eq!(e.transport().step(0), 1);
    e.midi_realtime(0xFA);
    let _ = clock_rises(&mut e, 1, 200);
    assert_eq!(e.transport().step(0), 0);
}

#[test]
fn the_transport_setting_off_ignores_start_and_stop() {
    let mut e = engine();
    Instrument::set_settings(&mut e, &[1.0, 0.0, 0.0, 0.0, 0.0]);
    e.midi_realtime(0xFA);
    assert!(!e.transport().playing());
    e.set("play", 1.0);
    e.midi_realtime(0xFC);
    assert!(e.transport().playing());
    // The clock still drives it.
    let r = clock_rises(&mut e, 13, 200);
    assert_eq!(r.len(), 2, "{r:?}");
}

/// C4.2, C4.2a: the engine's MIDI light (the rack's) flashes for 30 ms on MIDI-only
/// input, CCs and real-time bytes; notes do not light it, since computer keys reach the
/// same note path (the page lights its socket from the MIDI input itself, D-125).
#[test]
fn the_midi_light_flashes_on_midi_data() {
    let k = <Engine as Instrument>::INDICATORS
        .iter()
        .position(|&n| n == "midi")
        .expect("a midi indicator");
    let lit = |e: &Engine| Instrument::indicator(e, k) == 1.0;
    let mut e = engine();
    assert!(!lit(&e), "dark at rest");
    Instrument::note_on(&mut e, 60, 100);
    Instrument::note_off(&mut e, 60);
    run(&mut e, 48);
    assert!(!lit(&e), "a note (perhaps a computer key) leaves it dark");
    for poke in [
        |e: &mut Engine| Instrument::midi_message(e, 0xB0, 7, 64),
        |e: &mut Engine| Instrument::midi_realtime(e, 0xF8),
    ] {
        poke(&mut e);
        run(&mut e, 48); // 1 ms
        assert!(lit(&e), "lit after MIDI data");
        run(&mut e, 1920); // 40 ms more
        assert!(!lit(&e), "dark again");
    }
}
