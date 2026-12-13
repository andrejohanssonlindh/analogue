//! S4.1: the patch bay through the engine. The four normals [SM p.11][SM p.50][SM p.51]
//! hold unpatched and break when patched; each input's range spans what SPEC §3 says;
//! the GATE input combines per §5 row 22; the outputs carry their stated ranges.

use kit::Instrument;
use skillet::Engine;
use skillet::jacks;

const FS: f32 = 48_000.0;

fn ext(e: &mut Engine, j: usize, v: f32) {
    e.set_jack_external(j, Some(v));
}

/// `secs` of output jack `j`, one value per host sample.
fn trace(e: &mut Engine, j: usize, secs: f32) -> Vec<f32> {
    let mut s = [0.0f32; 1];
    (0..(secs * FS) as usize)
        .map(|_| {
            e.process(&mut s);
            e.outputs()[j]
        })
        .collect()
}

fn rms(x: &[f32]) -> f64 {
    let m = x.iter().map(|&v| f64::from(v)).sum::<f64>() / x.len() as f64;
    (x.iter().map(|&v| (f64::from(v) - m).powi(2)).sum::<f64>() / x.len() as f64).sqrt()
}

/// Rising crossings of the mean per second.
fn rate(x: &[f32]) -> f64 {
    let m = x.iter().map(|&v| f64::from(v)).sum::<f64>() / x.len() as f64;
    let n = x
        .windows(2)
        .filter(|w| f64::from(w[0]) < m && f64::from(w[1]) >= m)
        .count();
    n as f64 / (x.len() as f64 / f64::from(FS))
}

fn peak(x: &[f32]) -> f32 {
    x.iter().fold(0.0f32, |a, v| a.max(v.abs()))
}

/// A voice with the filter open and the VCA on, so the VCA output shows the mixer.
fn open_voice() -> Engine {
    let mut e = Engine::new(FS, 1);
    e.set("vca_on", 1.0);
    e.set("vcf_cutoff", 10.0);
    e.set("vcf_mod_amount", 0.0);
    e.set("volume", 10.0);
    e.settle(0.05);
    e
}

#[test]
fn ext_audio_takes_the_noise_until_patched() {
    let mut e = open_voice();
    e.set("mix", 10.0); // all EXT. AUDIO
    e.settle(0.05);
    let noise = rms(&trace(&mut e, jacks::OUT_VCA, 0.2));
    assert!(noise > 0.05, "normal: noise {noise}");
    ext(&mut e, jacks::IN_EXT_AUDIO, 0.0);
    e.settle(0.05);
    let patched = rms(&trace(&mut e, jacks::OUT_VCA, 0.2));
    assert!(patched < 1e-3, "patched with 0 V: {patched}");
    e.set_jack_external(jacks::IN_EXT_AUDIO, None);
    e.settle(0.05);
    assert!(
        rms(&trace(&mut e, jacks::OUT_VCA, 0.2)) > 0.05,
        "unpatched again"
    );
}

/// S4.3: a dummy plug (a plug with no cable) breaks the normal like a 0 V cable, through
/// the host's `set_cable` with the dummy index, and comes out again.
#[test]
fn a_dummy_plug_in_ext_audio_silences_the_noise_normal() {
    let mut e = open_voice();
    e.set("mix", 10.0); // all EXT. AUDIO, settled as above
    e.settle(0.25);
    let dummy = <Engine as kit::Instrument>::JACKS_OUT.len();
    kit::Instrument::set_cable(&mut e, jacks::IN_EXT_AUDIO, Some(dummy));
    assert_eq!(kit::Instrument::cable(&e, jacks::IN_EXT_AUDIO), Some(dummy));
    e.settle(0.05);
    let plugged = rms(&trace(&mut e, jacks::OUT_VCA, 0.2));
    assert!(plugged < 1e-3, "dummy plug: {plugged}");
    kit::Instrument::set_cable(&mut e, jacks::IN_EXT_AUDIO, None);
    e.settle(0.05);
    assert!(rms(&trace(&mut e, jacks::OUT_VCA, 0.2)) > 0.05, "unplugged");
}

