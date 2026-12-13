//! S3.10: setup mode as settings [SM p.59–62]. The names in order, the defaults of
//! SPEC §2.5, a round trip of every setting, the PPQN values the manual lists, and the
//! count within the kit's limit.

use kit::Instrument;
use kit::instrument_wasm::MAX_SETTINGS;
use skillet::Engine;

const NAMES: [&str; 13] = [
    "midi_channel",
    "follow_midi_clock",
    "follow_midi_start_stop",
    "tempo_jack_mode",
    "clock_in_ppqn",
    "tempo_jack_unipolar",
    "delay_pattern_change",
    "load_saved_timing",
    "save_mode",
    "assign_source",
    "clock_out_ppqn",
    "clock_out_swing",
    "accent_out_cv_only",
];

/// SPEC §2.5: channel 1, follow clock and start/stop on, Single Clock Advance, 4 PPQN in,
/// ±5 V, delay change and saved timing on, manual save, ASSIGN = sequencer clock (the
/// second of the 16), 4 PPQN out, clock output swing on, accent out CV only off.
const DEFAULTS: [f32; 13] = [1., 1., 1., 1., 4., 0., 1., 1., 0., 1., 4., 1., 0.];

#[test]
fn names_and_defaults_match_the_setup_pages() {
    assert_eq!(Engine::SETTINGS, NAMES);
    assert!(NAMES.len() <= MAX_SETTINGS);
    let e = Engine::new(48_000.0, 1);
    let got: Vec<f32> = (0..NAMES.len()).map(|k| e.setting(k)).collect();
    assert_eq!(got, DEFAULTS);
}

#[test]
fn every_setting_round_trips() {
    let other: [f32; 13] = [16., 0., 0., 3., 48., 1., 0., 0., 2., 15., 24., 0., 1.];
    let mut e = Engine::new(48_000.0, 1);
    e.set_settings(&other);
    let got: Vec<f32> = (0..NAMES.len()).map(|k| e.setting(k)).collect();
    assert_eq!(got, other);
    // Every value inside its range and on its steps round-trips too.
    for k in 0..NAMES.len() {
        let (lo, hi) = Engine::setting_range(k).expect(NAMES[k]);
        assert_eq!(Engine::setting_step(k), Some(1.0), "{}", NAMES[k]);
        let mut x = lo;
        while x <= hi {
            if Engine::setting_ok(k, x) {
                let mut v = DEFAULTS;
                v[k] = x;
                let mut e = Engine::new(48_000.0, 1);
                e.set_settings(&v);
                assert_eq!(e.setting(k), x, "{} = {x}", NAMES[k]);
            }
            x += 1.0;
        }
    }
    // The ASSIGN source follows program changes 71–86 too [SM p.57].
    e.midi_message(0xC0, 72, 0);
    assert_eq!(e.setting(9), 2.0);
}

#[test]
fn ppqn_settings_take_the_manuals_sixteen_values() {
    let ok: Vec<f32> = (1..=48)
        .map(|x| x as f32)
        .filter(|&x| Engine::setting_ok(4, x))
        .collect();
    let mut want: Vec<f32> = (1..=14).map(|x| x as f32).collect();
    want.extend([24.0, 48.0]);
    assert_eq!(ok, want);
    let out: Vec<f32> = (1..=48)
        .map(|x| x as f32)
        .filter(|&x| Engine::setting_ok(10, x))
        .collect();
    assert_eq!(out, want);
    assert!(Engine::setting_ok(9, 7.0) && Engine::setting_ok(0, 0.0));
}
