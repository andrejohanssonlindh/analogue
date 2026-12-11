//! P4.9 range report: renders the band-limited oscillator at the pitch CVs that
//! `dsp::pitch` gives for the panel extremes of OSC A and OSC B in each switch mode, and
//! measures the frequency from the exact reset times. Prints JSON (read by
//! tests/python/test_p4_osc_b_modes.py).

use dsp::blosc::{BlOsc, VoiceOsc};
use dsp::expconv::ExpConverter;
use dsp::pitch::{OscBMode, osc_a_cv, osc_b_cv};

const FS: f32 = 48_000.0;

/// Frequency from reset times over up to `cycles` cycles (at most `max_s` seconds).
fn measure(f: f32, cycles: usize, max_s: f32) -> f64 {
    let mut o: VoiceOsc = BlOsc::new(FS, 0.5, 2.5);
    let (mut first, mut last, mut count) = (None, 0.0f64, 0usize);
    let n_max = (max_s * FS) as usize;
    for n in 0..n_max {
        o.step(f, 2.5);
        if let Some(x) = o.last_reset() {
            let t = n as f64 + x as f64;
            if first.is_none() {
                first = Some(t);
            } else {
                count += 1;
            }
            last = t;
            if count >= cycles {
                break;
            }
        }
    }
    match first {
        Some(t0) if count > 0 => count as f64 * FS as f64 / (last - t0),
        _ => 0.0,
    }
}

fn main() {
    let conv = ExpConverter::IDEAL;
    // (name, osc, key V, FREQ code, FINE code, keyboard, lo freq)
    let cases: [(&str, char, f32, u8, u8, bool, bool); 14] = [
        ("a_key0_knob0", 'a', 0.0, 0, 0, true, false),
        ("a_key5_knob10", 'a', 5.0, 120, 0, true, false),
        ("b_key0_knob0", 'b', 0.0, 0, 0, true, false),
        ("b_key5_knob10", 'b', 5.0, 120, 0, true, false),
        ("b_key0_knob0_fine10", 'b', 0.0, 0, 120, true, false),
        ("b_kbdoff_key0_knob0", 'b', 0.0, 0, 0, false, false),
        ("b_kbdoff_key5_knob0", 'b', 5.0, 0, 0, false, false),
        ("b_kbdoff_key0_knob10", 'b', 0.0, 120, 0, false, false),
        ("b_kbdoff_key5_knob10", 'b', 5.0, 120, 0, false, false),
        ("b_lo_kbdoff_key0_knob0", 'b', 0.0, 0, 0, false, true),
        ("b_lo_kbdoff_key5_knob0", 'b', 5.0, 0, 0, false, true),
        ("b_lo_kbdoff_key0_knob10", 'b', 0.0, 120, 0, false, true),
        ("b_lo_kbdon_key3_knob0", 'b', 3.0, 0, 0, true, true),
        ("b_lo_kbdon_key5_knob10", 'b', 5.0, 120, 0, true, true),
    ];
    let mut rows = Vec::new();
    for (name, osc, key, freq, fine, keyboard, lo_freq) in cases {
        let cv = match osc {
            'a' => osc_a_cv(key, freq),
            _ => osc_b_cv(key, freq, fine, OscBMode { keyboard, lo_freq }),
        };
        let hz = conv.hz(cv);
        let measured = measure(hz, 200, 60.0);
        rows.push(format!(
            "  \"{name}\": {{\"cv\": {cv:.6}, \"hz\": {hz:.6}, \"measured_hz\": {measured:.6}}}"
        ));
    }
    println!("{{\n{}\n}}", rows.join(",\n"));
}
