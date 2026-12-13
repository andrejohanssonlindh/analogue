//! W4.1: the patch bay. Every normal of SPEC §3 is reproduced unpatched (patching the
//! normal's own source by cable sounds the same, within the bay's one-sample delay) and
//! broken when patched (a dummy plug reads 0 V), in each ORDER position where the routing
//! depends on it; the CV inputs scale as SPEC §5 says; the outputs stay in their ranges
//! over random patches and cables.

use dsp::rng::Rng;
use kit::Instrument;
use whisk::jacks::*;
use whisk::params::PATCH_CONTROLS;
use whisk::{Engine, Order};

const FS: f32 = 48_000.0;
const DUMMY: usize = OUTPUTS;

fn input(id: &str) -> usize {
    INPUT_IDS.iter().position(|&j| j == id).unwrap()
}

fn output(id: &str) -> usize {
    OUTPUT_IDS.iter().position(|&j| j == id).unwrap()
}

/// A held tone: the VCO's sine into the mixer, FOLD and CUTOFF moved by EG1, both paths'
/// VCAs open on a long EG2.
fn tone(order: Order, extra: &[(&str, f32)]) -> Engine {
    tone_with(order, extra, &[], &[])
}

/// `tone` with cables (input, output) and jack values (input, volts) in place before the
/// settle, so every engine compared runs the same frames.
fn tone_with(
    order: Order,
    extra: &[(&str, f32)],
    cables: &[(usize, usize)],
    ext: &[(usize, f32)],
) -> Engine {
    let mut e = Engine::new(FS, 7);
    for (id, v) in [
        ("vco_level", 5.0),
        ("fold", 2.0),
        ("fold_eg1_amt", 7.0),
        ("cutoff", 5.0),
        ("cutoff_eg1_amt", 7.0),
        ("eg1_decay", 8.0),
        ("eg2_decay", 10.0),
        ("blend", 5.0),
        ("volume", 10.0),
        ("order", order as u8 as f32),
    ] {
        e.set(id, v);
    }
    for (id, v) in extra {
        e.set(id, *v);
    }
    for &(i, o) in cables {
        e.set_cable(i, Some(o));
    }
    for &(i, v) in ext {
        e.set_jack_external(i, Some(v));
    }
    settle(&mut e);
    e
}

/// Lets the knobs' smoothing and the filter settle (after a knob, cable or jack change: a
/// jack's CV acts at once, a knob glides).
fn settle(e: &mut Engine) {
    e.process(&mut vec![0.0f32; 4_800]);
}

/// `frames` output frames after a TRIGGER, and the VCA jack (decimated) per frame.
fn render(e: &mut Engine, frames: usize) -> (Vec<f32>, Vec<f32>) {
    e.set("trigger", 1.0);
    let mut out = vec![0.0f32; frames];
    let mut jack = vec![0.0f32; frames];
    for (o, j) in out.iter_mut().zip(jack.iter_mut()) {
        let mut x = [0.0f32; 1];
        e.process(&mut x);
        *o = x[0];
        *j = e.jack_out(OUT_VCA);
    }
    e.set("trigger", 0.0);
    (out, jack)
}

fn rms(x: &[f32]) -> f32 {
    (x.iter().map(|v| v * v).sum::<f32>() / x.len() as f32).sqrt()
}

/// RMS of a − b over RMS of a.
fn rel_diff(a: &[f32], b: &[f32]) -> f32 {
    let d: Vec<f32> = a.iter().zip(b).map(|(x, y)| x - y).collect();
    rms(&d) / rms(a)
}

const ORDERS: [Order; 3] = [Order::VcwVcf, Order::Parallel, Order::VcfVcw];
const N: usize = 9_600;

/// The same patch with `inp` cabled from `out` (or a dummy plug).
fn with_cable(order: Order, extra: &[(&str, f32)], inp: usize, out: usize) -> Vec<f32> {
    render(&mut tone_with(order, extra, &[(inp, out)], &[]), N).1
}

#[test]
fn eg1_reaches_fold_and_cutoff_through_their_jacks_normals() {
    for order in ORDERS {
        for (jack, amt) in [("in_fold", "fold_eg1_amt"), ("in_cutoff", "cutoff_eg1_amt")] {
            let (_, plain) = render(&mut tone(order, &[]), N);
            let cabled = with_cable(order, &[], input(jack), OUT_EG1);
            let d = rel_diff(&plain, &cabled);
            assert!(d < 0.02, "{order:?} {jack}: EG1 by cable differs by {d}");
            // A dummy plug breaks the normal: the same as no EG1 amount.
            let broken = with_cable(order, &[], input(jack), DUMMY);
            let (_, no_amt) = render(&mut tone(order, &[(amt, 5.0)]), N);
            let d0 = rel_diff(&no_amt, &broken);
            assert!(
                d0 < 1e-4,
                "{order:?} {jack}: the dummy plug is not 'no EG1' ({d0})"
            );
            let moved = rel_diff(&plain, &broken);
            assert!(
                moved > 0.05,
                "{order:?} {jack}: EG1 made no difference ({moved})"
            );
        }
    }
}

