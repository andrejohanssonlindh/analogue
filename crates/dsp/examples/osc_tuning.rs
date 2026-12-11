//! P4.1 tuning report: plays every semitone C0..C8 through dsp::expconv for 10
//! oscillators (5 voices x A/B; converter + core reset time) at slop 0, 1 and 2, with and without TUNE, and prints
//! JSON with the pitch errors in cents (read by tests/python/test_p4_tuning.py).

use dsp::expconv::{BiasTable, C0_HZ, ExpConverter, FIRST_MEASURED_OCTAVE, cents_error, nominal};
use dsp::osc;
use dsp::rng::ToleranceProfile;

const SEED: u64 = 0x5eed_0401;

fn main() {
    let mut rows = Vec::new();
    for (slop_key, slop) in [("slop_0", 0.0f32), ("slop_1", 1.0), ("slop_2", 2.0)] {
        let (mut tuned, mut untuned, mut at_points) = (0.0f64, 0.0f64, 0.0f64);
        for voice in 0..5u32 {
            let profile = ToleranceProfile::generate(SEED, voice);
            for idx in 0..2 {
                let conv = ExpConverter::new(&profile, idx, slop);
                let reset = osc::reset_time(&profile, idx, slop);
                // The full oscillator: converter, then the core's reset time (P4.2).
                let hz = |cv: f32| osc::effective_hz(conv.hz(cv), reset);
                let table = BiasTable::calibrate(hz);
                for s in 0..=96 {
                    let cv = s as f32 / 12.0;
                    let e_t = cents_error(hz(cv + table.bias_v(cv)), cv);
                    let e_u = cents_error(hz(cv), cv);
                    tuned = tuned.max(e_t.abs());
                    untuned = untuned.max(e_u.abs());
                    if s % 12 == 0 && s / 12 >= FIRST_MEASURED_OCTAVE as i32 {
                        at_points = at_points.max(e_t.abs());
                    }
                }
                // C9 is measured by TUNE too.
                let e9 = cents_error(hz(9.0 + table.bias_v(9.0)), 9.0);
                at_points = at_points.max(e9.abs());
            }
        }
        let bulk = ExpConverter::bulk_only(slop * nominal::R_BULK_OHM);
        rows.push(format!(
            "  \"{slop_key}\": {{\"slop\": {slop}, \"tuned_max_abs_cents\": {tuned:.4}, \
             \"untuned_max_abs_cents\": {untuned:.4}, \
             \"tuned_at_measured_points_max_abs_cents\": {at_points:.4}, \
             \"bulk_only_c3_cents\": {:.4}, \"bulk_only_c9_cents\": {:.4}}}",
            cents_error(bulk.hz(3.0), 3.0),
            cents_error(bulk.hz(9.0), 9.0),
        ));
    }
    println!(
        "{{\n  \"range\": \"C0..C8 semitones, 5 voices x 2 oscillators, seed {SEED:#x}\",\n  \"c0_hz\": {C0_HZ},\n{}\n}}",
        rows.join(",\n")
    );
}
