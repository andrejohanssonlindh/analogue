//! S2.7: no patch drives the output past full scale (as Kettle's D-068). The worst case
//! (pulse 2 %, MIX at noise, full resonance, the EG +7.5 oct into the cutoff, accent,
//! VCA ON, VOLUME full) and 500 random patches with notes, at three host rates.

use dsp::rng::Rng;
use kit::Instrument;
use skillet::Engine;
use skillet::engine::OUT_KNEE;
use skillet::params::PATCH_CONTROLS;

fn peak(e: &mut Engine, frames: usize) -> f32 {
    let mut x = vec![0.0f32; frames];
    for c in x.chunks_mut(128) {
        e.process(c);
    }
    x.iter().fold(0.0f32, |m, v| m.max(v.abs()))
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
            let p = peak(&mut e, fs as usize);
            println!("{fs} hp {highpass}: worst-case peak {p:.3}");
            assert!(p <= 1.0, "{fs}: {p}");
            let loud = if highpass { 0.3 } else { 0.05 };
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
        let p = peak(&mut e, (fs * 0.3) as usize);
        Instrument::note_off(&mut e, note);
        let q = peak(&mut e, (fs * 0.1) as usize);
        worst = worst.max(p).max(q);
        assert!(p <= 1.0 && q <= 1.0, "case {case}: {p} {q}");
    }
    println!("500 random patches: worst peak {worst:.3}");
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
