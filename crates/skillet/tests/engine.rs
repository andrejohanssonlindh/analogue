//! S2.6: the engine plays notes through the voice; MIDI note map, pitch bend and RPN;
//! the gate's OR with the GATE jack; normals of the voice jacks.
use skillet::engine::note_volts;
use skillet::{BLOCK_FRAMES, Engine, jacks};

fn render(e: &mut Engine, seconds: f32, fs: f32) -> Vec<f32> {
    let mut v = vec![0.0f32; (seconds * fs) as usize];
    for c in v.chunks_mut(BLOCK_FRAMES) {
        e.process(c);
    }
    v
}

fn peak(x: &[f32]) -> f32 {
    x.iter().fold(0.0f32, |m, v| m.max(v.abs()))
}

/// Frequency from the VCO SAW jack's resets. A band-limited reset can spread over two
/// host samples, so a drop of 2 V counts, once per 8 samples.
fn saw_hz(e: &mut Engine, fs: f32, secs: f32) -> f64 {
    let n = (secs * fs) as usize;
    let mut buf = [0.0f32; 1];
    let mut last = e.outputs()[jacks::OUT_VCO_SAW];
    let mut resets = Vec::new();
    for i in 0..n {
        e.process(&mut buf);
        let s = e.outputs()[jacks::OUT_VCO_SAW];
        if last - s > 2.0 && resets.last().is_none_or(|&r| i - r > 8) {
            resets.push(i);
        }
        last = s;
    }
    let k = resets.len() - 1;
    f64::from(fs) * k as f64 / (resets[k] - resets[0]) as f64
}

#[test]
fn silent_until_a_note_then_it_sounds_and_releases() {
    for fs in [44_100.0f32, 48_000.0, 96_000.0, 192_000.0] {
        let mut e = Engine::new(fs, 1);
        e.set("vcf_cutoff", 7.0);
        e.set("volume", 10.0);
        assert!(peak(&render(&mut e, 0.2, fs)) < 1e-5, "{fs}");
        e.note_on(60, 100);
        let on = render(&mut e, 0.5, fs);
        let p = peak(&on[on.len() / 2..]);
        assert!(p > 0.05 && p < 1.0, "{fs}: {p}");
        e.note_off(60);
        let off = render(&mut e, 0.5, fs);
        assert!(peak(&off[off.len() / 2..]) < 1e-3, "{fs}: release");
        assert!(on.iter().chain(&off).all(|x| x.is_finite()));
    }
}

#[test]
fn midi_note_map_and_tracking() {
    assert_eq!(note_volts(0), -5.0);
    assert_eq!(note_volts(60), 0.0);
    assert_eq!(note_volts(120), 5.0);
    for n in 121..=127u8 {
        assert_eq!(note_volts(n), note_volts(n - 12));
    }
    let fs = 48_000.0;
    for (note, want) in [(48u8, 130.81f64), (60, 261.63), (72, 523.25)] {
        let mut e = Engine::new(fs, 1);
        e.note_on(note, 100);
        e.settle(0.05);
        let got = saw_hz(&mut e, fs, 0.5);
        let cents = 1200.0 * (got / want).log2();
        assert!(cents.abs() < 5.0, "note {note}: {got} Hz ({cents} cents)");
    }
}

#[test]
fn pitch_bend_is_an_octave_by_default_and_rpn_sets_it() {
    let mut e = Engine::new(48_000.0, 1);
    e.note_on(60, 100);
    e.midi_message(0xE0, 127, 127); // full up
    e.settle(0.01);
    let kb = e.outputs()[jacks::OUT_KB];
    assert!((kb - 8191.0 / 8192.0).abs() < 1e-3, "{kb}");
    e.midi_message(0xE0, 0, 0); // full down
    e.settle(0.01);
    assert!((e.outputs()[jacks::OUT_KB] + 1.0).abs() < 1e-3);
    // RPN 0 = 2 semitones.
    for (a, b) in [(101, 0), (100, 0), (6, 2)] {
        e.midi_message(0xB0, a, b);
    }
    e.midi_message(0xE0, 0, 0);
    e.settle(0.01);
    assert!((e.outputs()[jacks::OUT_KB] + 2.0 / 12.0).abs() < 1e-3);
    // Data entry for another RPN leaves the depth.
    for (a, b) in [(101, 0), (100, 1), (6, 9)] {
        e.midi_message(0xB0, a, b);
    }
    e.midi_message(0xE0, 0, 0);
    e.settle(0.01);
    assert!((e.outputs()[jacks::OUT_KB] + 2.0 / 12.0).abs() < 1e-3);
}