#[test]
fn eg2_opens_both_vcas_through_their_jacks_normals() {
    for order in ORDERS {
        for (jack, blend) in [("in_vcw_vca", 0.0), ("in_vcf_vca", 10.0)] {
            let extra = [("blend", blend)];
            let (_, plain) = render(&mut tone(order, &extra), N);
            let cabled = with_cable(order, &extra, input(jack), OUT_EG2);
            let d = rel_diff(&plain, &cabled);
            assert!(d < 0.02, "{order:?} {jack}: EG2 by cable differs by {d}");
            let broken = with_cable(order, &extra, input(jack), DUMMY);
            assert!(
                rms(&plain) > 0.5,
                "{order:?} {jack}: the path is loud ({})",
                rms(&plain)
            );
            assert!(
                rms(&broken) < 1e-3,
                "{order:?} {jack}: 0 V closes the VCA ({})",
                rms(&broken)
            );
        }
    }
}

#[test]
fn the_audio_inputs_follow_order() {
    // FOLD 0 and the filter wide open, so a cable's one-sample delay is the only change.
    let clean = [
        ("fold", 0.0),
        ("fold_eg1_amt", 5.0),
        ("cutoff", 10.0),
        ("cutoff_eg1_amt", 5.0),
    ];
    for order in ORDERS {
        for (jack, blend) in [("in_vcw", 0.0), ("in_vcf", 10.0)] {
            let extra = [clean.as_slice(), &[("blend", blend)]].concat();
            let (_, plain) = render(&mut tone(order, &extra), N);
            let fed_by_mixer = matches!(
                (order, jack),
                (Order::Parallel, _) | (Order::VcwVcf, "in_vcw") | (Order::VcfVcw, "in_vcf")
            );
            if fed_by_mixer {
                let cabled = with_cable(order, &extra, input(jack), output("out_mixer"));
                let d = rel_diff(&plain, &cabled);
                assert!(d < 0.05, "{order:?} {jack}: MIXER by cable differs by {d}");
            }
            // Patched, the path hears its cable only: a dummy plug silences it, here and
            // (in series) the path after it.
            let broken = with_cable(order, &extra, input(jack), DUMMY);
            assert!(rms(&plain) > 0.5, "{order:?} {jack}: {}", rms(&plain));
            assert!(rms(&broken) < 0.01, "{order:?} {jack}: {}", rms(&broken));
        }
        // In series, the second stage's input is the first stage's output: a dummy in the
        // first stage's input silences both paths.
        let (first, second, blend) = match order {
            Order::VcwVcf => ("in_vcw", "in_vcf", 10.0),
            Order::VcfVcw => ("in_vcf", "in_vcw", 0.0),
            Order::Parallel => continue,
        };
        let extra = [clean.as_slice(), &[("blend", blend)]].concat();
        let silent = with_cable(order, &extra, input(first), DUMMY);
        assert!(
            rms(&silent) < 0.01,
            "{order:?}: {second} follows {first} ({})",
            rms(&silent)
        );
        // The other path stays as it was when the second stage's input is patched.
        let other = [clean.as_slice(), &[("blend", 10.0 - blend)]].concat();
        let (_, plain) = render(&mut tone(order, &other), N);
        let cut = with_cable(order, &other, input(second), DUMMY);
        assert!(
            rel_diff(&plain, &cut) < 1e-4,
            "{order:?}: {first}'s path is untouched"
        );
    }
}

