//! Panel units to physical values: the `value` laws of spec/curdle/controls.json (D-204).
//! A test (tests.rs) checks every law here against the JSON, so the JSON stays the single
//! source of truth.

pub use kit::law::{Law, Shape};

const fn law(id: &'static str, at_min: f32, at_max: f32, exp: bool) -> Law {
    Law::new(id, at_min, at_max, exp, 10.0)
}

pub const SPREAD_CENTS: Law = law("spread", 0.0, 400.0, false).shaped(Shape::Squared);
/// COUPLE and the tide's depth, × the edge.
pub const COUPLE: Law = law("couple", 0.0, 4.0, false);
pub const TIDE_DEPTH: Law = law("tide_depth", 0.0, 2.0, false);
pub const TWIST_DEG: Law = law("twist", 0.0, 88.0, false);
pub const HEAT: Law = law("heat", 0.0, 1.0, false).shaped(Shape::Squared);
pub const INERTIA_S: Law = law("inertia", 0.0, 0.5, false).shaped(Shape::Squared);
pub const SET_S: Law = law("set", 0.0, 8.0, false).shaped(Shape::Squared);
pub const TIDE_HZ: Law = law("tide_rate", 0.02, 20.0, true);
/// 0..1 fractions: START, BOND, GRAIN, WIDTH, LP-BP, KEY TRACK, SUSTAIN.
pub const FRACTION: Law = law("start", 0.0, 1.0, false);
pub const CUTOFF_HZ: Law = law("cutoff", 20.0, 20_000.0, true);
pub const Q: Law = law("reso", 0.5, 12.0, true);
pub const ENV_OCT: Law = law("env_amt", 0.0, 6.0, false);
pub const ATTACK_S: Law = law("attack", 0.001, 10.0, true);
pub const TIME_S: Law = law("decay", 0.005, 20.0, true);
pub const VOLUME: Law = law("volume", 0.0, 1.0, false).shaped(Shape::Audio);

/// Every law with the controls that share it, for the JSON check.
pub const LAWS: &[(Law, &[&str])] = &[
    (SPREAD_CENTS, &["spread"]),
    (COUPLE, &["couple"]),
    (TIDE_DEPTH, &["tide_depth"]),
    (TWIST_DEG, &["twist"]),
    (HEAT, &["heat"]),
    (INERTIA_S, &["inertia"]),
    (SET_S, &["set"]),
    (TIDE_HZ, &["tide_rate"]),
    (
        FRACTION,
        &[
            "start",
            "bond",
            "grain",
            "width",
            "filter_mode",
            "track",
            "sustain",
        ],
    ),
    (CUTOFF_HZ, &["cutoff"]),
    (Q, &["reso"]),
    (ENV_OCT, &["env_amt"]),
    (ATTACK_S, &["attack"]),
    (TIME_S, &["decay", "release"]),
    (VOLUME, &["volume"]),
];

/// CLUSTERS: panel 0..3 → 1..4.
pub fn clusters(k: f32) -> usize {
    (libm::roundf(k).clamp(0.0, 3.0) as usize) + 1
}

/// RANGE: panel 0..9 → −7..+2 octaves.
pub fn range_oct(k: f32) -> f32 {
    libm::roundf(k).clamp(0.0, 9.0) - 7.0
}