#[test]
fn last_note_priority_returns_to_the_held_note_and_gate_out_follows() {
    let mut e = Engine::new(48_000.0, 1);
    e.note_on(60, 100);
    e.note_on(64, 100);
    e.settle(0.01);
    assert!((e.outputs()[jacks::OUT_KB] - 4.0 / 12.0).abs() < 1e-4);
    assert_eq!(e.outputs()[jacks::OUT_GATE], 5.0);
    e.note_off(64);
    e.settle(0.01);
    assert!(e.outputs()[jacks::OUT_KB].abs() < 1e-4);
    assert!(e.gate());
    e.note_off(60);
    e.settle(0.01);
    assert_eq!(e.outputs()[jacks::OUT_GATE], 0.0);
}

#[test]
fn the_gate_jack_or_s_with_the_keys_and_unplugging_drops_it() {
    let mut e = Engine::new(48_000.0, 1);
    // VC MIX unpatched at full = +5 V: a gate source inside the instrument.
    e.set("vc_mix", 10.0);
    e.connect(jacks::IN_GATE, jacks::OUT_VC_MIX);
    e.settle(0.02);
    assert!(e.gate());
    assert!(e.eg_level() > 0.0);
    e.note_on(60, 100);
    e.note_off(60);
    e.settle(0.01);
    assert!(e.gate(), "the jack still holds the gate");
    e.disconnect(jacks::IN_GATE);
    e.settle(0.01);
    assert!(!e.gate());
}

#[test]
fn normals_mix2_is_5_volts_mult_copies_and_vco_mod_takes_the_eg() {
    let mut e = Engine::new(48_000.0, 1);
    e.set("vc_mix", 10.0);
    e.settle(0.05);
    assert!((e.outputs()[jacks::OUT_VC_MIX] - 5.0).abs() < 1e-3);
    e.set("vc_mix", 0.0);
    e.settle(0.05);
    assert!(e.outputs()[jacks::OUT_VC_MIX].abs() < 1e-3);
    // MULT: the LFO triangle in, two copies out.
    e.connect(jacks::IN_MULT, jacks::OUT_LFO_TRI);
    e.settle(0.01);
    let o = e.outputs();
    assert_eq!(o[jacks::OUT_MULT_1], o[jacks::OUT_MULT_2]);
    // VCO MOD from the EG at full amount: a held note at full EG is 7.5 oct up, capped
    // by the VCO's ceiling; patched with 0 V the note is back at C4.
    let mut e = Engine::new(48_000.0, 1);
    e.set("vco_mod_amount", 10.0);
    e.set("vco_mod_eg", 1.0);
    e.set("eg_attack", 0.0);
    e.note_on(36, 100); // −2 V
    e.settle(0.1);
    let high = saw_hz(&mut e, 48_000.0, 0.2);
    assert!(high > 4000.0, "{high}");
    e.connect(jacks::IN_VCO_MOD, jacks::OUT_ASSIGN); // ASSIGN is 0 V while stopped (default clock source)
    e.settle(0.05);
    let low = saw_hz(&mut e, 48_000.0, 0.5);
    assert!((low / 65.41 - 1.0).abs() < 0.01, "{low}");
}

#[test]
fn seeded_renders_repeat() {
    let run = |seed| {
        let mut e = Engine::new(48_000.0, seed);
        e.set("mix", 6.0);
        e.note_on(55, 100);
        render(&mut e, 0.3, 48_000.0)
    };
    assert_eq!(run(5), run(5));
    assert_ne!(run(5), run(6));
}

#[test]
fn data_blocks_carry_the_active_pattern_and_the_memory() {
    use kit::Instrument;
    use skillet::pattern::{BANK_LEN, PATTERN_LEN, Pattern, Step};
    let mut e = Engine::new(48_000.0, 1);
    assert_eq!(<Engine as Instrument>::data_len(0), PATTERN_LEN);
    assert_eq!(<Engine as Instrument>::DATA.len(), 9);
    assert_eq!(<Engine as Instrument>::data_len(1), BANK_LEN);
    let mut d = vec![0.0f32; PATTERN_LEN];
    Instrument::data(&e, 0, &mut d);
    assert!(
        d.iter().all(|v| *v == 0.0),
        "a new engine holds the initialized pattern"
    );
    e.memory_mut().active.write(
        4,
        Step {
            note_v: 2.0,
            ..Step::INIT
        },
    );
    Instrument::data(&e, 0, &mut d);
    let mut f = Engine::new(48_000.0, 2);
    Instrument::set_data(&mut f, 0, &d);
    assert_eq!(f.memory().active, e.memory().active);
    // Memory: save to location 12 (bank 2) and carry it across.
    e.memory_mut().save(12);
    let mut m = vec![0.0f32; BANK_LEN];
    Instrument::data(&e, 2, &mut m);
    Instrument::set_data(&mut f, 2, &m);
    assert_eq!(f.memory().saved(12), e.memory().saved(12));
    assert_eq!(f.memory().saved(0), &Pattern::INIT);
    // A block's values are relative: every value lies in the declared range.
    let b = &<Engine as Instrument>::DATA[1];
    assert!(m.iter().all(|v| (b.min..=b.max).contains(v)));
}

