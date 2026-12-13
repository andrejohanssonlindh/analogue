//! S2.7: no patch drives the output past full scale (as Kettle's D-068). The worst case
//! (pulse 2 %, MIX at noise, full resonance, the EG +7.5 oct into the cutoff, accent,
//! VCA ON, VOLUME full) and 500 random patches with notes, at three host rates.

use dsp::rng::Rng;
use kit::Instrument;
use skillet::Engine;
use skillet::engine::{OUT_KNEE, VCF_LIMIT_V};
use skillet::jacks;
use skillet::params::PATCH_CONTROLS;

fn peak(e: &mut Engine, frames: usize) -> f32 {
    peaks(e, frames).0
}

/// The output's peak and the peak before the output limiter (S2.9: the limiter is a
/// guard, not part of the sound: `pre` must stay at or below the knee).
fn peaks(e: &mut Engine, frames: usize) -> (f32, f32) {
    let mut s = [0.0f32; 1];
    let (mut out, mut pre) = (0.0f32, 0.0f32);
    for _ in 0..frames {
        e.process(&mut s);
        out = out.max(s[0].abs());
        pre = pre.max(e.pre_limit().abs());
    }
    (out, pre)
}

#[test]
fn worst_case_patch_stays_below_full_scale() {
    for fs in [44_100.0f32, 48_000.0, 96_000.0] {
        for highpass in [false, true] {
            let mut e = Engine::new(fs, 1);
            for (id, v) in [
                ("vco_pulse", 1.0),
                ("vco_pulse_width", 0.0),
                ("mix", 10.0),
                ("vcf_resonance", 10.0),
                ("vcf_highpass", if highpass { 1.0 } else { 0.0 }),
                ("vcf_cutoff", 3.0),
                ("vcf_mod_eg", 1.0),
                ("vcf_mod_amount", 10.0),
                ("vca_on", 1.0),
                ("volume", 10.0),
                ("eg_attack", 0.0),
                ("eg_decay", 6.0),
            ] {
                e.set(id, v);
            }
            e.set_accent(true);
            e.note_on(36, 127);
            let (p, pre) = peaks(&mut e, fs as usize);
            println!("{fs} hp {highpass}: worst-case peak {p:.3}, before the limiter {pre:.3}");
            assert!(
                pre <= OUT_KNEE,
                "{fs} hp {highpass}: {pre} reaches the limiter"
            );
            // The VCF output stage caps the HP at about 5.5 V (S2.9, D-103): 0.2, not 0.3.
            let loud = if highpass { 0.2 } else { 0.05 };
            assert!(p > loud, "{fs} hp {highpass}: the patch is loud ({p})");
        }
    }
}

#[test]
fn random_patches_stay_below_full_scale() {
    let mut rng = Rng::stream(2026, 13);
    let mut worst = 0.0f32;
    for case in 0..500 {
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
        e.set("volume", 10.0);
        e.set_accent(rng.next_f32() < 0.5);
        let note = 24 + (rng.next_u32() % 72) as u8;
        Instrument::note_on(&mut e, note, 100);
        let (_, p) = peaks(&mut e, (fs * 0.3) as usize);
        Instrument::note_off(&mut e, note);
        let (_, q) = peaks(&mut e, (fs * 0.1) as usize);
        worst = worst.max(p).max(q);
        assert!(
            p <= OUT_KNEE && q <= OUT_KNEE,
            "case {case}: before the limiter {p} {q}"
        );
    }
    println!("500 random patches: worst peak before the limiter {worst:.3}");
}

/// D-091: the HP self-oscillating at full resonance (no accent), once it has settled,
/// stays below the knee at every cutoff: the output scale leaves it linear. The note's
/// onset and the accent may reach into the soft limit (D-068).
#[test]
fn hp_self_oscillation_stays_below_the_knee() {
    let mut worst = 0.0f32;
    for cut in [0.0f32, 2.0, 4.0, 6.0, 8.0, 10.0] {
        let mut e = Engine::new(48_000.0, 1);
        for (id, v) in [
            ("vcf_highpass", 1.0),
            ("vcf_resonance", 10.0),
            ("vcf_cutoff", cut),
            ("vcf_mod_amount", 0.0),
            ("vca_on", 1.0),
            ("volume", 10.0),
        ] {
            e.set(id, v);
        }
        e.note_on(48, 100);
        peak(&mut e, 24_000);
        let p = peak(&mut e, 48_000);
        worst = worst.max(p);
        assert!(p < OUT_KNEE, "cutoff {cut}: {p}");
    }
    println!("HP self-oscillation: worst peak {worst:.3}");
}

/// S2.9: the VCF output is about ±5 V at most [SM p.49]: the input-tapped HP at full
/// resonance (14 V in the ladder) and the LP stay within VCF_LIMIT_V at the VCF jack,
/// while the LP's ordinary levels pass unchanged and the resonant HP stays loud.
#[test]
fn vcf_output_stays_near_the_manuals_5_v() {
    let mut hp_full = 0.0f32;
    for hp in [0.0f32, 1.0] {
        for res in [0.0f32, 10.0] {
            for cut in [0.0f32, 3.0, 6.0, 10.0] {
                let mut e = Engine::new(48_000.0, 1);
                for (id, v) in [
                    ("vcf_highpass", hp),
                    ("vcf_resonance", res),
                    ("vcf_cutoff", cut),
                    ("vcf_mod_amount", 0.0),
                    ("vca_on", 1.0),
                ] {
                    e.set(id, v);
                }
                e.note_on(36, 100);
                let mut s = [0.0f32; 1];
                let mut v = 0.0f32;
                for _ in 0..48_000 {
                    e.process(&mut s);
                    v = v.max(e.outputs()[jacks::OUT_VCF].abs());
                }
                println!("hp {hp} res {res} cutoff {cut}: VCF jack peak {v:.2} V");
                assert!(v <= VCF_LIMIT_V, "hp {hp} res {res} cutoff {cut}: {v} V");
                if hp == 1.0 && res == 10.0 {
                    hp_full = hp_full.max(v);
                }
            }
        }
    }
    assert!(hp_full > 4.5, "the resonant HP stays loud: {hp_full} V");
    // The LP's own levels pass unchanged: the open LP passes the ±5 V saw (with its
    // edge ringing) as before.
    let mut e = Engine::new(48_000.0, 1);
    e.set("vcf_cutoff", 10.0);
    e.set("vcf_mod_amount", 0.0);
    e.note_on(36, 100);
    let mut s = [0.0f32; 1];
    let mut x = Vec::new();
    for _ in 0..24_000 {
        e.process(&mut s);
        x.push(e.outputs()[jacks::OUT_VCF]);
    }
    x.sort_by(f32::total_cmp);
    let hi = x[x.len() * 99 / 100];
    assert!((hi - 4.3).abs() < 0.8, "open LP 99th percentile {hi} V");
}
