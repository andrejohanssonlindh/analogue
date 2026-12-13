//! W3.4: the quantizer and the SEQ CV path (SPEC §2 Quantizer, D-117 rows 29–32, D-130).

use whisk::map;
use whisk::qtz::{self, MODES};

/// Cents of `v` above the mode's root, folded into one octave.
fn folded_cents(mode: usize, v: f32) -> f32 {
    let c = (v - qtz::root_v(mode, 0.0)) * 1200.0;
    c.rem_euclid(1200.0)
}

fn on_scale(mode: usize, v: f32) -> bool {
    let c = folded_cents(mode, v);
    MODES[mode].degrees.iter().any(|&d| {
        let e = (c - d).abs();
        e <= 1.0 || (1200.0 - e).abs() <= 1.0
    })
}

#[test]
fn there_are_sixteen_modes_and_a_unit_ships_in_major() {
    // [WM p.16, p.38].
    assert_eq!(MODES.len(), 16);
    assert_eq!(MODES[qtz::DEFAULT_MODE].name, "Major");
    let names: Vec<&str> = MODES.iter().map(|m| m.name).collect();
    assert_eq!(
        names,
        [
            "Unquantized",
            "Chromatic",
            "Major",
            "Pentatonic",
            "Melodic Minor",
            "Harmonic Minor",
            "Diminished 6th",
            "Whole Tone",
            "Hirajoshi Pentatonic",
            "7 Sus 4",
            "Major 7th",
            "Major 13th",
            "Minor 7th",
            "Minor 11th",
            "Handpan",
            "Quads",
        ]
    );
}

#[test]
fn the_note_sets_follow_the_manual_and_d117() {
    // [WM p.38]; modes 7, 9, 15, 16 per D-117 row 31.
    let semis = |m: usize| -> Vec<i32> {
        MODES[m]
            .degrees
            .iter()
            .map(|&c| (c / 100.0).round() as i32)
            .collect()
    };
    assert_eq!(semis(1), (0..12).collect::<Vec<_>>());
    assert_eq!(semis(2), [0, 2, 4, 5, 7, 9, 11]);
    assert_eq!(semis(6), [0, 2, 4, 5, 7, 8, 9, 11]);
    assert_eq!(semis(7), [0, 2, 4, 6, 8, 10]);
    assert_eq!(semis(8), [0, 2, 3, 7, 8]);
    assert_eq!(semis(9), [0, 5, 7, 10]);
    assert_eq!(semis(10), [0, 4, 7, 11]);
    assert_eq!(semis(11), [0, 2, 4, 7, 9, 11]);
    assert_eq!(semis(12), [0, 3, 7, 10]);
    assert_eq!(semis(13), [0, 2, 3, 5, 7, 10]);
    assert_eq!(semis(14), [0, 2, 3, 5, 7, 8, 10]);
    assert_eq!(semis(15), [0, 3, 6, 9]);
    // Handpan (the manual's mode 15, a generic name) sits over a root a 5th below.
    assert!((qtz::root_v(14, 0.0) + 7.0 / 12.0).abs() < 1e-6);
    assert_eq!(qtz::root_v(2, 0.0), 0.0);
}

#[test]
fn every_quantized_output_is_on_its_scale_and_nearest() {
    for (m, mode) in MODES.iter().enumerate().skip(1) {
        let mut largest_gap = 0.0f32;
        let d = mode.degrees;
        for i in 0..d.len() {
            let next = if i + 1 < d.len() {
                d[i + 1]
            } else {
                d[0] + 1200.0
            };
            largest_gap = largest_gap.max(next - d[i]);
        }
        let mut v = -5.0f32;
        while v <= 5.0 {
            let q = qtz::quantize(m, v, 0.0);
            assert!(on_scale(m, q), "mode {} v {v}: {q} off the scale", m + 1);
            let moved = (q - v).abs() * 1200.0;
            assert!(
                moved <= largest_gap / 2.0 + 1.0,
                "mode {} v {v}: moved {moved} cents",
                m + 1
            );
            v += 0.0037;
        }
    }
}

#[test]
fn a_value_halfway_between_two_notes_goes_to_the_lower() {
    // D-117 row 31: 1 semitone sits halfway between Major's 0 and 2.
    let q = qtz::quantize(2, 1.0 / 12.0, 0.0);
    assert!(q.abs() < 1e-5, "{q}");
}

#[test]
fn unquantized_passes_the_voltage_through() {
    for v in [-4.9f32, -0.123, 0.0, 0.777, 5.0] {
        assert_eq!(qtz::quantize(0, v, 0.0), v);
    }
}

#[test]
fn cv_range_follows_its_law() {
    // D-117 row 30: gain t^1.5. 9 o'clock is knob 2 on a 300° travel (60° from CCW).
    assert_eq!(map::cv_range_gain(0.0), 0.0);
    assert!((map::cv_range_gain(10.0) - 1.0).abs() < 1e-6);
    let span = 10.0 * map::cv_range_gain(2.0); // stored ±5 V
    let want = 10.0 * 0.0894;
    assert!((span / want - 1.0).abs() < 0.10, "span {span} V");
    assert!((span - 0.894).abs() < 0.01);
    // Monotonic.
    let mut last = -1.0;
    for i in 0..=100 {
        let g = map::cv_range_gain(i as f32 / 10.0);
        assert!(g >= last);
        last = g;
    }
}

#[test]
fn the_cv_path_ranges_then_quantizes() {
    // [WM p.11, p.36]: CV RANGE attenuates before the quantizer.
    let v = qtz::seq_cv(4.0, 10.0, 0, 0.0);
    assert_eq!(v, 4.0);
    let v = qtz::seq_cv(4.0, 2.0, 0, 0.0);
    assert!((v - 4.0 * map::cv_range_gain(2.0)).abs() < 1e-6);
    // Ranged to 0.3576 V (4.29 semitones) then Major: 4 semitones.
    let v = qtz::seq_cv(4.0, 2.0, 2, 0.0);
    assert!((v - 4.0 / 12.0).abs() < 1e-5, "{v}");
    // CCW: every value lands on the root.
    assert_eq!(qtz::seq_cv(-3.0, 0.0, 2, 0.0), 0.0);
}

#[test]
fn a_transpose_moves_the_root() {
    // D-117 row 36: the offset adds to the root before quantizing; mode 1 ignores it.
    let t = 7.0 / 12.0;
    let semi = 1.0 / 12.0;
    // Halfway between the moved root and its 2nd: down to the root.
    assert!((qtz::quantize(2, t + semi, 0.0) - t).abs() < 1e-5);
    assert!((qtz::quantize(2, t + semi, t) - t).abs() < 1e-5);
    // 6 semitones above the moved root: down to its 4th (5 semitones).
    assert!((qtz::quantize(2, t + 6.0 * semi, t) - (t + 5.0 * semi)).abs() < 1e-5);
    // Every output is on the scale over the moved root.
    let mut v = -3.0f32;
    while v < 3.0 {
        assert!(on_scale(2, qtz::quantize(2, v, t) - t));
        v += 0.011;
    }
    assert_eq!(qtz::quantize(0, 0.25, t), 0.25);
}

#[test]
fn the_unipolar_map_keeps_the_order() {
    // D-117 row 32: (v + 5 V) / 2.
    assert_eq!(qtz::unipolar(-5.0), 0.0);
    assert_eq!(qtz::unipolar(0.0), 2.5);
    assert_eq!(qtz::unipolar(5.0), 5.0);
    assert!(qtz::unipolar(1.0) > qtz::unipolar(0.9));
}
