//! S4.4: the manual's patch recipes through the engine's patch bay.
//! - LP sine source: RESONANCE and MIX full, a dead cable in EXT. AUDIO, KB → CUTOFF
//!   [SM p.15] (SPEC §1.5 LP, §5 row 10).
//! - PULSE → EXT. AUDIO with SAW selected: MIX blends both waves [SM p.12].
//! - VC MIX as a 0..+5 V source from its normals [SM p.21][SM p.52].
//! - VCF → EXT. AUDIO in HP with RESONANCE 0 [SM p.13]: measured, not met (D-106).
use kit::Instrument;
use skillet::{Engine, jacks};

const FS: f32 = 48_000.0;

fn trace(e: &mut Engine, j: usize, secs: f32) -> Vec<f32> {
    let mut s = [0.0f32; 1];
    (0..(secs * FS) as usize)
        .map(|_| {
            e.process(&mut s);
            e.outputs()[j]
        })
        .collect()
}

fn mean(x: &[f32]) -> f64 {
    x.iter().map(|&v| f64::from(v)).sum::<f64>() / x.len() as f64
}

fn rms(x: &[f32]) -> f64 {
    let m = mean(x);
    (x.iter().map(|&v| (f64::from(v) - m).powi(2)).sum::<f64>() / x.len() as f64).sqrt()
}

/// Frequency from rising crossings of the mean, interpolated, over whole periods.
fn freq(x: &[f32]) -> f64 {
    let m = mean(x);
    let c: Vec<f64> = x
        .windows(2)
        .enumerate()
        .filter(|(_, w)| f64::from(w[0]) < m && f64::from(w[1]) >= m)
        .map(|(i, w)| i as f64 + (m - f64::from(w[0])) / f64::from(w[1] - w[0]))
        .collect();
    assert!(c.len() >= 3, "no oscillation");
    (c.len() - 1) as f64 * f64::from(FS) / (c[c.len() - 1] - c[0])
}

/// Amplitude at `hz` (single-bin DFT over the whole trace).
fn amp(x: &[f32], hz: f64) -> f64 {
    let w = 2.0 * std::f64::consts::PI * hz / f64::from(FS);
    let (mut re, mut im) = (0.0, 0.0);
    for (i, &v) in x.iter().enumerate() {
        re += f64::from(v) * (w * i as f64).cos();
        im += f64::from(v) * (w * i as f64).sin();
    }
    2.0 * (re * re + im * im).sqrt() / x.len() as f64
}

/// The LP sine source: [SM p.15].
fn sine_source(note: u8, cutoff: f32) -> Vec<f32> {
    let mut e = Engine::new(FS, 1);
    e.set("vcf_resonance", 10.0);
    e.set("mix", 10.0);
    e.set("vcf_cutoff", cutoff);
    e.set("vcf_mod_amount", 0.0);
    e.set_cable(
        jacks::IN_EXT_AUDIO,
        Some(<Engine as Instrument>::JACKS_OUT.len()),
    );
    e.set_cable(jacks::IN_VCF_CUTOFF, Some(jacks::OUT_KB));
    e.note_on(note, 100);
    e.settle(0.5);
    trace(&mut e, jacks::OUT_VCF, 0.5)
}

#[test]
fn lp_with_a_dead_cable_and_kb_to_cutoff_is_a_sine_played_from_the_keys() {
    let f: Vec<f64> = [48u8, 60, 72]
        .iter()
        .map(|&n| {
            let x = sine_source(n, 3.0);
            let f = freq(&x);
            let (h1, h2, h3) = (amp(&x, f), amp(&x, 2.0 * f), amp(&x, 3.0 * f));
            println!(
                "note {n}: {f:.2} Hz, rms {:.3} V, H2 {:.1} dB, H3 {:.1} dB",
                rms(&x),
                20.0 * (h2 / h1).log10(),
                20.0 * (h3 / h1).log10()
            );
            assert!(rms(&x) > 0.5, "note {n}: it sounds");
            assert!(
                // Measured H2 -56 dB, H3 -47 dB (D-106); -40 dB shows a regression.
                h2 < 0.01 * h1 && h3 < 0.01 * h1,
                "note {n}: near a sine ({h2} {h3} vs {h1})"
            );
            f
        })
        .collect();
    // KB is 1 V/oct and the cutoff jack 1 oct/V (row 10): octaves of the keys are octaves.
    for w in f.windows(2) {
        assert!(
            (w[1] / w[0] - 2.0).abs() < 0.02,
            "octave ratio {}",
            w[1] / w[0]
        );
    }
    // CUTOFF tunes it: one knob unit up raises the pitch.
    let up = freq(&sine_source(60, 4.0));
    println!("note 60, CUTOFF 4: {up:.2} Hz (3: {:.2} Hz)", f[1]);
    assert!(up > 1.5 * f[1]);
}

