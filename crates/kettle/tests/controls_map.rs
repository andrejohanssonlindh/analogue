//! Every value law in `kettle::map` matches spec/kettle/controls.json (the single source
//! of truth): ends, curve and panel range of each control that uses it.

use kettle::map::LAWS;

#[test]
fn laws_match_controls_json() {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../spec/kettle/controls.json"
    );
    let data: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    let controls = data["controls"].as_array().unwrap();
    let mut checked = 0;
    for (law, ids) in LAWS {
        for id in *ids {
            let c = controls
                .iter()
                .find(|c| c["id"] == *id)
                .unwrap_or_else(|| panic!("{id} missing"));
            let v = &c["value"];
            let close = |a: f64, b: f32| (a - f64::from(b)).abs() <= 1e-6 * a.abs().max(1.0);
            assert!(
                close(v["at_min"].as_f64().unwrap(), law.at_min),
                "{id} at_min"
            );
            assert!(
                close(v["at_max"].as_f64().unwrap(), law.at_max),
                "{id} at_max"
            );
            assert_eq!(v["curve"] == "exp", law.exp, "{id} curve");
            assert_eq!(
                c["panel"]["max"].as_f64().unwrap() as f32,
                law.panel_max,
                "{id} panel max"
            );
            assert_eq!(c["panel"]["min"].as_f64().unwrap(), 0.0, "{id} panel min");
            checked += 1;
        }
    }
    // Every knob with a linear or exp law is covered (stepped selectors are read as positions).
    let knobs = controls
        .iter()
        .filter(|c| c["kind"] == "knob" && c["value"]["curve"] != "stepped")
        .count();
    assert_eq!(checked, knobs);
}

#[test]
fn jack_order_matches_controls_json() {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../spec/kettle/controls.json"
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
    assert_eq!(ids("in"), kettle::jacks::INPUT_IDS);
    assert_eq!(ids("out"), kettle::jacks::OUTPUT_IDS);
}