#[test]
fn the_ring_modulator_reaches_u_mix_1_and_u_mix_2_sums_at_unity() {
    let mut e = tone(
        Order::Parallel,
        &[
            ("ring_level", 0.0),
            ("mod_vco_freq", 6.0),
            ("umix1_level", 10.0),
        ],
    );
    let mut umix = vec![0.0f32; N];
    let mut mvco = vec![0.0f32; N];
    for (u, m) in umix.iter_mut().zip(mvco.iter_mut()) {
        e.process(&mut [0.0f32; 1]);
        *u = e.jack_out(output("out_umix"));
        *m = e.jack_out(output("out_mvco"));
    }
    assert!(
        rms(&umix) > 0.5,
        "the ring reaches U MIX 1 ({})",
        rms(&umix)
    );
    // A dummy plug breaks it; U MIX 2 from MOD VCO is summed at unity.
    e.set_cable(input("in_umix1"), Some(DUMMY));
    e.set_cable(input("in_umix2"), Some(output("out_mvco")));
    e.process(&mut vec![0.0f32; 2_000]); // the per-frame decimators' tail
    let mut d = 0.0f32;
    for _ in 0..N {
        e.process(&mut [0.0f32; 1]);
        d = d.max((e.jack_out(output("out_umix")) - e.jack_out(output("out_mvco"))).abs());
    }
    // One oversampled sample of the triangle's slope at most.
    assert!(d < 0.05, "U MIX 2 at unity: {d} V");
    // U MIX 1 LVL scales channel 1 linearly (row 18).
    e.set_cable(input("in_umix2"), None);
    e.set_cable(input("in_umix1"), Some(output("out_mvco")));
    e.set("umix1_level", 5.0);
    e.process(&mut vec![0.0f32; 2_000]);
    let mut r = 0.0f32;
    for _ in 0..N {
        e.process(&mut [0.0f32; 1]);
        let m = e.jack_out(output("out_mvco"));
        if m.abs() > 1.0 {
            r = r.max((e.jack_out(output("out_umix")) / m - 0.5).abs());
        }
    }
    assert!(r < 0.02, "U MIX 1 LVL at noon is a half: off by {r}");
}

#[test]
fn the_ring_normal_reaches_u_mix_in_every_order() {
    // W4.3a: the ring → U MIX 1 normal does not depend on ORDER; a dummy plug breaks it.
    for order in ORDERS {
        let extra = [("mod_vco_freq", 6.0), ("umix1_level", 10.0)];
        let level = |cables: &[(usize, usize)]| {
            let mut e = tone_with(order, &extra, cables, &[]);
            let mut u = vec![0.0f32; N];
            for v in u.iter_mut() {
                e.process(&mut [0.0f32; 1]);
                *v = e.jack_out(output("out_umix"));
            }
            rms(&u)
        };
        let (on, off) = (level(&[]), level(&[(input("in_umix1"), DUMMY)]));
        assert!(on > 0.5, "{order:?}: the ring at U MIX ({on})");
        assert!(off < 1e-3, "{order:?}: broken by a dummy plug ({off})");
    }
}

#[test]
fn the_pitch_inputs_add_1_v_per_octave() {
    // VCO 1V/OCT +1 V doubles the VCO (the MIXER jack, its sine alone); M VCO 1V/OCT
    // −1 V halves the MOD VCO (its jack). Rising zero crossings over 2 s.
    for (jack, out, knob, volts, ratio) in [
        ("in_vco_1voct", "out_mixer", "vco_freq", 1.0, 2.0),
        ("in_mvco_1voct", "out_mvco", "mod_vco_freq", -1.0, 0.5),
    ] {
        let hz = |v: f32| {
            let mut e = tone_with(Order::Parallel, &[(knob, 7.0)], &[], &[(input(jack), v)]);
            let mut prev = e.jack_out(output(out));
            let mut ups = 0;
            for _ in 0..96_000 {
                e.process(&mut [0.0f32; 1]);
                let x = e.jack_out(output(out));
                if prev < 0.0 && x >= 0.0 {
                    ups += 1;
                }
                prev = x;
            }
            ups as f32 / 2.0
        };
        let (f0, f1) = (hz(0.0), hz(volts));
        assert!(f0 > 10.0, "{jack}: {f0}");
        assert!(
            (f1 / f0 / ratio - 1.0).abs() < 0.01,
            "{jack}: {f0} → {f1} Hz"
        );
    }
}

#[test]
fn m_vco_sync_holds_the_triangle_while_high() {
    let mut e = tone(Order::Parallel, &[("mod_vco_freq", 6.0)]);
    e.set_jack_external(input("in_mvco_sync"), Some(5.0));
    // The jack's per-frame value is decimated: skip the decimator's tail (W4.3a).
    e.process(&mut [0.0f32; 200]);
    let mut hi = 0.0f32;
    for _ in 0..4_800 {
        e.process(&mut [0.0f32; 1]);
        hi = hi.max(e.jack_out(output("out_mvco")).abs());
    }
    assert!(hi < 1e-3, "held at 0 V while high: {hi}");
    // Below the threshold it runs.
    e.set_jack_external(input("in_mvco_sync"), Some(0.5));
    let mut lo = 0.0f32;
    for _ in 0..4_800 {
        e.process(&mut [0.0f32; 1]);
        lo = lo.max(e.jack_out(output("out_mvco")).abs());
    }
    assert!(lo > 4.0, "runs while low: {lo}");
}

