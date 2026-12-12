//! K3.2: a scripted 24-ppqn MIDI clock gives steps on the expected ticks for every SCALE
//! position; START, STOP and CONTINUE act as D-066 says.

use kettle::jacks::OUT_TRIGGER;
use kettle::{Engine, SCALE_TICKS};
use kit::Instrument;

const CLOCK: u8 = 0xF8;
const START: u8 = 0xFA;
const CONTINUE: u8 = 0xFB;
const STOP: u8 = 0xFC;
/// Samples between ticks: 120 BPM at 48 kHz is 1000 samples per tick.
const TICK: usize = 1000;

fn midi_engine(scale: f32) -> Engine {
    let mut e = Engine::new(48_000.0, 1);
    Instrument::set_settings(&mut e, &[0.0, 1.0]);
    e.set("clock_scale", scale);
    e.set("tempo", 10.0); // the internal clock would run at 700 steps/s
    e
}

/// Sends one tick and runs a tick's worth of samples; true if the sequencer sent a
/// trigger right after it.
fn tick(e: &mut Engine) -> bool {
    e.midi_realtime(CLOCK);
    let mut buf = [0.0f32; 1];
    e.process(&mut buf);
    let fired = e.outputs()[OUT_TRIGGER] > 0.0;
    let mut rest = [0.0f32; TICK - 1];
    e.process(&mut rest);
    fired
}

#[test]
fn steps_land_on_the_expected_ticks_for_every_scale() {
    for (k, &div) in SCALE_TICKS.iter().enumerate() {
        let mut e = midi_engine(k as f32);
        e.midi_realtime(START);
        for n in 0..(div as usize * 20) {
            let fired = tick(&mut e);
            let on_step = n % div as usize == 0;
            assert_eq!(fired, on_step, "scale {k} ({div} ticks): tick {n}");
            assert_eq!(
                e.current_step(),
                (n / div as usize) % 8,
                "scale {k}: tick {n}"
            );
        }
    }
}

#[test]
fn stop_holds_the_step_and_continue_resumes_it() {
    let mut e = midi_engine(3.0); // 1/16: 6 ticks
    e.midi_realtime(START);
    for _ in 0..13 {
        tick(&mut e);
    }
    assert_eq!(e.current_step(), 2);
    e.midi_realtime(STOP);
    for _ in 0..30 {
        assert!(!tick(&mut e), "ticks while stopped do nothing");
    }
    assert_eq!(e.current_step(), 2);
    e.midi_realtime(CONTINUE);
    let fired: Vec<bool> = (0..6).map(|_| tick(&mut e)).collect();
    // Ticks 0-12 before the stop: tick 12 played step 3, so the 6th tick after the
    // CONTINUE plays step 4; the count carries over the stop.
    assert_eq!(fired, [false, false, false, false, false, true]);
    assert_eq!(e.current_step(), 3);
    e.midi_realtime(START);
    assert_eq!(e.current_step(), 0, "START goes back to step 1");
    assert!(tick(&mut e), "and plays it on the first tick");
}

#[test]
fn internal_clock_ignores_midi_and_midi_clock_ignores_tempo() {
    let mut e = Engine::new(48_000.0, 1);
    e.set("tempo", 0.0); // 0.7 steps/s: no internal step within the test
    e.midi_realtime(START);
    for _ in 0..48 {
        assert!(!tick(&mut e), "clock source internal: MIDI ignored");
    }
    assert_eq!(e.current_step(), 0);
    // MIDI clock source with no clock: TEMPO at 700 steps/s does not move it.
    let mut e = midi_engine(3.0);
    e.set("run", 1.0);
    let mut buf = [0.0f32; 4800];
    e.process(&mut buf);
    assert_eq!(e.current_step(), 0);
}

#[test]
fn clock_source_is_a_stepped_setting() {
    let mut e = Engine::new(48_000.0, 1);
    assert_eq!(Engine::SETTINGS, ["midi_channel", "clock_source"]);
    Instrument::set_settings(&mut e, &[3.0, 0.7]);
    assert_eq!(Instrument::setting(&e, 1), 1.0);
    assert_eq!(Engine::setting_range(1), Some((0.0, 1.0)));
    assert_eq!(Engine::setting_step(1), Some(1.0));
}