#[test]
fn pulse_into_ext_audio_with_saw_selected_blends_both_waves() {
    // The VCF jack (LP open) with MIX at 0 is the saw's path alone and at 10 the pulse's
    // (the same seed, so the same VCO phase); MIX 5 is fitted by least squares on those
    // two, so the filter and the AC coupling, the same in all three, drop out.
    let run = |mix: f32| {
        let mut e = Engine::new(FS, 1);
        e.set("vcf_cutoff", 10.0);
        e.set("vcf_mod_amount", 0.0);
        e.set("vco_pulse", 0.0); // SAW selected
        e.set("mix", mix);
        e.set_cable(jacks::IN_EXT_AUDIO, Some(jacks::OUT_VCO_PULSE));
        e.note_on(48, 100);
        e.settle(0.3);
        trace(&mut e, jacks::OUT_VCF, 0.25)
            .iter()
            .map(|&v| f64::from(v))
            .collect::<Vec<f64>>()
    };
    let (a, b, y) = (run(0.0), run(10.0), run(5.0));
    let c = |p: &[f64], q: &[f64]| {
        let (mp, mq) = (
            p.iter().sum::<f64>() / p.len() as f64,
            q.iter().sum::<f64>() / q.len() as f64,
        );
        p.iter()
            .zip(q)
            .map(|(x, z)| (x - mp) * (z - mq))
            .sum::<f64>()
    };
    let (saa, sbb, sab, say, sby, syy) = (
        c(&a, &a),
        c(&b, &b),
        c(&a, &b),
        c(&a, &y),
        c(&b, &y),
        c(&y, &y),
    );
    let det = saa * sbb - sab * sab;
    let ka = (say * sbb - sby * sab) / det;
    let kb = (sby * saa - say * sab) / det;
    let r2 = (ka * say + kb * sby) / syy;
    println!("MIX 5 = {ka:.3} × saw path + {kb:.3} × pulse path, R² {r2:.4}");
    assert!(r2 > 0.98, "the output is the two waves: R² {r2}");
    assert!(
        (ka - 0.5).abs() < 0.1 && (kb - 0.5).abs() < 0.1,
        "both, about half each"
    );
    // The saw and the pulse really differ (the test is not fitting one wave twice).
    let corr = sab / (saa * sbb).sqrt();
    assert!(corr.abs() < 0.9, "saw and pulse correlation {corr}");
}

#[test]
fn vc_mix_from_its_normals_is_a_0_to_5_v_source() {
    // MIX 1 normalled to 0 V and MIX 2 to +5 V: the VC MIX knob alone sets 0..+5 V.
    let mut prev = -1.0f64;
    for k in [0.0f32, 2.5, 5.0, 7.5, 10.0] {
        let mut e = Engine::new(FS, 1);
        e.set("vc_mix", k);
        e.settle(0.05);
        let v = mean(&trace(&mut e, jacks::OUT_VC_MIX, 0.01));
        println!("VC MIX {k}: {v:.3} V");
        assert!(v > prev - 1e-6 && (-0.05..=5.05).contains(&v));
        prev = v;
    }
    assert!(prev > 4.95, "full: +5 V");
    // As a source it moves a destination: VC MIX → CUTOFF raises the LP's level of a
    // bright saw.
    let level = |vc: f32| {
        let mut e = Engine::new(FS, 1);
        e.set("vcf_cutoff", 3.0);
        e.set("vcf_mod_amount", 0.0);
        e.set("vc_mix", vc);
        e.set_cable(jacks::IN_VCF_CUTOFF, Some(jacks::OUT_VC_MIX));
        e.note_on(48, 100);
        e.settle(0.2);
        rms(&trace(&mut e, jacks::OUT_VCF, 0.2))
    };
    assert!(level(10.0) > 1.5 * level(0.0));
}

#[test]
fn hp_feedback_through_ext_audio_is_measured_and_stays_bounded() {
    // [SM p.13]: VCF → EXT. AUDIO in HP, RESONANCE 0: MIX "becomes the resonance control
    // ... even increasing to self-oscillation". The model's HP is the 24 dB/oct binomial
    // HP (|HP| ≤ 1, phase 0 only far above the cutoff), so through a unity EXT. AUDIO
    // path the loop gain never exceeds 1: no resonance, no self-oscillation (D-106,
    // SPEC §5 row 46, task S4.4a). Recorded here, with the one-sample cable delay's
    // effect: 44.1 vs 96 kHz.
    for fs in [44_100.0f32, 96_000.0] {
        for mix in [0.0f32, 5.0, 9.0, 10.0] {
            let mut e = Engine::new(fs, 1);
            e.set("vcf_highpass", 1.0);
            e.set("vcf_resonance", 0.0);
            e.set("vcf_cutoff", 4.0);
            e.set("vcf_mod_amount", 0.0);
            e.set_cable(jacks::IN_EXT_AUDIO, Some(jacks::OUT_VCF));
            e.set("mix", mix);
            e.note_on(48, 100);
            let mut s = [0.0f32; 1];
            let n = (0.5 * fs) as usize;
            let mut x = Vec::with_capacity(n);
            for i in 0..2 * n {
                e.process(&mut s);
                if i >= n {
                    x.push(e.outputs()[jacks::OUT_VCF]);
                }
            }
            let r = rms(&x);
            println!("fs {fs} MIX {mix}: VCF rms {r:.4} V");
            assert!(r.is_finite() && r < 6.0);
            if mix == 10.0 {
                assert!(r < 0.01, "no self-oscillation in the model (D-106): {r}");
            }
        }
    }
}