#[test]
fn vco_mod_takes_the_eg_until_patched() {
    let mut e = Engine::new(FS, 1);
    e.set("vco_mod_eg", 1.0);
    e.set("vco_mod_amount", 5.0);
    e.note_on(48, 100);
    e.settle(0.1);
    let moved = rate(&trace(&mut e, jacks::OUT_VCO_SAW, 0.3));
    ext(&mut e, jacks::IN_VCO_MOD, 0.0);
    e.settle(0.05);
    let still = rate(&trace(&mut e, jacks::OUT_VCO_SAW, 0.5));
    assert!(
        (still / 130.81 - 1.0).abs() < 0.01,
        "patched with 0 V: C3 {still}"
    );
    assert!(
        moved > still * 1.2,
        "normal: the EG raises it ({moved} vs {still})"
    );
}

#[test]
fn mix_1_is_0_v_and_mix_2_is_5_v_until_patched() {
    let mut e = Engine::new(FS, 1);
    let vc = |e: &mut Engine, knob: f32| {
        e.set("vc_mix", knob);
        e.settle(0.05);
        e.outputs()[jacks::OUT_VC_MIX]
    };
    assert!(vc(&mut e, 0.0).abs() < 1e-3);
    assert!((vc(&mut e, 10.0) - 5.0).abs() < 1e-3);
    ext(&mut e, jacks::IN_MIX_1, -3.0);
    ext(&mut e, jacks::IN_MIX_2, 2.0);
    assert!((vc(&mut e, 0.0) + 3.0).abs() < 1e-3);
    assert!((vc(&mut e, 10.0) - 2.0).abs() < 1e-3);
    // VC MIX CTRL: ±5 V from the centre crossfades fully [SM p.51].
    e.set_jack_external(jacks::IN_MIX_1, None);
    e.set_jack_external(jacks::IN_MIX_2, None);
    let at = |e: &mut Engine, cv: f32| {
        ext(e, jacks::IN_VC_MIX_CTRL, cv);
        vc(e, 5.0)
    };
    assert!(at(&mut e, -5.0).abs() < 1e-3);
    assert!((at(&mut e, 0.0) - 2.5).abs() < 1e-3);
    assert!((at(&mut e, 5.0) - 5.0).abs() < 1e-3);
}

#[test]
fn mix_cv_crossfades_vco_and_noise_over_5_v_from_the_centre() {
    let mut e = open_voice();
    e.set("mix", 5.0);
    e.note_on(43, 100); // G2, about 98 Hz
    let at = |e: &mut Engine, cv: f32| {
        ext(e, jacks::IN_MIX_CV, cv);
        e.settle(0.05);
        rate(&trace(e, jacks::OUT_VCA, 0.3))
    };
    let vco = at(&mut e, -5.0);
    let noise = at(&mut e, 5.0);
    assert!(
        (vco / 98.0 - 1.0).abs() < 0.05,
        "−5 V: the VCO alone ({vco}/s)"
    );
    assert!(noise > 2000.0, "+5 V: the noise alone ({noise}/s)");
}

#[test]
fn vca_cv_adds_to_the_eg_or_the_on_level() {
    let mut e = open_voice();
    e.note_on(57, 100);
    e.settle(0.05);
    let on = rms(&trace(&mut e, jacks::OUT_VCA, 0.2));
    // EG mode with no note held: silent; +7.5 V at VCA CV opens it as far as ON does.
    let mut g = open_voice();
    g.set("vca_on", 0.0);
    g.note_on(57, 100);
    g.note_off(57);
    g.settle(1.5);
    assert!(rms(&trace(&mut g, jacks::OUT_VCA, 0.1)) < 1e-4);
    ext(&mut g, jacks::IN_VCA_CV, 7.5);
    g.settle(0.05);
    let cv = rms(&trace(&mut g, jacks::OUT_VCA, 0.2));
    assert!((cv / on - 1.0).abs() < 0.01, "{cv} vs {on}");
    // ON mode with −5 V: a third of the level (ON is +7.5 V).
    ext(&mut e, jacks::IN_VCA_CV, -5.0);
    e.settle(0.05);
    let third = rms(&trace(&mut e, jacks::OUT_VCA, 0.2));
    assert!((third / on - 1.0 / 3.0).abs() < 0.01, "{}", third / on);
}

