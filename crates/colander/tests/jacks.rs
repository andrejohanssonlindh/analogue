//! C4.1: the voice's jacks (SPEC §3). Every normal is reproduced unpatched and broken by
//! a 0 V cable; each input moves its target by the stated amount; the outputs carry
//! their signals; MIDI IN takes no cable.

use colander::Engine;
use colander::jacks::{INPUT_IDS, OUTPUT_IDS};
use kit::Instrument;

const FS: f32 = 48_000.0;

fn inp(id: &str) -> usize {
    INPUT_IDS.iter().position(|&j| j == id).unwrap()
}

fn out(id: &str) -> usize {
    OUTPUT_IDS.iter().position(|&j| j == id).unwrap()
}

/// Stopped, no rhythm assigned, so only the knobs, jacks and notes move anything.
fn engine() -> Engine {
    let mut e = Engine::new(FS, 3);
    for k in 1..=4 {
        e.set(&format!("rhythm{k}_seq1"), 0.0);
        e.set(&format!("rhythm{k}_seq2"), 0.0);
    }
    e
}

/// `n` host samples; each sample's value at output `k`.
fn run(e: &mut Engine, n: usize, k: usize) -> Vec<f32> {
    let mut x = [0.0f32; 1];
    (0..n)
        .map(|_| {
            e.process(&mut x);
            e.jack_out(k)
        })
        .collect()
}

fn settle(e: &mut Engine) {
    let _ = run(e, 4800, 0);
}

fn ratio_oct(a: f32, b: f32) -> f32 {
    (a / b).log2()
}

/// A cable from an output that sits at 0 V while stopped with no note (VCA EG).
fn zero_cable(e: &mut Engine, id: &str) {
    Instrument::set_cable(e, inp(id), Some(out("out_vca_eg")));
}

#[test]
fn vco_2_input_is_normalled_to_the_vco_1_input_and_a_cable_breaks_it() {
    let mut e = engine();
    settle(&mut e);
    let base = e.vco_hz();
    e.set_jack_external(inp("in_vco1"), Some(1.0));
    settle(&mut e);
    let hz = e.vco_hz();
    for i in 0..2 {
        assert!(
            (ratio_oct(hz[i], base[i]) - 1.0).abs() < 1e-3,
            "VCO {}: {hz:?} vs {base:?}",
            i + 1
        );
    }
    zero_cable(&mut e, "in_vco2");
    settle(&mut e);
    let hz = e.vco_hz();
    assert!((ratio_oct(hz[0], base[0]) - 1.0).abs() < 1e-3);
    assert!(
        ratio_oct(hz[1], base[1]).abs() < 1e-3,
        "the cable breaks the normal: {hz:?}"
    );
    // VCO 2's own input: 1 V/oct.
    e.set_jack_external(inp("in_vco2"), Some(-2.0));
    settle(&mut e);
    assert!((ratio_oct(e.vco_hz()[1], base[1]) + 2.0).abs() < 1e-3);
}

/// Per-period duty of a pulse wave at host rate: the high fraction of each period.
fn duties(x: &[f32], period: usize) -> Vec<f32> {
    x.chunks_exact(period)
        .map(|c| c.iter().filter(|&&v| v > 0.0).count() as f32 / period as f32)
        .collect()
}

fn pulse_vco1(e: &mut Engine, wave: f32) {
    e.set("vco1_wave", wave);
    e.set("vco1_freq", 0.0);
    e.set("vco1_sub1_freq", 15.0); // sub 1 = /1: the PWM normal runs at the VCO's rate
}

#[test]
fn pwm_is_normalled_to_the_sub_saw_in_the_middle_position_only() {
    let mut e = engine();
    pulse_vco1(&mut e, 1.0);
    e.set("vco1_sub1_freq", 0.0); // /16: a slow saw sweeps the duty
    settle(&mut e);
    let hz = e.vco_hz()[0];
    let period = (FS / hz).round() as usize;
    let x = run(&mut e, period * 64, out("out_vco1"));
    let d = duties(&x, period);
    let (lo, hi) = d
        .iter()
        .fold((1.0f32, 0.0f32), |(a, b), &v| (a.min(v), b.max(v)));
    println!("WAVE middle, unpatched: duty {lo:.2}..{hi:.2} at {hz:.1} Hz");
    assert!(hi - lo > 0.5, "the sub saw sweeps the duty: {lo}..{hi}");
    zero_cable(&mut e, "in_vco1_pwm");
    let x = run(&mut e, period * 64, out("out_vco1"));
    let d = duties(&x[period * 4..], period);
    let (lo, hi) = d
        .iter()
        .fold((1.0f32, 0.0f32), |(a, b), &v| (a.min(v), b.max(v)));
    assert!(lo > 0.45 && hi < 0.55, "a 0 V cable: 50 %: {lo}..{hi}");
    // WAVE up: no normal.
    Instrument::set_cable(&mut e, inp("in_vco1_pwm"), None);
    pulse_vco1(&mut e, 0.0);
    e.set("vco1_sub1_freq", 0.0);
    settle(&mut e);
    let x = run(&mut e, period * 64, out("out_vco1"));
    let d = duties(&x, period);
    assert!(
        d.iter().all(|&v| (v - 0.5).abs() < 0.05),
        "WAVE up, unpatched: 50 %"
    );
}

