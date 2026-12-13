//! Every law in `skillet::map` matches spec/skillet/controls.json, and the voice modules
//! apply the same laws.
use skillet::{eg, map, mods, modsrc, vco};

#[test]
fn laws_match_controls_json() {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../spec/skillet/controls.json"
    );
    let n = kit::law::check_laws(map::LAWS, &std::fs::read_to_string(path).unwrap()).unwrap();
    assert!(n >= 14, "{n}");
}

#[test]
fn jack_order_matches_controls_json() {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../spec/skillet/controls.json"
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
    assert_eq!(ids("in"), skillet::jacks::INPUT_IDS);
    assert_eq!(ids("out"), skillet::jacks::OUTPUT_IDS);
}

#[test]
fn the_modules_apply_the_json_laws() {
    for k in [0.0f32, 2.5, 5.0, 7.5, 10.0] {
        let close = |a: f32, b: f32| (a / b - 1.0).abs() < 1e-5 || (a - b).abs() < 1e-6;
        assert!(
            close(map::VCO_FREQ_OCT.at(k), vco::frequency_knob_v(k)),
            "freq {k}"
        );
        assert!(close(map::LFO_HZ.at(k), modsrc::lfo_hz(k, 0.0)), "lfo {k}");
        assert!(close(map::ATTACK_S.at(k), eg::attack_s(k)), "attack {k}");
        assert!(close(map::DECAY_S.at(k), eg::decay_s(k)), "decay {k}");
        assert!(close(map::VOLUME.at(k), eg::volume_gain(k)), "volume {k}");
        assert!(
            close(map::VCO_MOD.at(k), mods::vco_mod_depth(k)),
            "vco mod {k}"
        );
        if k > 0.0 {
            assert!(
                close(map::GLIDE_S.at(k), mods::glide_s(k).unwrap()),
                "glide {k}"
            );
        }
    }
}
