//! S2.2: the VCO against SPEC §1.1 and D-083 rows 1–3, 5 (D-089 for the jack-span check).
use dsp::oversample::{Factor, Oversampler};
use skillet::vco::{C4_HZ, Vco, frequency_knob_v, hz};

#[path = "fft.rs"]
mod fft;

const RATE: f32 = 96_000.0; // the voice at 2x of 48 kHz

/// Saw at `f` for `secs`, decimated to 48 kHz.
fn run(f: f32, duty: f32, secs: f32) -> (Vec<f32>, Vec<f32>) {
    let mut v = Vco::new(RATE, 0.0);
    let (mut ds, mut dp) = (Oversampler::new(Factor::X2), Oversampler::new(Factor::X2));
    let n = (secs * 48_000.0) as usize;
    let (mut saw, mut pulse) = (Vec::with_capacity(n), Vec::with_capacity(n));
    let (mut a, mut b) = ([0.0f32; 1], [0.0f32; 1]);
    for _ in 0..n {
        let x = v.step(f, duty);
        let y = v.step(f, duty);
        ds.downsample(&[x.saw, y.saw], &mut a);
        dp.downsample(&[x.pulse, y.pulse], &mut b);
        saw.push(a[0]);
        pulse.push(b[0]);
    }
    (saw, pulse)
}

/// Frequency from the saw's resets (downward crossings of 0), interpolated, Hz.
fn period_hz(x: &[f32]) -> f64 {
    let skip = x.len() / 10;
    let mut c = Vec::new();
    for i in skip + 1..x.len() {
        if x[i - 1] >= 0.0 && x[i] < 0.0 && x[i - 1] - x[i] > 2.0 {
            c.push(i as f64 - 1.0 + f64::from(x[i - 1] / (x[i - 1] - x[i])));
        }
    }
    (c.len() - 1) as f64 * 48_000.0 / (c[c.len() - 1] - c[0])
}

#[test]
fn tracks_one_volt_per_octave_within_5_cents_over_6_octaves() {
    for v in [-3.0f32, -2.0, -1.0, 0.0, 1.0, 2.0, 3.0] {
        let want = f64::from(C4_HZ) * 2f64.powf(f64::from(v));
        let secs = (60.0 / want).max(0.5) as f32;
        let got = period_hz(&run(hz(v, 0.0), 0.5, secs).0);
        let cents = 1200.0 * (got / want).log2();
        eprintln!("{v:+} V: {got:.2} Hz ({cents:+.2} cents)");
        assert!(cents.abs() < 5.0, "{v} V: {cents} cents");
    }
}

#[test]
fn jack_span_frequency_span_and_limits() {
    // ±5 V: 8.18 Hz and 8.37 kHz by 1 V/oct from C4, the manual's "8 Hz-8 kHz" [SM p.49]
    // within 5 % (D-089).
    let (lo, hi) = (hz(-5.0, 0.0), hz(5.0, 0.0));
    assert!(
        (f64::from(lo) / 8.0 - 1.0).abs() < 0.05 && (f64::from(hi) / 8000.0 - 1.0).abs() < 0.05,
        "{lo} {hi}"
    );
    assert!((lo - C4_HZ / 32.0).abs() < 1e-3 && (hi / (C4_HZ * 32.0) - 1.0).abs() < 1e-6);
    // FREQUENCY: ±1.1 oct at the ends, 0 at centre.
    assert_eq!(frequency_knob_v(5.0), 0.0);
    assert!(
        (frequency_knob_v(0.0) + 1.1).abs() < 1e-6 && (frequency_knob_v(10.0) - 1.1).abs() < 1e-6
    );
    // Floor and ceiling (row 2); LIN FM 0 exact, not through zero (row 3).
    assert_eq!(hz(-20.0, 0.0), 1.0);
    assert_eq!(hz(9.0, 0.0), 16_000.0);
    for v in [-2.0f32, 0.0, 1.5] {
        assert_eq!(hz(v, 0.0).to_bits(), hz(v, -0.0).to_bits());
        assert!((hz(v, 5.0) / hz(v, 0.0) - 2.0).abs() < 1e-6);
    }
    assert_eq!(hz(0.0, -5.0), 0.0);
    assert_eq!(hz(0.0, -9.0), 0.0);
}

#[test]
fn outputs_are_plus_minus_5_volts_and_pulse_width_ends_are_silent() {
    let (saw, pulse) = run(220.0, 0.5, 0.5);
    // Levels from the 1st and 99th percentiles: a band-limited edge overshoots briefly.
    let span = |x: &[f32]| {
        let mut v = x[2400..].to_vec();
        v.sort_by(f32::total_cmp);
        (v[v.len() / 100], v[v.len() * 99 / 100])
    };
    for (name, x) in [("saw", &saw), ("pulse", &pulse)] {
        let (lo, hi) = span(x);
        assert!(
            (lo + 5.0).abs() < 0.3 && (hi - 5.0).abs() < 0.3,
            "{name}: {lo}..{hi}"
        );
    }
    // The saw rises (row 2): more rising samples than falling.
    let rising = saw.windows(2).skip(2400).filter(|w| w[1] > w[0]).count();
    assert!(rising > saw.len() * 8 / 10);
    // Duty: the share of high samples follows it; 0 % and 100 % are a fixed level.
    for duty in [0.02f32, 0.5, 0.98] {
        let p = run(110.0, duty, 0.5).1;
        let high = p[2400..].iter().filter(|v| **v > 0.0).count() as f32 / (p.len() - 2400) as f32;
        assert!((high - duty).abs() < 0.01, "duty {duty}: {high}");
    }
    for duty in [0.0f32, 1.0] {
        let p = run(110.0, duty, 0.5).1;
        let tail = &p[4800..];
        let (mn, mx) = tail
            .iter()
            .fold((f32::MAX, f32::MIN), |(a, b), v| (a.min(*v), b.max(*v)));
        assert!(mx - mn < 1e-3, "duty {duty}: swings {mn}..{mx}");
    }
}

#[test]
fn aliasing_of_a_4k_saw_below_minus_60_db() {
    // An exact bin frequency so the harmonics fall on bins; up to 20 kHz (above it the
    // decimator's own transition band).
    let n = 16_384usize;
    let f0 = 1365.0 * 48_000.0 / n as f64; // 3999.0 Hz
    let x = run(f0 as f32, 0.5, (n + 4800) as f32 / 48_000.0).0;
    let db = fft::worst_nonharmonic_db(&x[x.len() - n..], 1365, 20_000.0);
    eprintln!("4 kHz saw: worst non-harmonic {db:.1} dB");
    assert!(db < -60.0, "{db} dB");
}
