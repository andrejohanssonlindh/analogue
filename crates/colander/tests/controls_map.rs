//! Every value law in `colander::map` matches spec/colander/controls.json (the single
//! source of truth): ends, curve and panel range of each control that uses it.

use colander::map::{LAWS, VCO_FREQ_HZ};
use colander::pitch::{C4_HZ, knob_v};

#[test]
fn laws_match_controls_json() {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../spec/colander/controls.json"
    );
    let json = std::fs::read_to_string(path).unwrap();
    let n = kit::law::check_laws(LAWS, &json).unwrap();
    assert!(n > 20, "{n} controls checked");
}

#[test]
fn the_pitch_paths_knob_volts_are_the_freq_law() {
    for k in 0..=20 {
        let k = k as f32 / 2.0;
        let a = C4_HZ * 2f32.powf(knob_v(k));
        let cents = 1200.0 * (a / VCO_FREQ_HZ.at(k)).log2();
        assert!(cents.abs() < 0.1, "{k}: {cents}");
    }
}

#[test]
fn jack_order_matches_controls_json() {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../spec/colander/controls.json"
    );
    let data: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    let ids = |dir: &str| -> Vec<String> {
        data["jacks"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|j| j["direction"] == dir)
            .map(|j| j["id"].as_str().unwrap().to_string())
            .collect()
    };
    assert_eq!(ids("in"), colander::jacks::INPUT_IDS);
    assert_eq!(ids("out"), colander::jacks::OUTPUT_IDS);
}
