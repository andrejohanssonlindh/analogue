//! K2.8: no patch drives the output past full scale (D-068). The verifier's worst case
//! (all sources full, both squares, high-pass, VCF EG +8 octaves, FM full, volume full)
//! and 500 random patches with sequencer hits, at three host rates.

use dsp::rng::Rng;
use kettle::Engine;
use kettle::params::PATCH_CONTROLS;
use kit::Instrument;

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
        let mut e = Engine::new(fs, 1);
        for (id, v) in [
            ("vco1_level", 10.0),
            ("vco2_level", 10.0),
            ("noise_level", 10.0),
            ("vco1_square", 1.0),
            ("vco2_square", 1.0),
            ("vcf_hp", 1.0),
            ("vcf_cutoff", 0.0),
            ("vcf_eg_amount", 10.0),
            ("fm_amount", 10.0),
            ("volume", 10.0),
            ("vca_decay", 6.0),
            ("vcf_decay", 6.0),
        ] {
            e.set(id, v);
        }
        e.set("trigger", 1.0);
        let p = peak(&mut e, fs as usize);
        println!("{fs}: worst-case peak {p:.3}");
        assert!(p <= 1.0, "{fs}: {p}");
        assert!(p > 0.5, "{fs}: the patch is loud ({p})");
    }
}

#[test]
fn random_patches_stay_below_full_scale() {
    let mut rng = Rng::stream(2026, 12);
    let mut worst = 0.0f32;
    for case in 0..500 {
        let fs = [44_100.0f32, 48_000.0, 96_000.0][case % 3];
        let mut e = Engine::new(fs, case as u64);
        let values: Vec<f32> = PATCH_CONTROLS
            .iter()
            .map(|c| {
                // Half the draws at a range end, where the loudest patches are.
                let u = rng.next_f32();
                let u = if rng.next_f32() < 0.5 { u.round() } else { u };
                c.min + u * (c.max - c.min)
            })
            .collect();
        e.load_patch(&values);
        e.set("volume", 10.0);
        e.set("tempo", 7.0);
        e.set("run", 1.0);
        let p = peak(&mut e, (fs * 0.4) as usize);
        worst = worst.max(p);
        assert!(p <= 1.0, "case {case}: {p}");
    }
    println!("500 random patches: worst peak {worst:.3}");
}