#[test]
fn pwm_input_sets_the_duty_1_to_99_percent() {
    for (v, want) in [(-5.0f32, 0.01f32), (0.0, 0.5), (5.0, 0.99)] {
        let mut e = engine();
        pulse_vco1(&mut e, 0.0);
        e.set_jack_external(inp("in_vco1_pwm"), Some(v));
        settle(&mut e);
        let period = (FS / e.vco_hz()[0]).round() as usize;
        let x = run(&mut e, period * 16, out("out_vco1"));
        let d: f32 = duties(&x, period).iter().sum::<f32>() / 16.0;
        println!("PWM {v:+} V: duty {d:.3}");
        assert!((d - want).abs() < 0.02, "{v} V: {d}");
    }
}

#[test]
fn sub_inputs_move_both_subs_by_1_6_steps_per_volt() {
    let mut e = engine();
    e.set("vco1_sub1_freq", 7.0);
    e.set("vco1_sub2_freq", 10.0);
    e.set("vco2_sub1_freq", 5.0);
    e.set("vco2_sub2_freq", 6.0);
    settle(&mut e);
    let base = e.sub_divs();
    e.set_jack_external(inp("in_vco1_sub"), Some(1.25)); // +2 steps: smaller divisors
    e.set_jack_external(inp("in_vco2_sub"), Some(-2.5)); // −4 steps
    settle(&mut e);
    let d = e.sub_divs();
    assert_eq!(d[0], [base[0][0] - 2, base[0][1] - 2], "{d:?} vs {base:?}");
    assert_eq!(d[1], [base[1][0] + 4, base[1][1] + 4], "{d:?} vs {base:?}");
    e.set_jack_external(inp("in_vco1_sub"), Some(5.0));
    settle(&mut e);
    assert_eq!(e.sub_divs()[0], [1, 1], "+5 V from the middle reaches /1");
}

#[test]
fn cutoff_input_is_one_volt_per_octave_up_to_5_octaves() {
    let mut e = engine();
    e.set("cutoff", 3.0);
    e.set("vcf_eg_amount", 0.0);
    settle(&mut e);
    let base = e.vcf_hz();
    for (v, oct) in [(1.0f32, 1.0f32), (-3.0, -3.0), (5.0, 5.0), (7.0, 5.0)] {
        e.set_jack_external(inp("in_cutoff"), Some(v));
        settle(&mut e);
        let got = ratio_oct(e.vcf_hz(), base);
        assert!((got - oct).abs() < 1e-3, "{v} V: {got} oct");
    }
}

fn rms(x: &[f32]) -> f32 {
    (x.iter().map(|v| v * v).sum::<f32>() / x.len() as f32).sqrt()
}

#[test]
fn vca_input_sums_with_the_eg_and_8_v_is_fully_open() {
    let mut e = engine();
    for (id, v) in [
        ("vco1_level", 10.0),
        ("vco1_wave", 2.0),
        ("cutoff", 10.0),
        ("resonance", 0.0),
        ("volume", 10.0),
    ] {
        e.set(id, v);
    }
    settle(&mut e);
    assert!(
        rms(&run(&mut e, 4800, out("out_vca"))) < 1e-3,
        "closed with no note"
    );
    let mut level = |v: f32| {
        e.set_jack_external(inp("in_vca"), Some(v));
        settle(&mut e);
        rms(&run(&mut e, 9600, out("out_vca")))
    };
    let (full, half, over) = (level(8.0), level(4.0), level(10.0));
    println!("VCA in 8 V: {full:.3} V RMS, 4 V: {half:.3}, 10 V: {over:.3}");
    assert!(full > 1.0);
    assert!((half / full - 0.5).abs() < 0.02, "{half} vs {full}");
    assert!((over / full - 1.0).abs() < 0.02, "clamped at 8 V");
}

