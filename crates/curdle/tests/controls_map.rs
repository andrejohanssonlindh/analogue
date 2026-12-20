//! Every value law in `curdle::map` matches spec/curdle/controls.json (the single source
//! of truth); the stepped selectors map onto their choices.

use curdle::map::{LAWS, clusters, range_oct};

const JSON: &str = include_str!("../../../spec/curdle/controls.json");

#[test]
fn laws_match_controls_json() {
    let n = kit::law::check_laws(LAWS, JSON).unwrap();
    assert_eq!(n, 22, "every knob but CLUSTERS and RANGE");
}

#[test]
fn stepped_selectors() {
    assert_eq!(clusters(0.0), 1);
    assert_eq!(clusters(3.0), 4);
    assert_eq!(clusters(1.4), 2);
    assert_eq!(range_oct(7.0), 0.0);
    assert_eq!(range_oct(0.0), -7.0);
    assert_eq!(range_oct(9.0), 2.0);
}
