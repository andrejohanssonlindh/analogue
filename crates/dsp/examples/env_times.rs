//! P6.1: measured ADSR segment times vs the D-006 knob law, knobs 0..10 in 0.5 steps, at
//! 48 kHz. Prints JSON: per knob the law time and measured attack/decay/release times.
use dsp::env::{Adsr, time_from_knob};

const FS: f32 = 48_000.0;

fn count(e: &mut Adsr, cond: impl Fn(f32) -> bool) -> usize {
    let mut n = 0;
    loop {
        n += 1;
        if cond(e.process()) || n > 60 * FS as usize {
            return n;
        }
    }
}

fn main() {
    let mut rows = Vec::new();
    for i in 0..=20 {
        let k = i as f32 * 0.5;
        let t = time_from_knob(k);
        let mut e = Adsr::new(FS);
        e.set_knobs(k, k, 5.0, k);
        e.gate(true);
        let a = count(&mut e, |l| l >= 1.0) as f32 / FS;
        // Decay: 90 % of the drop from the peak to sustain (0.5): down to 0.55.
        let d = count(&mut e, |l| l <= 0.55) as f32 / FS;
        let mut settle = 0usize;
        while (e.level() - 0.5).abs() > 1e-5 {
            e.process();
            settle += 1;
            assert!(settle < 600 * FS as usize, "knob {k}: decay never settles");
        }
        e.gate(false);
        let r = count(&mut e, |l| l <= 0.05) as f32 / FS;
        rows.push(format!(
            "{{\"knob\": {k}, \"law_s\": {t:e}, \"attack_s\": {a:e}, \"decay_s\": {d:e}, \"release_s\": {r:e}}}"
        ));
    }
    println!("[\n  {}\n]", rows.join(",\n  "));
}