#[test]
fn the_blend_input_adds_full_travel_per_5_v() {
    // BLEND knob at 0 (VCW path), +5 V at the jack: the VCF path only.
    let vcf_only = |e: &mut Engine| render(e, N).1;
    let mut a = tone(Order::Parallel, &[("blend", 10.0)]);
    let mut b = tone_with(
        Order::Parallel,
        &[("blend", 0.0)],
        &[],
        &[(input("in_blend"), 5.0)],
    );
    let (x, y) = (vcf_only(&mut a), vcf_only(&mut b));
    assert!(rel_diff(&x, &y) < 1e-4, "{}", rel_diff(&x, &y));
    // −5 V from the knob's far end: the VCW path only.
    let mut c = tone(Order::Parallel, &[("blend", 0.0)]);
    let mut d = tone_with(
        Order::Parallel,
        &[("blend", 10.0)],
        &[],
        &[(input("in_blend"), -5.0)],
    );
    let (x, y) = (vcf_only(&mut c), vcf_only(&mut d));
    assert!(rel_diff(&x, &y) < 1e-4, "{}", rel_diff(&x, &y));
}

#[test]
fn the_cv_inputs_sum_with_their_knobs() {
    // Through EG1/CV AMT at full: FOLD +3 V = the FOLD knob 3 units up (row 12); CUTOFF
    // +1 V = one octave up, 10/log2(1000) units of the 20 Hz..20 kHz knob (row 13).
    let octave = 10.0 / 1000.0f32.log2();
    for (jack, amt, knob, base, volts, units) in [
        ("in_fold", "fold_eg1_amt", "fold", 2.0, 3.0, 3.0),
        ("in_cutoff", "cutoff_eg1_amt", "cutoff", 4.0, 1.0, octave),
    ] {
        let mut a = tone_with(
            Order::Parallel,
            &[(amt, 10.0), (knob, base)],
            &[],
            &[(input(jack), volts)],
        );
        let (_, x) = render(&mut a, N);
        let mut b = tone_with(
            Order::Parallel,
            &[(amt, 5.0), (knob, base + units)],
            &[],
            &[(input(jack), 0.0)],
        );
        let (_, y) = render(&mut b, N);
        let d = rel_diff(&y, &x);
        assert!(d < 1e-3, "{jack}: {volts} V = {units} knob units ({d})");
        let mut c = tone_with(
            Order::Parallel,
            &[(amt, 5.0), (knob, base)],
            &[],
            &[(input(jack), 0.0)],
        );
        let (_, z) = render(&mut c, N);
        assert!(rel_diff(&z, &x) > 0.05, "{jack}: the CV moves the sound");
    }
}