/// S2.10: the EG through the engine. `secs` of the EG output jack.
fn eg_trace(e: &mut Engine, secs: f32) -> Vec<f32> {
    let mut s = [0.0f32; 1];
    (0..(secs * 48_000.0) as usize)
        .map(|_| {
            e.process(&mut s);
            e.outputs()[jacks::OUT_EG]
        })
        .collect()
}

fn eg_engine(sustain: bool) -> Engine {
    let mut e = Engine::new(48_000.0, 1);
    e.set("eg_sustain", if sustain { 1.0 } else { 0.0 });
    e.set("eg_attack", 3.0);
    e.set("eg_decay", 5.0);
    e
}

/// The lowest EG value in a trace and whether it climbs back to the peak after it.
fn dip(x: &[f32]) -> (f32, bool) {
    let (i, lo) = x.iter().enumerate().fold(
        (0, f32::MAX),
        |(bi, b), (i, &v)| if v < b { (i, v) } else { (bi, b) },
    );
    let back = x[i..].iter().any(|&v| v > 7.4);
    (lo, back)
}

#[test]
fn sustain_on_is_legato_from_keys_and_the_gate_jack() {
    // [SM p.17] SPEC §1.6: held at the peak; an overlapping note does not retrigger.
    let mut e = eg_engine(true);
    e.note_on(48, 100);
    let x = eg_trace(&mut e, 1.0);
    assert!(x[x.len() - 1] > 7.49, "held at the peak");
    e.note_on(55, 100); // legato
    let x = eg_trace(&mut e, 0.5);
    assert!(
        x.iter().all(|&v| v > 7.49),
        "no retrigger: min {}",
        dip(&x).0
    );
    // The GATE jack held under a key is legato too (OR, row 22).
    use kit::Instrument;
    e.set_jack_external(jacks::IN_GATE, Some(5.0));
    e.note_off(55);
    e.note_off(48);
    let x = eg_trace(&mut e, 0.3);
    assert!(x.iter().all(|&v| v > 7.49), "the jack holds it");
    e.note_on(60, 100);
    let x = eg_trace(&mut e, 0.3);
    assert!(x.iter().all(|&v| v > 7.49), "a key over the jack: legato");
}

#[test]
fn sustain_off_retriggers_every_note_and_jack_edge() {
    // OFF: attack then decay, every note retriggers (SPEC §1.6; row 16: from the current
    // level).
    let mut e = eg_engine(false);
    e.note_on(48, 100);
    let x = eg_trace(&mut e, 1.0);
    let top = x.iter().fold(0.0f32, |m, &v| m.max(v));
    assert!(top > 7.49, "reaches the peak");
    assert!(
        x[x.len() - 1] < 6.0,
        "then decays while held: {}",
        x[x.len() - 1]
    );
    let before = x[x.len() - 1];
    e.note_on(55, 100); // legato key: still a retrigger
    let x = eg_trace(&mut e, 0.5);
    assert!(x[0] >= before - 0.1, "starts from the current level");
    assert!(x.iter().any(|&v| v > 7.49), "retriggered");
    e.note_off(55);
    e.note_off(48);
    eg_trace(&mut e, 2.0);
    // The GATE jack: each rising edge retriggers.
    use kit::Instrument;
    for _ in 0..2 {
        e.set_jack_external(jacks::IN_GATE, Some(5.0));
        let x = eg_trace(&mut e, 0.5);
        assert!(x.iter().any(|&v| v > 7.49));
        assert!(x[x.len() - 1] < 6.0);
        e.set_jack_external(jacks::IN_GATE, Some(0.0));
        eg_trace(&mut e, 0.05);
    }
}

#[test]
fn accent_raises_the_rendered_level_by_3_db() {
    // Row 20: VCA gain × 1.4 (+3 dB) and +1 V of cutoff. With the low-pass open the
    // cutoff part only lets more of the saw's edge ringing through (the peak rises
    // 3.4 dB), so the level is measured as RMS: the gain alone.
    let render_peak = |accent: bool| {
        let mut e = Engine::new(48_000.0, 1);
        e.set("vcf_cutoff", 10.0);
        e.set("vcf_mod_amount", 0.0);
        e.set("vca_on", 1.0);
        e.set("volume", 10.0);
        e.set_accent(accent);
        e.note_on(48, 100);
        e.settle(0.2);
        let x = render(&mut e, 0.3, 48_000.0);
        (x.iter().map(|v| f64::from(*v).powi(2)).sum::<f64>() / x.len() as f64).sqrt() as f32
    };
    let (plain, acc) = (render_peak(false), render_peak(true));
    let db = 20.0 * (acc / plain).log10();
    assert!(
        (db - 20.0 * 1.4f32.log10()).abs() < 0.2,
        "accent {db:.2} dB ({plain} → {acc})"
    );
}
