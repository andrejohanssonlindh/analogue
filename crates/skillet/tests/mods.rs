//! S2.5: modulation routing, glide and accent against D-083 rows 4, 5, 14, 19, 20.
use skillet::mods::{Accent, Glide, glide_s, vcf_mod, vco_mod};

const RATE: f32 = 96_000.0;

#[test]
fn amounts_and_polarity() {
    // Amount 0: exactly no modulation, whatever the source.
    for src in [-5.0f32, 0.0, 7.5] {
        assert_eq!(vco_mod(src, 0.0, false), (0.0, 0.0));
        assert_eq!(vco_mod(src, 0.0, true), (0.0, 0.0));
        assert_eq!(vcf_mod(src, 0.0, false), 0.0);
    }
    // Full: 1 oct/V to frequency; ±50 % duty per 5 V to PW; squared taper at half.
    assert_eq!(vco_mod(7.5, 10.0, false), (7.5, 0.0));
    assert!((vco_mod(5.0, 10.0, true).1 - 0.5).abs() < 1e-6);
    assert!((vco_mod(4.0, 5.0, false).0 - 1.0).abs() < 1e-6);
    // VCF: linear, polarity − lowers the cutoff by the EG.
    assert_eq!(vcf_mod(7.5, 10.0, false), 7.5);
    assert_eq!(vcf_mod(7.5, 10.0, true), -7.5);
    assert!((vcf_mod(7.5, 5.0, true) + 3.75).abs() < 1e-6);
}

#[test]
fn glide_time_constant_and_off() {
    assert_eq!(glide_s(0.0), None);
    for (knob, want) in [
        (0.01f32, 0.001),
        (10.0, 3.0),
        (5.0, (0.001f32 * 3.0).sqrt()),
    ] {
        let tau = f64::from(glide_s(knob).unwrap());
        let mut g = Glide::new(RATE);
        g.set(knob);
        g.jump(0.0);
        // Time to 63.2 % of a 1 V step is the time constant.
        let mut n = 0u64;
        while g.step(1.0) < 1.0 - (-1.0f32).exp() {
            n += 1;
        }
        let t = (n + 1) as f64 / f64::from(RATE);
        eprintln!("glide {knob}: tau {t:.5} s");
        assert!((t / f64::from(want) - 1.0).abs() < 0.10, "{knob}: {t}");
        assert!((tau / f64::from(want) - 1.0).abs() < 0.02);
    }
    // Off: an exact step.
    let mut g = Glide::new(RATE);
    g.set(0.0);
    g.jump(-1.0);
    assert_eq!(g.step(2.0), 2.0);
}

#[test]
fn accent_raises_cutoff_and_gain_by_the_decided_amount() {
    let mut a = Accent::new(RATE);
    let mut v = 0.0;
    for _ in 0..(RATE as usize / 20) {
        v = a.step(true);
    }
    let (cut, gain) = Accent::amounts(v);
    assert!(
        (cut - 1.0).abs() < 1e-3 && (gain - 1.4).abs() < 1e-3,
        "{cut} {gain}"
    );
    // 2 ms smoothing: 63 % after 2 ms.
    let mut a = Accent::new(RATE);
    let n = (0.002 * RATE) as usize;
    for _ in 0..n - 1 {
        a.step(true);
    }
    assert!((a.step(true) - (1.0 - (-1.0f32).exp())).abs() < 0.01);
    assert_eq!(Accent::amounts(0.0), (0.0, 1.0));
}