#[test]
fn audio_outputs_carry_the_oscillators_and_the_vca() {
    let mut e = engine();
    for (id, v) in [
        ("vco1_wave", 2.0),
        ("vco2_wave", 0.0),
        ("vco1_freq", -12.0),
        ("vco1_level", 10.0),
        ("cutoff", 10.0),
        ("volume", 10.0),
    ] {
        e.set(id, v);
    }
    e.set_jack_external(inp("in_vca"), Some(8.0));
    settle(&mut e);
    for id in [
        "out_vco1",
        "out_vco1_sub1",
        "out_vco1_sub2",
        "out_vco2",
        "out_vco2_sub1",
        "out_vco2_sub2",
    ] {
        let x = run(&mut e, 9600, out(id));
        let (lo, hi) = x
            .iter()
            .fold((0.0f32, 0.0f32), |(a, b), &v| (a.min(v), b.max(v)));
        println!("{id}: {lo:.2}..{hi:.2} V");
        assert!(hi > 4.0 && lo < -4.0, "{id}: ±5 V wave, got {lo}..{hi}");
    }
    // The VCA jack is the voice the main output plays, before the output stage.
    let mut main = vec![0.0f32; 9600];
    let mut vca = Vec::with_capacity(9600);
    for m in main.chunks_mut(1) {
        e.process(m);
        vca.push(e.jack_out(out("out_vca")));
    }
    let r = rms(&main) / (rms(&vca) * colander::engine::OUT_PER_V);
    assert!((r - 1.0).abs() < 0.1, "main/VCA jack = {r}");
}

#[test]
fn midi_in_takes_no_cable() {
    let mut e = engine();
    Instrument::set_cable(&mut e, inp("in_midi"), Some(out("out_vca")));
    assert_eq!(Instrument::cable(&e, inp("in_midi")), None);
}

#[test]
fn an_unpatched_voice_is_unchanged_by_the_jacks() {
    // Every voice input reads 0 V (or its normal) when unpatched: the same render as an
    // engine whose jacks were patched and unpatched again.
    let mut a = engine();
    let mut b = engine();
    for id in [
        "in_vco1",
        "in_vco1_sub",
        "in_vco1_pwm",
        "in_vca",
        "in_vco2",
        "in_vco2_sub",
        "in_vco2_pwm",
        "in_cutoff",
    ] {
        zero_cable(&mut b, id);
        Instrument::set_cable(&mut b, inp(id), None);
    }
    Instrument::note_on(&mut a, 60, 100);
    Instrument::note_on(&mut b, 60, 100);
    let (mut x, mut y) = (vec![0.0f32; 4800], vec![0.0f32; 4800]);
    a.process(&mut x);
    b.process(&mut y);
    assert_eq!(x, y);
}

#[test]
fn oscillator_jacks_stay_within_their_range_over_fuzz() {
    // C4.1a, D-122: the band-limited waves overshoot ±5 V at their edges; the jacks are
    // soft-limited to the SPEC's 10 Vpp (±5.2 V at most), the voice keeps the waves.
    use dsp::rng::Rng;
    let mut rng = Rng::stream(41, 2);
    let ids = [
        "out_vco1",
        "out_vco1_sub1",
        "out_vco1_sub2",
        "out_vco2",
        "out_vco2_sub1",
        "out_vco2_sub2",
    ];
    let mut worst = 0.0f32;
    for case in 0..60 {
        let mut e = engine();
        for (id, lo, hi) in [
            ("vco1_freq", -24.0f32, 24.0f32),
            ("vco2_freq", -24.0, 24.0),
            ("vco1_wave", 0.0, 2.0),
            ("vco2_wave", 0.0, 2.0),
            ("vco1_sub1_freq", 0.0, 15.0),
            ("vco1_sub2_freq", 0.0, 15.0),
            ("vco2_sub1_freq", 0.0, 15.0),
            ("vco2_sub2_freq", 0.0, 15.0),
        ] {
            e.set(id, (lo + rng.next_f32() * (hi - lo)).round());
        }
        if case % 2 == 0 {
            e.set_jack_external(inp("in_vco1_pwm"), Some(10.0 * rng.next_f32() - 5.0));
        }
        e.set_jack_external(inp("in_vco1"), Some(6.0 * rng.next_f32() - 2.0));
        let mut x = [0.0f32; 1];
        for _ in 0..2400 {
            e.process(&mut x);
            for id in ids {
                worst = worst.max(e.jack_out(out(id)).abs());
            }
        }
    }
    println!("oscillator jacks over fuzz: worst |v| {worst:.3} V");
    assert!(worst <= 5.2, "{worst}");
}

