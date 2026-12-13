//! C2.2: dsp::subdiv — divide-by-N (1..16) of a VCO's phase: phase-locked, band-limited
//! saw and pulse, a new N at the reload (D-111 row 6).
use dsp::oversample::{Factor, Oversampler};
use dsp::saw_vco::{SawOut, SawVco, duty};
use dsp::subdiv::SubDiv;

#[path = "fft.rs"]
mod fft;

const RATE: f32 = 192_000.0;

#[test]
fn every_sub_reset_is_a_vco_reset_and_comes_every_n_cycles_for_10_s() {
    for n in 1..=16u32 {
        let mut v = SawVco::new(RATE, 0.0);
        let mut s = SubDiv::new(n);
        let f = 437.3;
        let (mut cycles, mut since, mut subs) = (0u64, 0u32, 0u64);
        for _ in 0..(10.0 * RATE) as usize {
            v.step(f, 0.0);
            s.step(v.phase(), v.last_reset(), 0.5);
            if v.last_reset().is_some() {
                cycles += 1;
                since += 1;
            }
            if let Some(x) = s.last_reset() {
                assert_eq!(
                    Some(x),
                    v.last_reset(),
                    "/{n}: a sub reset off the VCO's reset"
                );
                assert_eq!(since, n, "/{n}: after {since} VCO cycles");
                since = 0;
                subs += 1;
            }
        }
        assert_eq!(
            subs,
            cycles / u64::from(n),
            "/{n}: {subs} sub cycles in {cycles}"
        );
    }
}

#[test]
fn the_sub_phase_is_the_vco_phase_divided() {
    let mut v = SawVco::new(RATE, 0.0);
    let mut s = SubDiv::new(3);
    let mut k = 0u32;
    for _ in 0..100_000 {
        v.step(1234.5, 0.0);
        s.step(v.phase(), v.last_reset(), 0.5);
        if v.last_reset().is_some() {
            k = (k + 1) % 3;
        }
        assert!((s.phase() - (k as f32 + v.phase()) / 3.0).abs() < 1e-5);
    }
}

#[test]
fn a_divisor_change_lands_at_the_sub_cycle_boundary() {
    let mut v = SawVco::new(RATE, 0.0);
    let mut s = SubDiv::new(4);
    let mut since = 0u32;
    let mut gaps = Vec::new();
    for i in 0..400_000 {
        v.step(1000.0, 0.0);
        s.step(v.phase(), v.last_reset(), 0.5);
        if v.last_reset().is_some() {
            since += 1;
            // Mid-cycle: two VCO cycles into the second /4 cycle.
            if gaps.len() == 1 && since == 2 && s.div() == 4 {
                s.set_div(7);
                assert_eq!(s.div(), 4, "the new N waits for the reload");
            }
        }
        if s.last_reset().is_some() {
            gaps.push(since);
            since = 0;
        }
        if gaps.len() == 4 || i == 399_999 {
            break;
        }
    }
    assert_eq!(gaps, vec![4, 4, 7, 7]);
    assert_eq!(s.div(), 7);
    // Out of range divisors are held to 1..16.
    s.set_div(0);
    s.set_div(99);
    for _ in 0..(RATE as usize / 10) {
        v.step(1000.0, 0.0);
        s.step(v.phase(), v.last_reset(), 0.5);
    }
    assert_eq!(s.div(), 16);
}

/// The VCO and its sub at `f`, decimated to 48 kHz.
fn run(f: f32, n: u32, d: f32, secs: f32) -> (Vec<f32>, Vec<f32>) {
    let mut v = SawVco::new(RATE, 0.0);
    let mut s = SubDiv::new(n);
    let (mut ds, mut dp) = (Oversampler::new(Factor::X4), Oversampler::new(Factor::X4));
    let len = (secs * 48_000.0) as usize;
    let (mut saw, mut pulse) = (Vec::with_capacity(len), Vec::with_capacity(len));
    let (mut a, mut b) = ([0.0f32; 1], [0.0f32; 1]);
    let (mut s4, mut p4) = ([0.0f32; 4], [0.0f32; 4]);
    for _ in 0..len {
        for k in 0..4 {
            v.step(f, 0.0);
            let SawOut { saw, pulse } = s.step(v.phase(), v.last_reset(), d);
            s4[k] = saw;
            p4[k] = pulse;
        }
        ds.downsample(&s4, &mut a);
        dp.downsample(&p4, &mut b);
        saw.push(a[0]);
        pulse.push(b[0]);
    }
    (saw, pulse)
}

#[test]
fn outputs_are_plus_minus_5_volts_with_the_given_duty() {
    for n in [1u32, 2, 5, 16] {
        let (saw, pulse) = run(220.0, n, 0.5, 1.0);
        let span = |x: &[f32]| {
            let mut v = x[4800..].to_vec();
            v.sort_by(f32::total_cmp);
            (v[v.len() / 100], v[v.len() * 99 / 100])
        };
        for (name, x) in [("saw", &saw), ("pulse", &pulse)] {
            let (lo, hi) = span(x);
            assert!(
                (lo + 5.0).abs() < 0.3 && (hi - 5.0).abs() < 0.3,
                "/{n} {name}: {lo}..{hi}"
            );
        }
        let rising = saw.windows(2).skip(4800).filter(|w| w[1] > w[0]).count();
        assert!(rising > saw.len() * 8 / 10, "/{n}");
    }
    for pwm in [-5.0f32, 0.0, 3.0] {
        let p = run(440.0, 4, duty(pwm), 1.0).1;
        let high = p[4800..].iter().filter(|v| **v > 0.0).count() as f32 / (p.len() - 4800) as f32;
        assert!((high - duty(pwm)).abs() < 0.005, "{pwm} V: {high}");
    }
}

#[test]
fn aliasing_of_a_4k_divide_by_one_below_minus_60_db() {
    let n = 16_384usize;
    let f0 = 1365.0 * 48_000.0 / n as f64; // 3999.0 Hz, on a bin
    let (saw, pulse) = run(f0 as f32, 1, 0.3, (n + 4800) as f32 / 48_000.0);
    for (name, x) in [("saw", saw), ("pulse", pulse)] {
        let db = fft::worst_nonharmonic_db(&x[x.len() - n..], 1365, 20_000.0);
        eprintln!("/1 {name} at 4 kHz: worst non-harmonic {db:.1} dB");
        assert!(db < -60.0, "{name}: {db} dB");
    }
}
