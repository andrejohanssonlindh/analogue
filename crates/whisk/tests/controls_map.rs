//! Every value law in `whisk::map` matches spec/whisk/controls.json (the single source of
//! truth), and the jack order is the JSON's.

use whisk::map::LAWS;

const JSON: &str = include_str!("../../../spec/whisk/controls.json");

#[test]
fn laws_match_controls_json() {
    let n = kit::law::check_laws(LAWS, JSON).unwrap();
    assert_eq!(n, 32, "every knob but ORDER");
}

#[test]
fn jack_order_matches_controls_json() {
    let data: serde_json::Value = serde_json::from_str(JSON).unwrap();
    let ids = |dir: &str| -> Vec<String> {
        data["jacks"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|j| j["direction"] == dir)
            .map(|j| j["id"].as_str().unwrap().to_string())
            .collect()
    };
    assert_eq!(ids("in"), whisk::jacks::INPUT_IDS);
    assert_eq!(ids("out"), whisk::jacks::OUTPUT_IDS);
}

#[test]
fn noise_tone_ends_and_noon() {
    use whisk::map::tilt_db_per_oct;
    assert_eq!(tilt_db_per_oct(-1.0), -6.0);
    assert_eq!(tilt_db_per_oct(0.0), 0.0);
    assert_eq!(tilt_db_per_oct(1.0), 3.0);
}