#[test]
fn outputs_stay_in_their_ranges_over_random_patches_and_cables() {
    // (output, low, high) volts: SPEC §3 ranges, with the measured margins of D-135.
    let bounds: [(&str, f32, f32); OUTPUTS] = [
        ("out_vca", -5.0, 5.0),
        ("out_mvco", -8.0, 8.0),
        ("out_noise", -10.0, 10.0),
        ("out_mixer", -5.0, 5.0),
        ("out_eg1", 0.0, 8.0),
        ("out_eg2", 0.0, 8.0),
        ("out_umix", -5.0, 5.0),
        ("out_seq1_cv", -5.0, 5.0),
        ("out_seq1_trig", 0.0, 5.0),
        ("out_seq2_cv", -5.0, 5.0),
        ("out_seq2_trig", 0.0, 5.0),
        ("out_clock", 0.0, 5.0),
    ];
    let mut rng = Rng::stream(2026, 41);
    // Per frame (`jack_out`, the rack: the audio jacks decimated) and at the voice's rate
    // (`take_jack_range`, what cables hear).
    let mut lo = [f32::INFINITY; OUTPUTS];
    let mut hi = [f32::NEG_INFINITY; OUTPUTS];
    let mut clo = [f32::INFINITY; OUTPUTS];
    let mut chi = [f32::NEG_INFINITY; OUTPUTS];
    for case in 0..300 {
        let fs = [44_100.0f32, 48_000.0, 96_000.0][case % 3];
        let mut e = Engine::new(fs, case as u64);
        let values: Vec<f32> = PATCH_CONTROLS
            .iter()
            .map(|c| {
                let u = rng.next_f32();
                let u = if rng.next_f32() < 0.5 { u.round() } else { u };
                c.min + u * (c.max - c.min)
            })
            .collect();
        e.load_patch(&values);
        for _ in 0..6 {
            let inp = (rng.next_f32() * INPUTS as f32) as usize % INPUTS;
            let out = (rng.next_f32() * (OUTPUTS + 1) as f32) as usize % (OUTPUTS + 1);
            e.set_cable(inp, Some(out));
        }
        for k in 0..16 {
            let row = &mut e.sequencers_mut().rows[k / 8];
            row.set_bit(k % 8, rng.next_f32() < 0.5);
        }
        e.set("run", 1.0);
        e.set("tempo", 8.0);
        e.set("trigger", 1.0);
        for i in 0..(fs * 0.2) as usize {
            if i == 480 {
                e.set("trigger", 0.0);
            }
            e.process(&mut [0.0f32; 1]);
            for k in 0..OUTPUTS {
                let v = e.jack_out(k);
                assert!(v.is_finite(), "case {case}: {} not finite", OUTPUT_IDS[k]);
                lo[k] = lo[k].min(v);
                hi[k] = hi[k].max(v);
            }
        }
        // Every value at the voice's rate, as cables hear them (W4.3a).
        let (l, h) = e.take_jack_range();
        for k in 0..OUTPUTS {
            assert!(
                l[k].is_finite() && h[k].is_finite(),
                "case {case}: {}",
                OUTPUT_IDS[k]
            );
            clo[k] = clo[k].min(l[k]);
            chi[k] = chi[k].max(h[k]);
        }
    }
    for (k, id) in OUTPUT_IDS.iter().enumerate() {
        println!(
            "{id}: cables {:.3} .. {:.3} V, per frame {:.3} .. {:.3} V",
            clo[k], chi[k], lo[k], hi[k]
        );
    }
    for (k, (id, l, h)) in bounds.iter().enumerate() {
        assert_eq!(*id, OUTPUT_IDS[k]);
        assert!(
            clo[k] >= l - 1e-3 && chi[k] <= h + 1e-3,
            "{id}: cables {} .. {} V",
            clo[k],
            chi[k]
        );
        // Per frame the audio jacks are band-limited: their peaks between the voice's
        // samples may rise above the cable view's (D-127, D-135), by at most 1.6 times.
        let (l, h) = if [OUT_MVCO, OUT_NOISE, OUT_MIXER, OUT_UMIX, OUT_VCA].contains(&k) {
            (l * 1.6, h * 1.6)
        } else {
            (*l, *h)
        };
        assert!(
            lo[k] >= l - 1e-3 && hi[k] <= h + 1e-3,
            "{id}: {} .. {} V",
            lo[k],
            hi[k]
        );
    }
}

#[test]
fn the_noise_stays_inside_the_rails_at_its_level() {
    // W4.3b: 2.5 V RMS (row 8), bent from 9 V towards 10 V inside the ±12 V rails
    // (row 44): the level is unchanged within 1 % of the Gaussian source's.
    for (fs, tone, rms_v) in [(48_000.0f32, 0.0f32, 2.6393f32), (96_000.0, 0.0, 2.6584)] {
        let mut e = Engine::new(fs, 3);
        e.set("noise_tone", tone);
        e.process(&mut vec![0.0f32; 4_800]);
        e.take_jack_range();
        let n = (fs * 10.0) as usize;
        let mut s = 0.0f64;
        for _ in 0..n {
            e.process(&mut [0.0f32; 1]);
            let v = e.jack_out(OUT_NOISE);
            s += f64::from(v * v);
        }
        let r = (s / n as f64).sqrt() as f32;
        let (lo, hi) = e.take_jack_range();
        println!(
            "{fs} tone {tone}: RMS {r:.4} V, {:.2} .. {:.2} V",
            lo[OUT_NOISE], hi[OUT_NOISE]
        );
        assert!((r / rms_v - 1.0).abs() < 0.01, "{fs}: RMS {r} V");
        assert!(
            lo[OUT_NOISE] >= -10.0 && hi[OUT_NOISE] <= 10.0,
            "{fs}: {lo:?} {hi:?}"
        );
    }
    for tone in [5.0f32, 10.0] {
        let mut e = Engine::new(48_000.0, 3);
        e.set("noise_tone", tone);
        e.process(&mut vec![0.0f32; 480_000]);
        let (lo, hi) = e.take_jack_range();
        assert!(
            lo[OUT_NOISE] >= -10.0 && hi[OUT_NOISE] <= 10.0,
            "tone {tone}"
        );
    }
}