#[test]
fn vco_pitch_inputs_track_and_lin_fm_is_linear() {
    let mut e = Engine::new(FS, 1);
    e.note_on(57, 100); // A3, 220 Hz
    let at = |e: &mut Engine, j: usize, v: f32| {
        ext(e, j, v);
        e.settle(0.05);
        rate(&trace(e, jacks::OUT_VCO_SAW, 0.5))
    };
    let f0 = at(&mut e, jacks::IN_VCO_1V_OCT, 0.0);
    let up = at(&mut e, jacks::IN_VCO_1V_OCT, 1.0);
    let down = at(&mut e, jacks::IN_VCO_1V_OCT, -1.0);
    assert!((f0 / 220.0 - 1.0).abs() < 0.01, "{f0}");
    assert!((up / f0 - 2.0).abs() < 0.01 && (f0 / down - 2.0).abs() < 0.01);
    e.set_jack_external(jacks::IN_VCO_1V_OCT, None);
    let plus = at(&mut e, jacks::IN_VCO_LIN_FM, 1.0);
    let minus = at(&mut e, jacks::IN_VCO_LIN_FM, -1.0);
    assert!(plus > f0 * 1.02, "LIN FM raises the frequency");
    assert!(
        ((plus - f0) - (f0 - minus)).abs() < 0.01 * f0,
        "linear: +{} −{}",
        plus - f0,
        f0 - minus
    );
}

#[test]
fn vcf_inputs_span_the_cutoff_and_resonance_ranges() {
    // Self-oscillation (RESONANCE full, noise in) rings at the cutoff: 1 V/oct at VCF
    // CUTOFF, and −5 V from the centre reaches the bottom of 20 Hz–20 kHz [SM p.49].
    let mut e = open_voice();
    e.set("mix", 10.0);
    e.set("vcf_cutoff", 5.0);
    e.set("vcf_resonance", 10.0);
    let ring = |e: &mut Engine, cv: f32| {
        ext(e, jacks::IN_VCF_CUTOFF, cv);
        e.settle(0.3);
        rate(&trace(e, jacks::OUT_VCF, 1.0))
    };
    let mid = ring(&mut e, 0.0);
    let up = ring(&mut e, 1.0);
    let low = ring(&mut e, -5.0);
    assert!((mid / 632.0 - 1.0).abs() < 0.15, "centre {mid} Hz");
    assert!((up / mid - 2.0).abs() < 0.1, "+1 V: {up} vs {mid}");
    assert!((low / 20.0 - 1.0).abs() < 0.25, "−5 V: {low} Hz");
    // VCF RES: from RESONANCE at its centre, +5 V reaches full resonance (it rings) and
    // −5 V none.
    let mut e = open_voice();
    e.set("mix", 10.0);
    e.set("vcf_cutoff", 5.0);
    e.set("vcf_resonance", 5.0);
    let peakiness = |e: &mut Engine, cv: f32| {
        ext(e, jacks::IN_VCF_RES, cv);
        e.settle(0.3);
        rms(&trace(e, jacks::OUT_VCF, 0.5))
    };
    let full = peakiness(&mut e, 5.0);
    let none = peakiness(&mut e, -5.0);
    assert!(full > 5.0 * none, "full {full} vs none {none}");
}

#[test]
fn lfo_rate_spans_about_018_to_190_hz_from_the_centre() {
    let mut e = Engine::new(FS, 1);
    e.set("lfo_rate", 5.0);
    ext(&mut e, jacks::IN_LFO_RATE, 5.0);
    e.settle(0.1);
    let fast = rate(&trace(&mut e, jacks::OUT_LFO_TRI, 1.0));
    assert!((fast / 190.0 - 1.0).abs() < 0.1, "+5 V: {fast} Hz");
    // −5 V: a triangle's slope is 4 × amplitude × rate.
    ext(&mut e, jacks::IN_LFO_RATE, -5.0);
    e.settle(0.1);
    let x = trace(&mut e, jacks::OUT_LFO_TRI, 6.0);
    let amp = peak(&x[..]);
    let slope = x
        .windows(4801)
        .step_by(4800)
        .map(|w| f64::from((w[4800] - w[0]).abs()) / 0.1)
        .fold(0.0f64, f64::max);
    let slow = slope / (4.0 * f64::from(amp));
    assert!((slow / 0.18 - 1.0).abs() < 0.15, "−5 V: {slow} Hz");
}