/// C4.1b: the VCO inputs span −5..+5 V (SPEC §3): beyond it they clamp, so a cable from
/// the 8 V VCF EG or a 9 V source moves the pitch by at most 5 octaves.
#[test]
fn vco_inputs_clamp_at_5_v() {
    let mut e = engine();
    e.set("vco1_freq", 0.0);
    e.set("vco2_freq", 0.0);
    settle(&mut e);
    let base = e.vco_hz();
    e.set_jack_external(inp("in_vco1"), Some(9.0));
    settle(&mut e);
    let hz = e.vco_hz();
    for i in 0..2 {
        assert!(
            (ratio_oct(hz[i], base[i]) - 5.0).abs() < 1e-3,
            "+9 V, VCO {}: {hz:?} vs {base:?}",
            i + 1
        );
    }
    e.set_jack_external(inp("in_vco1"), Some(-9.0));
    settle(&mut e);
    assert!((ratio_oct(e.vco_hz()[0], base[0]) + 5.0).abs() < 1e-3);
    // The VCF EG held open (8 V) into VCO 2.
    e.set_jack_external(inp("in_vco1"), None);
    e.set("eg", 2.0);
    Instrument::set_cable(&mut e, inp("in_vco2"), Some(out("out_vcf_eg")));
    let _ = run(&mut e, 48_000, 0);
    let eg = e.jack_out(out("out_vcf_eg"));
    assert!(eg > 7.5, "the held EG: {eg} V");
    let up = ratio_oct(e.vco_hz()[1], base[1]);
    assert!((up - 5.0).abs() < 1e-3, "VCF EG → VCO 2: {up} oct");
}

/// C4.1c: VCO 2's own jacks, asserted directly: its PWM normal is its own SUB 1 saw in
/// WAVE middle (a 0 V cable gives 50 %), its PWM input spans 1–99 %, and its three
/// outputs carry the VCO and its subs at their divisors within ±5.2 V.
#[test]
fn vco_2_pwm_normal_pwm_input_and_outputs() {
    let pulse2 = |e: &mut Engine, wave: f32, sub1: f32| {
        e.set("vco2_wave", wave);
        e.set("vco2_freq", 0.0);
        e.set("vco2_sub1_freq", sub1);
    };
    let mut e = engine();
    pulse2(&mut e, 1.0, 0.0); // middle, sub 1 at /16
    settle(&mut e);
    let period = (FS / e.vco_hz()[1]).round() as usize;
    let span = |d: &[f32]| {
        d.iter()
            .fold((1.0f32, 0.0f32), |(a, b), &v| (a.min(v), b.max(v)))
    };
    let (lo, hi) = span(&duties(&run(&mut e, period * 64, out("out_vco2")), period));
    assert!(hi - lo > 0.5, "VCO 2's sub saw sweeps its duty: {lo}..{hi}");
    zero_cable(&mut e, "in_vco2_pwm");
    let x = run(&mut e, period * 64, out("out_vco2"));
    let (lo, hi) = span(&duties(&x[period * 4..], period));
    assert!(lo > 0.45 && hi < 0.55, "a 0 V cable: 50 %: {lo}..{hi}");
    for (v, want) in [(-5.0f32, 0.01f32), (5.0, 0.99)] {
        let mut e = engine();
        pulse2(&mut e, 0.0, 15.0);
        e.set_jack_external(inp("in_vco2_pwm"), Some(v));
        settle(&mut e);
        let x = run(&mut e, period * 16, out("out_vco2"));
        let d: f32 = duties(&x, period).iter().sum::<f32>() / 16.0;
        assert!((d - want).abs() < 0.02, "VCO 2 PWM {v} V: {d}");
    }
    // Outputs: saw (WAVE down), subs at /3 and /5.
    let mut e = engine();
    e.set("vco2_wave", 2.0);
    e.set("vco2_freq", 0.0);
    e.set("vco2_sub1_freq", 13.0); // /3
    e.set("vco2_sub2_freq", 11.0); // /5
    settle(&mut e);
    let f = e.vco_hz()[1];
    let n = 48_000;
    for (id, div) in [
        ("out_vco2", 1.0f32),
        ("out_vco2_sub1", 3.0),
        ("out_vco2_sub2", 5.0),
    ] {
        let x = run(&mut e, n, out(id));
        let rises = x.windows(2).filter(|w| w[0] < 0.0 && w[1] >= 0.0).count() as f32;
        let peak = x.iter().fold(0.0f32, |a, v| a.max(v.abs()));
        assert!(
            ((rises / (f / div)) - 1.0).abs() < 0.01,
            "{id}: {rises} Hz vs {}",
            f / div
        );
        assert!(peak > 4.0 && peak <= 5.2, "{id}: peak {peak} V");
    }
}
