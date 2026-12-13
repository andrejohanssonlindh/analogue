//! C2.8: no patch drives the output past full scale (D-112 row 18). The worst case (all
//! six sources full on squares, the filter open, VCF EG +8 octaves, VOLUME full) and 500
//! random patches with a held note, at three host rates.

use colander::Engine;
use colander::params::PATCH_CONTROLS;
use dsp::rng::Rng;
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
        for id in [
            "vco1_level",
            "vco2_level",
            "vco1_sub1_level",
            "vco1_sub2_level",
            "vco2_sub1_level",
            "vco2_sub2_level",
        ] {
            e.set(id, 10.0);
        }
        for (id, v) in [
            ("vco1_wave", 0.0),
            ("vco2_wave", 0.0),
            ("vco1_sub1_freq", 14.0),
            ("vco2_sub2_freq", 12.0),
            ("resonance", 0.0),
            ("cutoff", 10.0),
            ("vcf_eg_amount", 10.0),
            ("volume", 10.0),
            ("vca_decay", 6.0),
            ("vcf_decay", 6.0),
        ] {
            e.set(id, v);
        }
        Instrument::note_on(&mut e, 48, 127);
        let p = peak(&mut e, fs as usize);
        println!("{fs}: worst-case peak {p:.3}");
        assert!(p <= 1.0, "{fs}: {p}");
        assert!(p > 0.5, "{fs}: the patch is loud ({p})");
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
                // Half the draws at a range end, where the loudest patches are.
                let u = rng.next_f32();
                let u = if rng.next_f32() < 0.5 { u.round() } else { u };
                c.min + u * (c.max - c.min)
            })
            .collect();
        e.load_patch(&values);
        e.set("volume", 10.0);
        Instrument::note_on(&mut e, 36 + (case % 48) as u8, 100);
        let p = peak(&mut e, (fs * 0.4) as usize);
        worst = worst.max(p);
        assert!(p.is_finite() && p <= 1.0, "case {case}: {p}");
    }
    println!("500 random patches: worst peak {worst:.3}");
}