#[test]
fn gate_input_thresholds_and_or() {
    let mut e = Engine::new(FS, 1);
    ext(&mut e, jacks::IN_GATE, 2.4);
    e.settle(0.01);
    assert!(!e.gate(), "below 2.5 V");
    ext(&mut e, jacks::IN_GATE, 2.6);
    e.settle(0.01);
    assert!(e.gate());
    ext(&mut e, jacks::IN_GATE, 1.6);
    e.settle(0.01);
    assert!(e.gate(), "held above 1.5 V");
    ext(&mut e, jacks::IN_GATE, 1.4);
    e.settle(0.01);
    assert!(!e.gate());
    // OR with a key: the key holds the gate after the jack falls.
    e.note_on(60, 100);
    ext(&mut e, jacks::IN_GATE, 5.0);
    e.settle(0.01);
    ext(&mut e, jacks::IN_GATE, 0.0);
    e.settle(0.01);
    assert!(e.gate());
    assert!((e.outputs()[jacks::OUT_GATE] - 5.0).abs() < 1e-6);
}

#[test]
fn outputs_carry_their_stated_ranges() {
    let mut e = Engine::new(FS, 1);
    e.set("eg_attack", 0.0);
    e.note_on(84, 100); // +2 V
    e.settle(0.2);
    let o = e.outputs();
    assert!((o[jacks::OUT_KB] - 2.0).abs() < 1e-3, "KB 1 V/oct");
    assert!((o[jacks::OUT_GATE] - 5.0).abs() < 1e-6, "GATE +5 V");
    assert!(
        (o[jacks::OUT_EG] - 7.5).abs() < 0.05,
        "EG sustains at +7.5 V"
    );
    // A low note (C3, legato over the held C6) so the VCO's plateaus dominate.
    e.note_on(48, 100);
    e.settle(0.05);
    // The nominal levels (1st and 99th percentiles): ±5 V [SM p.50–51]. The VCO's
    // and the LFO square's edges ring past them by up to about 2.2 V: the minimum-phase BLEP of the shared
    // band-limited core (D-015), at every pitch.
    for (j, nominal, ring) in [
        (jacks::OUT_VCO_SAW, 5.0, 7.5),
        (jacks::OUT_VCO_PULSE, 5.0, 7.5),
        (jacks::OUT_LFO_TRI, 5.0, 5.05),
        (jacks::OUT_LFO_SQ, 5.0, 7.5),
    ] {
        let mut x = trace(&mut e, j, 0.5);
        let p = peak(&x);
        x.sort_by(f32::total_cmp);
        let (lo, hi) = (x[x.len() / 100], x[x.len() * 99 / 100]);
        assert!(
            (lo + nominal).abs() < 0.25 && (hi - nominal).abs() < 0.25,
            "jack {j}: 1–99 % {lo}..{hi} V"
        );
        assert!(p <= ring, "jack {j}: peak {p} V");
    }
    let n = trace(&mut e, jacks::OUT_NOISE, 0.5);
    let (r, p) = (rms(&n), peak(&n));
    assert!(
        (1.0..=3.0).contains(&r) && p <= 10.0,
        "NOISE rms {r} peak {p}"
    );
    // MULT: two buffered copies of its input.
    ext(&mut e, jacks::IN_MULT, -1.25);
    e.settle(0.01);
    let o = e.outputs();
    assert_eq!([o[jacks::OUT_MULT_1], o[jacks::OUT_MULT_2]], [-1.25, -1.25]);
    e.note_off(48);
    e.note_off(84);
    e.settle(2.0);
    assert!(e.outputs()[jacks::OUT_EG].abs() < 0.01, "EG back to 0 V");
    assert_eq!(e.outputs()[jacks::OUT_GATE], 0.0);
}

/// S4.6b: the input spans SPEC §3 states, at their ends.
#[test]
fn vco_1v_oct_spans_8_hz_to_8_khz_with_the_internal_signals_at_0_v() {
    // FREQUENCY at its centre, no key (KB CV 0 V), no VCO mod [SM p.49].
    let mut e = Engine::new(FS, 1);
    e.set("vco_frequency", 5.0);
    e.set("vco_mod_amount", 0.0);
    let at = |e: &mut Engine, v: f32, secs: f32| {
        ext(e, jacks::IN_VCO_1V_OCT, v);
        e.settle(0.1);
        rate(&trace(e, jacks::OUT_VCO_SAW, secs))
    };
    let lo = at(&mut e, -5.0, 2.0);
    let hi = at(&mut e, 5.0, 0.5);
    println!("1V/OCT −5 V: {lo:.2} Hz, +5 V: {hi:.0} Hz");
    assert!((lo / 8.0 - 1.0).abs() < 0.1, "−5 V: {lo} Hz");
    assert!((hi / 8000.0 - 1.0).abs() < 0.1, "+5 V: {hi} Hz");
}

