//! C2.4: the pitch path against SPEC §1 (VCO FREQ, quantizer, ceiling, CV inputs) and
//! D-111 rows 1, 5, 9, 10, 31; D-112 row 28 (MIDI transpose).
use colander::pitch::{C4_HZ, CEILING_HZ, Pitch, Quantize, cv_inputs, knob_v, quantize, step_v};

fn cents(a: f32, b: f32) -> f32 {
    1200.0 * (a / b).log2()
}

fn hz(knob: f32, q: Quantize) -> f32 {
    Pitch {
        knob_v: knob_v(knob),
        ..Pitch::default()
    }
    .hz(q)
}

#[test]
fn the_knob_ends_are_c4_and_c8() {
    assert!(cents(hz(0.0, Quantize::Off), C4_HZ).abs() < 1.0);
    assert!(cents(hz(10.0, Quantize::Off), 4186.009).abs() < 1.0);
    // 0.4 octave per panel unit, continuous unquantized.
    assert!(cents(hz(2.5, Quantize::Off), C4_HZ * 2.0).abs() < 1.0);
    assert!(hz(2.51, Quantize::Off) > hz(2.5, Quantize::Off));
}

const ET12: [f32; 12] = [
    0.0, 100.0, 200.0, 300.0, 400.0, 500.0, 600.0, 700.0, 800.0, 900.0, 1000.0, 1100.0,
];
const ET8: [f32; 7] = [0.0, 200.0, 400.0, 500.0, 700.0, 900.0, 1100.0];

fn ratios_cents(r: &[(u32, u32)]) -> Vec<f32> {
    r.iter()
        .map(|(a, b)| 1200.0 * (*a as f32 / *b as f32).log2())
        .collect()
}

#[test]
fn every_quantize_mode_gives_its_scale_over_c4_to_c8() {
    let ji12 = ratios_cents(&[
        (1, 1),
        (16, 15),
        (9, 8),
        (6, 5),
        (5, 4),
        (4, 3),
        (45, 32),
        (3, 2),
        (8, 5),
        (5, 3),
        (9, 5),
        (15, 8),
    ]);
    let ji8 = ratios_cents(&[(1, 1), (9, 8), (5, 4), (4, 3), (3, 2), (5, 3), (15, 8)]);
    for (q, scale) in [
        (Quantize::Et12, ET12.to_vec()),
        (Quantize::Et8, ET8.to_vec()),
        (Quantize::Ji12, ji12),
        (Quantize::Ji8, ji8),
    ] {
        let mut seen = std::collections::BTreeSet::new();
        for k in 0..=4000 {
            let f = hz(k as f32 / 400.0, q);
            let c = cents(f, C4_HZ);
            let within = c.rem_euclid(1200.0);
            let near = scale
                .iter()
                .chain(std::iter::once(&1200.0))
                .map(|d| (within - d).abs())
                .fold(f32::MAX, f32::min);
            assert!(near < 1.0, "{q:?} knob {}: {c} cents", k as f32 / 400.0);
            seen.insert((c / 10.0).round() as i32);
        }
        // Four octaves of the scale's degrees, plus C8.
        assert_eq!(seen.len(), 4 * scale.len() + 1, "{q:?}");
    }
    // Off passes through.
    assert_eq!(quantize(Quantize::Off, 0.1234), 0.1234);
}

#[test]
fn step_spans_follow_seq_oct() {
    for (oct, span) in [(0.0, 5.0), (1.0, 2.0), (2.0, 1.0)] {
        assert_eq!(step_v(1.0, oct), span);
        assert_eq!(step_v(-1.0, oct), -span);
        assert_eq!(step_v(0.0, oct), 0.0);
        let p = Pitch {
            step_v: step_v(1.0, oct),
            ..Pitch::default()
        };
        assert!(cents(p.hz(Quantize::Off), C4_HZ * 2f32.powf(span)).abs() < 1.0);
    }
}

#[test]
fn transpose_and_fine_tune_and_what_is_quantized() {
    // Transpose sums before the quantizer, fine tune after it (±50 cents).
    let p = Pitch {
        knob_v: 0.02,
        transpose_v: 7.0 / 12.0,
        fine_cents: 30.0,
        ..Pitch::default()
    };
    assert!((cents(p.hz(Quantize::Et12), C4_HZ) - 730.0).abs() < 0.1);
    // The CV input is not quantized.
    let p = Pitch {
        cv_v: 0.04,
        ..Pitch::default()
    };
    assert!((cents(p.hz(Quantize::Et12), C4_HZ) - 48.0).abs() < 0.1);
}

#[test]
fn the_internal_path_stops_at_10k_and_the_cv_input_passes_it() {
    let p = Pitch {
        knob_v: knob_v(10.0),
        step_v: 5.0,
        ..Pitch::default()
    };
    assert_eq!(p.hz(Quantize::Off), CEILING_HZ);
    let p = Pitch {
        knob_v: knob_v(10.0),
        transpose_v: 2.0,
        ..Pitch::default()
    };
    assert_eq!(p.hz(Quantize::Et12), CEILING_HZ);
    // C8 + 1 V at the jack: C9, above the ceiling.
    let p = Pitch {
        knob_v: knob_v(10.0),
        cv_v: 1.0,
        ..Pitch::default()
    };
    assert!(cents(p.hz(Quantize::Off), 8372.018).abs() < 1.0);
    // At the ceiling the jack still adds.
    let p = Pitch {
        knob_v: knob_v(10.0),
        step_v: 5.0,
        cv_v: 0.5,
        ..Pitch::default()
    };
    assert!(cents(p.hz(Quantize::Off), CEILING_HZ * 2f32.sqrt()).abs() < 1.0);
}

#[test]
fn the_vco1_input_is_normalled_to_vco2() {
    assert_eq!(cv_inputs(None, None), [0.0, 0.0]);
    assert_eq!(cv_inputs(Some(1.5), None), [1.5, 1.5]);
    assert_eq!(cv_inputs(Some(1.5), Some(-2.0)), [1.5, -2.0]);
    assert_eq!(cv_inputs(None, Some(-2.0)), [0.0, -2.0]);
    // ±5 V range of the jacks (SPEC §3): clamped.
    assert_eq!(cv_inputs(Some(9.0), Some(-9.0)), [5.0, -5.0]);
}
