//! C2.3: the oscillator section against SPEC §1 (VCOs, subs, WAVE, PWM, SUB inputs) and
//! D-111 rows 2–4, 6–8.
use colander::osc::{Osc, OscOut, Wave, sub_div};

const RATE: f32 = 192_000.0;

fn run(f: f32, wave: Wave, pwm: Option<f32>, div: [u32; 2], secs: f32) -> Vec<OscOut> {
    let mut o = Osc::new(RATE, 0.0);
    (0..(secs * RATE) as usize)
        .map(|_| o.step(f, wave, pwm, div))
        .collect()
}

/// Rising zero crossings of `x` (sample indices, skipping the first 10 ms).
fn rises(x: &[f32]) -> Vec<usize> {
    (1920..x.len())
        .filter(|&i| x[i - 1] < 0.0 && x[i] >= 0.0)
        .collect()
}

/// The share of high samples in each cycle between rising edges.
fn duties(x: &[f32]) -> Vec<f32> {
    let r = rises(x);
    r.windows(2)
        .map(|w| x[w[0]..w[1]].iter().filter(|v| **v > 0.0).count() as f32 / (w[1] - w[0]) as f32)
        .collect()
}

fn is_square(x: &[f32]) -> bool {
    x[1920..].iter().filter(|v| v.abs() > 4.5).count() > (x.len() - 1920) * 95 / 100
}

fn is_rising_saw(x: &[f32]) -> bool {
    let up = x.windows(2).skip(1920).filter(|w| w[1] > w[0]).count();
    up > (x.len() - 1920) * 9 / 10
}

fn mean_period(x: &[f32]) -> f32 {
    let r = rises(x);
    (r[r.len() - 1] - r[0]) as f32 / (r.len() - 1) as f32
}

#[test]
fn sub_divisor_from_the_knob_and_the_sub_input() {
    // The knob alone: index 15 is /1, 0 is /16.
    assert_eq!(sub_div(15.0, 0.0), 1);
    assert_eq!(sub_div(0.0, 0.0), 16);
    assert_eq!(sub_div(12.0, 0.0), 4);
    // ±5 V from either centre position reaches /1 and /16 (row 7).
    for centre in [7.0, 8.0] {
        assert_eq!(sub_div(centre, 5.0), 1, "{centre} +5 V");
        assert_eq!(sub_div(centre, -5.0), 16, "{centre} -5 V");
    }
    // 1.6 steps per volt, positive = smaller divisor, nearest integer.
    assert_eq!(sub_div(10.0, 1.0), 4); // 11.6 -> 12
    assert_eq!(sub_div(10.0, -1.0), 8); // 8.4 -> 8
    assert_eq!(sub_div(15.0, 3.0), 1);
    let mut last = 17;
    for k in -50..=50 {
        let d = sub_div(7.0, k as f32 * 0.1);
        assert!(d <= last && (1..=16).contains(&d));
        last = d;
    }
}

#[test]
fn square_mode_gives_three_squares_at_50_percent() {
    let out = run(200.0, Wave::Square, None, [3, 5], 0.5);
    for (name, x) in [
        ("vco", out.iter().map(|o| o.vco).collect::<Vec<_>>()),
        ("sub1", out.iter().map(|o| o.sub1).collect()),
        ("sub2", out.iter().map(|o| o.sub2).collect()),
    ] {
        assert!(is_square(&x), "{name}");
        for d in duties(&x) {
            assert!((d - 0.5).abs() < 0.01, "{name}: duty {d}");
        }
    }
}

#[test]
fn saw_mode_gives_three_rising_saws_at_their_divisions() {
    let out = run(200.0, Wave::Saw, None, [3, 5], 0.5);
    let vco: Vec<f32> = out.iter().map(|o| o.vco).collect();
    let s1: Vec<f32> = out.iter().map(|o| o.sub1).collect();
    let s2: Vec<f32> = out.iter().map(|o| o.sub2).collect();
    for (name, x) in [("vco", &vco), ("sub1", &s1), ("sub2", &s2)] {
        assert!(is_rising_saw(x), "{name}");
    }
    let p = RATE / 200.0;
    assert!((mean_period(&vco) / p - 1.0).abs() < 0.01);
    assert!((mean_period(&s1) / (3.0 * p) - 1.0).abs() < 0.01);
    assert!((mean_period(&s2) / (5.0 * p) - 1.0).abs() < 0.01);
}

#[test]
fn pwm_mode_sweeps_the_vco_pulse_with_the_sub1_saw_and_the_subs_are_saws() {
    // /4: the duty of four VCO cycles in a row follows the sub 1 saw's four quarters.
    let out = run(200.0, Wave::Pwm, None, [4, 2], 0.5);
    let vco: Vec<f32> = out.iter().map(|o| o.vco).collect();
    assert!(is_square(&vco));
    let d = duties(&vco);
    let (lo, hi) = d
        .iter()
        .fold((1.0f32, 0.0f32), |(a, b), v| (a.min(*v), b.max(*v)));
    eprintln!("PWM duties {lo:.3}..{hi:.3}");
    assert!(lo < 0.25 && hi > 0.75, "{lo}..{hi}");
    // It repeats every 4 VCO cycles.
    for w in d.windows(5).skip(1) {
        assert!((w[0] - w[4]).abs() < 0.02, "{w:?}");
    }
    assert!(is_rising_saw(
        &out.iter().map(|o| o.sub1).collect::<Vec<_>>()
    ));
    assert!(is_rising_saw(
        &out.iter().map(|o| o.sub2).collect::<Vec<_>>()
    ));
}

#[test]
fn a_patched_pwm_input_breaks_the_normal_and_sets_every_square() {
    // PWM mode with a cable at 0 V: a steady square.
    let out = run(200.0, Wave::Pwm, Some(0.0), [4, 2], 0.5);
    for d in duties(&out.iter().map(|o| o.vco).collect::<Vec<_>>()) {
        assert!((d - 0.5).abs() < 0.01, "{d}");
    }
    // Square mode at +2.5 V: VCO and both subs at 74.5 %.
    let out = run(200.0, Wave::Square, Some(2.5), [3, 2], 0.5);
    for x in [
        out.iter().map(|o| o.vco).collect::<Vec<_>>(),
        out.iter().map(|o| o.sub1).collect(),
        out.iter().map(|o| o.sub2).collect(),
    ] {
        for d in duties(&x) {
            assert!((d - 0.745).abs() < 0.01, "{d}");
        }
    }
    // The PWM input does nothing to the saws.
    let a = run(200.0, Wave::Saw, Some(4.0), [3, 2], 0.1);
    let b = run(200.0, Wave::Saw, None, [3, 2], 0.1);
    assert_eq!(a, b);
}