#[test]
fn vcf_cutoff_plus_5_v_from_the_centre_reaches_20_khz() {
    let mut e = open_voice();
    e.set("mix", 10.0);
    e.set("vcf_cutoff", 5.0);
    e.set("vcf_resonance", 10.0);
    ext(&mut e, jacks::IN_VCF_CUTOFF, 5.0);
    e.settle(0.3);
    let top = rate(&trace(&mut e, jacks::OUT_VCF, 1.0));
    println!("VCF CUTOFF +5 V: rings at {top:.0} Hz");
    assert!((top / 20_000.0 - 1.0).abs() < 0.25, "+5 V: {top} Hz");
}

/// The VCF output's gain for a 100 Hz sine of `amp` V peak at EXT. AUDIO, MIX fully
/// clockwise, the filter open.
fn ext_audio_gain(amp: f32) -> f64 {
    let mut e = open_voice();
    e.set("mix", 10.0);
    e.set("vcf_resonance", 0.0);
    e.settle(0.1);
    let mut s = [0.0f32; 1];
    let n = (FS * 0.5) as usize;
    let mut out = Vec::with_capacity(n);
    for i in 0..n + 4800 {
        let v = amp * (2.0 * std::f32::consts::PI * 100.0 * i as f32 / FS).sin();
        ext(&mut e, jacks::IN_EXT_AUDIO, v);
        e.process(&mut s);
        if i >= 4800 {
            out.push(e.outputs()[jacks::OUT_VCF]);
        }
    }
    rms(&out) / (f64::from(amp) / 2f64.sqrt())
}

#[test]
fn ext_audio_passes_at_unity_gain() {
    // Unity gain [SM p.48] at a small level; at the stated 10 V p-p the mixer's modelled
    // saturation (MIXER_LIMIT_V) rounds the peaks a little.
    let small = ext_audio_gain(0.5);
    let full = ext_audio_gain(5.0);
    println!("EXT. AUDIO → VCF out: gain {small:.3} at 1 V p-p, {full:.3} at 10 V p-p");
    assert!((small - 1.0).abs() < 0.02, "1 V p-p: gain {small}");
    assert!((0.9..=1.02).contains(&full), "10 V p-p: gain {full}");
}

#[test]
fn vco_mod_input_spans_minus_5_to_plus_8_v_unclipped() {
    // AMOUNT full: 1 oct/V of the patched source (D-083), and the jack takes −5..+8 V
    // (D-090) without clipping.
    let at = |note: u8, v: f32, secs: f32| {
        let mut e = Engine::new(FS, 1);
        e.set("vco_mod_eg", 1.0); // the EG / VCO MOD position
        e.set("vco_mod_amount", 10.0);
        e.set("vco_mod_pw", 0.0); // destination frequency
        ext(&mut e, jacks::IN_VCO_MOD, v);
        e.note_on(note, 100);
        e.settle(0.1);
        rate(&trace(&mut e, jacks::OUT_VCO_SAW, secs))
    };
    let (m5, m4) = (at(60, -5.0, 2.0), at(60, -4.0, 2.0));
    let (p8, p7) = (at(24, 8.0, 0.5), at(24, 7.0, 0.5));
    println!("VCO MOD −5/−4 V at C4: {m5:.2}/{m4:.2} Hz; +8/+7 V at C1: {p8:.0}/{p7:.0} Hz");
    assert!((m4 / m5 - 2.0).abs() < 0.05, "−5 V: {m5} vs −4 V {m4}");
    assert!((p8 / p7 - 2.0).abs() < 0.05, "+8 V: {p8} vs +7 V {p7}");
    assert!(
        (m5 / (261.63 / 32.0) - 1.0).abs() < 0.05,
        "−5 V = −5 oct: {m5}"
    );
}
