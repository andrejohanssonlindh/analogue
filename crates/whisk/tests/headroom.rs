//! W2.7: no patch drives the output past full scale (D-116 row 21). The worst case (every
//! mixer channel full, FOLD full with BIAS off centre, RESONANCE full, VOLUME full) in each
//! ORDER, and 500 random patches hit by TRIGGER and notes, at three host rates. The
//! sequencers' hits (W3) reach the same trigger line.

use dsp::rng::Rng;
use kit::Instrument;
use whisk::Engine;
use whisk::params::PATCH_CONTROLS;

fn peak(e: &mut Engine, frames: usize) -> f32 {
    let mut x = vec![0.0f32; frames];
    for c in x.chunks_mut(128) {
        e.process(c);
    }
    x.iter().fold(0.0f32, |m, v| m.max(v.abs()))
}

/// Hits from the TRIGGER button every 50 ms and a note between them.
fn hits(e: &mut Engine, fs: f32, seconds: f32) -> f32 {
    let mut p = 0.0f32;
    let n = (seconds / 0.05) as usize;
    for i in 0..n {
        if i % 2 == 0 {
            e.set("trigger", 1.0);
        } else {
            Instrument::note_on(e, 48, 127);
        }
        p = p.max(peak(e, (fs * 0.025) as usize));
        e.set("trigger", 0.0);
        p = p.max(peak(e, (fs * 0.025) as usize));
    }
    p
}

#[test]
fn worst_case_patch_stays_below_full_scale() {
    for fs in [44_100.0f32, 48_000.0, 96_000.0] {
        for order in [0.0, 1.0, 2.0] {
            let mut e = Engine::new(fs, 1);
            for (id, v) in [
                ("vco_level", 10.0),
                ("ring_level", 10.0),
                ("mod_vco_level", 10.0),
                ("noise_level", 10.0),
                ("fm_amt", 10.0),
                ("mod_vco_freq", 8.0),
                ("fold", 10.0),
                ("bias", 8.0),
                ("resonance", 10.0),
                ("cutoff", 5.0),
                ("cutoff_eg1_amt", 10.0),
                ("filter_mode", 5.0),
                ("order", order),
                ("volume", 10.0),
                ("eg1_decay", 6.0),
                ("eg2_decay", 8.0),
            ] {
                e.set(id, v);
            }
            let mut loudest = 0.0f32;
            for blend in [0.0, 5.0, 10.0] {
                e.set("blend", blend);
                let p = hits(&mut e, fs, 0.5);
                println!("{fs} order {order} blend {blend}: worst-case peak {p:.3}");
                assert!(p <= 1.0, "{fs} {order} {blend}: {p}");
                loudest = loudest.max(p);
            }
            // The VCA jack's ±5 V is ±0.5 full scale (D-116 row 21, D-127).
            assert!(
                loudest > 0.45,
                "{fs} {order}: the patch is loud ({loudest})"
            );
        }
    }
}

#[test]
fn random_patches_stay_below_full_scale() {
    let mut rng = Rng::stream(2026, 27);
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
        let p = hits(&mut e, fs, 0.2);
        worst = worst.max(p);
        assert!(p.is_finite() && p <= 1.0, "case {case}: {p}");
    }
    println!("500 random patches: worst peak {worst:.3}");
}
