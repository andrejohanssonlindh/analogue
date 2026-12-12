//! Every value law in `kettle::map` matches spec/kettle/controls.json (the single source
//! of truth): ends, curve and panel range of each control that uses it.

use kettle::map::LAWS;

#[test]
fn laws_match_controls_json() {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../spec/kettle/controls.json"
    );
    let json = std::fs::read_to_string(path).unwrap();
    let n = kit::law::check_laws(LAWS, &json).unwrap();
    assert!(n > 20, "{n} controls checked");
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
