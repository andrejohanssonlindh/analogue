//! Each pedal's control table matches its spec/pedals/<id>/controls.json (the single
//! source of truth): ids in order, and exactly one footswitch, `bypass`.

use kit::Instrument;

fn check<I: Instrument>(id: &str) {
    let path = format!(
        "{}/../../spec/pedals/{id}/controls.json",
        env!("CARGO_MANIFEST_DIR")
    );
    let data: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    let ids: Vec<&str> = data["controls"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| c["id"].as_str().unwrap())
        .collect();
    let ours: Vec<&str> = (0..I::param_count())
        .map(|i| I::param_id(i).unwrap())
        .collect();
    assert_eq!(ours, ids, "{id}");
    let feet: Vec<&str> = data["controls"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|c| c.get("footswitch").is_some())
        .map(|c| c["id"].as_str().unwrap())
        .collect();
    assert_eq!(feet, ["bypass"], "{id}");
    assert_eq!(I::ID, id);
}

#[test]
fn tables_match_controls_json() {
    check::<pedals::thru::Thru>("thru");
    check::<pedals::sieve::Sieve>("sieve");
    check::<pedals::bitcrush::Bitcrush>("bitcrush");
    check::<pedals::chorus::Chorus>("chorus");
    check::<pedals::reverb::Reverb>("reverb");
    check::<pedals::delay::Delay>("delay");
    check::<pedals::fray::Fray>("fray");
}
