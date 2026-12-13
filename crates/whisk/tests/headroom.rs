//! W2.7: no patch drives the output past full scale (D-116 row 21). The worst case (every
//! mixer channel full, FOLD full with BIAS off centre, RESONANCE full, VOLUME full) in each
//! ORDER, and 500 random patches hit by TRIGGER and notes, at three host rates. The
//! sequencers' hits (W3) reach the same trigger line.
//!
//! W2.8a: the peaks are NaN-safe (`f32::max` would skip a NaN) and taken before the
//! output's bend as well as after it, and the VCW path's level at the VCA jack is bounded:
//! 5 V in the oversampled voice, the decimator's band-limited form of a folded and bent
//! signal above it (D-127).

use dsp::rng::Rng;
use kit::Instrument;
use whisk::engine::VCW_LIMIT_V;
use whisk::params::PATCH_CONTROLS;
use whisk::{Engine, jacks};

/// Peaks over `frames`: the output, the output before its bend, and the VCA jack. A NaN
/// anywhere makes that peak NaN.
#[derive(Clone, Copy, Default)]
struct Peaks {
    out: f32,
    pre: f32,
    jack: f32,
}

impl Peaks {
    fn max(self, o: Peaks) -> Peaks {
        Peaks {
            out: nan_max(self.out, o.out),
            pre: nan_max(self.pre, o.pre),
            jack: nan_max(self.jack, o.jack),
        }
    }
}

fn nan_max(a: f32, b: f32) -> f32 {
    if a.is_nan() || b.is_nan() {
        f32::NAN
    } else {
        a.max(b)
    }
}

fn peak(e: &mut Engine, frames: usize) -> Peaks {
    let mut p = Peaks::default();
    let mut x = [0.0f32; 1];
    for _ in 0..frames {
        e.process(&mut x);
        p = p.max(Peaks {
            out: x[0].abs(),
            pre: e.pre_limit().abs(),
            jack: e.jack_out(jacks::OUT_VCA).abs(),
        });
    }
    p
}

#[test]
fn the_peaks_see_a_nan() {
    let p = Peaks::default().max(Peaks {
        out: f32::NAN,
        pre: 0.0,
        jack: 0.0,
    });
    assert!(p.out.is_nan());
    assert!(p.max(Peaks::default()).out.is_nan());
}

/// Hits from the TRIGGER button every 50 ms and a note between them.
fn hits(e: &mut Engine, fs: f32, seconds: f32) -> Peaks {
    let mut p = Peaks::default();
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
                println!(
                    "{fs} order {order} blend {blend}: worst-case peak {:.3}, before the bend {:.3}, VCA jack {:.2} V",
                    p.out, p.pre, p.jack
                );
                assert!(p.out <= 1.0, "{fs} {order} {blend}: {}", p.out);
                // The output's bend (knee 0.9) is a safety net, not the level: the
                // worst case stays below full scale before it.
                assert!(
                    p.pre < 1.0,
                    "{fs} {order} {blend}: before the bend {}",
                    p.pre
                );
                if blend == 0.0 {
                    // The VCW path alone (D-127): the band-limited folded signal stays
                    // within 1.5 × the stage's 5 V at the jack.
                    assert!(p.jack <= 7.5, "{fs} {order}: VCA jack {} V", p.jack);
                }
                loudest = loudest.max(p.out);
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
    let mut worst = Peaks::default();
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
        assert!(p.out.is_finite() && p.out <= 1.0, "case {case}: {}", p.out);
        assert!(p.pre.is_finite() && p.jack.is_finite(), "case {case}");
        worst = worst.max(p);
    }
    println!(
        "500 random patches: worst peak {:.3}, before the bend {:.3}, VCA jack {:.2} V",
        worst.out, worst.pre, worst.jack
    );
}

#[test]
fn the_vcw_stage_holds_5_v_on_a_clean_sine() {
    // A lone sine through the folder at each FOLD, BIAS centred, the VCW path at the
    // VCA jack: the stage's 5 V plus the decimator's few per cent on a flattened top.
    for fs in [48_000.0f32, 96_000.0] {
        for fold in [0.0, 2.5, 5.0, 7.5, 10.0] {
            let mut e = Engine::new(fs, 3);
            for (id, v) in [
                ("vco_freq", 2.0),
                ("vco_level", 10.0),
                ("fold", fold),
                ("blend", 0.0),
                ("volume", 10.0),
                ("eg2_decay", 10.0),
            ] {
                e.set(id, v);
            }
            e.set("trigger", 1.0);
            let p = peak(&mut e, (fs * 0.3) as usize);
            println!("{fs} FOLD {fold}: VCA jack {:.2} V", p.jack);
            assert!(
                p.jack > 4.0 && p.jack <= VCW_LIMIT_V * 1.03,
                "{fs} {fold}: {} V",
                p.jack
            );
        }
    }
}
