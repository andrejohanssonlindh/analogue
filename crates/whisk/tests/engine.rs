//! W2.6: the Whisk engine on the initialized panel and in each ORDER routing.
//!
//! - The initialized panel [WM p.12] plus TRIGGER gives a decaying sine at FREQUENCY's
//!   noon (316 Hz, D-116 row 1), silent before the trigger.
//! - ORDER (SPEC §1): which path the filter and the folder sit in, told apart by a low
//!   cutoff (the filter's presence: level) and full FOLD (the folder's presence: harmonics)
//!   at each end of BLEND.
//! - MIDI notes trigger both envelopes while the sequencers are stopped [WM p.47].
//! - Renders are reproducible per seed.

use kit::Instrument;
use whisk::Engine;
use whisk::map;

const FS: f32 = 48_000.0;

fn engine() -> Engine {
    let mut e = Engine::new(FS, 7);
    e.settle(0.05);
    e
}

fn render(e: &mut Engine, seconds: f32) -> Vec<f32> {
    let mut x = vec![0.0f32; (seconds * FS) as usize];
    for c in x.chunks_mut(whisk::BLOCK_FRAMES) {
        e.process(c);
    }
    x
}

fn peak(x: &[f32]) -> f32 {
    x.iter().fold(0.0f32, |m, v| m.max(v.abs()))
}

fn rms(x: &[f32]) -> f32 {
    (x.iter().map(|v| v * v).sum::<f32>() / x.len() as f32).sqrt()
}

fn trigger(e: &mut Engine) {
    e.set("trigger", 1.0);
    let _ = render(e, 0.002);
    e.set("trigger", 0.0);
}

/// Mean frequency from rising zero crossings (linear interpolation).
fn freq(x: &[f32]) -> f32 {
    let mut first = None;
    let mut last = 0.0;
    let mut n = 0;
    for i in 1..x.len() {
        if x[i - 1] < 0.0 && x[i] >= 0.0 {
            let t = (i - 1) as f32 + x[i - 1] / (x[i - 1] - x[i]);
            if first.is_none() {
                first = Some(t);
            } else {
                n += 1;
            }
            last = t;
        }
    }
    n as f32 * FS / (last - first.unwrap())
}

/// Power of `x` at `f` relative to its whole power (Goertzel, Hann window).
fn fundamental_share(x: &[f32], f: f32) -> f32 {
    let n = x.len();
    let w = |i: usize| 0.5 - 0.5 * (2.0 * std::f32::consts::PI * i as f32 / n as f32).cos();
    let k = 2.0 * (2.0 * std::f64::consts::PI * f64::from(f) / f64::from(FS)).cos();
    let (mut s1, mut s2) = (0.0f64, 0.0f64);
    let mut total = 0.0f64;
    for (i, &v) in x.iter().enumerate() {
        let v = f64::from(v * w(i));
        total += v * v;
        let s0 = v + k * s1 - s2;
        s2 = s1;
        s1 = s0;
    }
    let p = s1 * s1 + s2 * s2 - k * s1 * s2;
    // A windowed sinusoid's bin power: (A·n/4)²; its whole power: A²·n·3/16.
    (p / (n as f64 * n as f64 / 16.0) / (total / (n as f64 * 3.0 / 16.0))) as f32
}

#[test]
fn the_initialized_panel_plus_trigger_gives_a_decaying_sine() {
    let mut e = engine();
    let before = render(&mut e, 0.2);
    assert!(
        peak(&before) < 1e-4,
        "silent before the trigger: {}",
        peak(&before)
    );
    trigger(&mut e);
    let x = render(&mut e, 0.5);
    let ms = |a: f32, b: f32| &x[(a * FS / 1000.0) as usize..(b * FS / 1000.0) as usize];
    let p0 = peak(ms(0.0, 10.0));
    assert!(p0 > 0.2 && p0 < 0.9, "the hit: {p0}");
    // EG2 at 2.5: about 50 ms to 10 % (D-116 row 19).
    assert!(
        peak(ms(150.0, 250.0)) < 0.02 * p0,
        "it decays: {}",
        peak(ms(150.0, 250.0))
    );
    // A long decay to measure the pitch and the shape.
    e.set("eg2_decay", 10.0);
    trigger(&mut e);
    let x = render(&mut e, 0.5);
    let f = freq(&x[2400..]);
    let want = map::VCO_HZ.at(5.0);
    assert!((f / want - 1.0).abs() < 0.005, "{f} Hz vs {want}");
    assert!(fundamental_share(&x[2400..21600], want) > 0.98, "a sine");
}

/// One routing's output (RMS, fundamental share) at BLEND `blend`, from a 1 kHz sine.
fn routed(order: f32, blend: f32, fold: f32, cutoff: f32) -> (f32, f32) {
    let mut e = engine();
    let k = 10.0 * (1000.0f32 / 20.0).ln() / 250.0f32.ln();
    for (id, v) in [
        ("vco_freq", k),
        ("order", order),
        ("blend", blend),
        ("fold", fold),
        ("cutoff", cutoff),
        ("eg2_decay", 10.0),
    ] {
        e.set(id, v);
    }
    e.settle(0.05);
    trigger(&mut e);
    let x = render(&mut e, 0.25);
    let x = &x[2400..];
    (rms(x), fundamental_share(x, map::VCO_HZ.at(k)))
}

#[test]
fn order_sets_where_the_filter_and_the_folder_sit() {
    // ORDER: 0 VCW→VCF, 1 PARALLEL, 2 VCF→VCW. BLEND 0 hears the VCW path, 10 the VCF path.
    // A low cutoff (about 50 Hz): the filter's presence shows as a quiet output.
    let quiet = |order: f32, blend: f32| {
        let (open, _) = routed(order, blend, 0.0, 10.0);
        let (low, _) = routed(order, blend, 0.0, 1.3);
        low < 0.05 * open
    };
    // Full FOLD with the filter open: the folder's presence shows as harmonics.
    let folded = |order: f32, blend: f32| routed(order, blend, 10.0, 10.0).1 < 0.5;
    // PARALLEL: the VCW path is the folder alone, the VCF path the filter alone.
    assert!(!quiet(1.0, 0.0) && folded(1.0, 0.0), "parallel, VCW path");
    assert!(quiet(1.0, 10.0) && !folded(1.0, 10.0), "parallel, VCF path");
    // VCW→VCF: the VCF path is folded then filtered; the VCW path is folded only.
    assert!(!quiet(0.0, 0.0) && folded(0.0, 0.0), "VCW→VCF, VCW path");
    assert!(quiet(0.0, 10.0) && folded(0.0, 10.0), "VCW→VCF, VCF path");
    // VCF→VCW: the VCW path is filtered then folded; the VCF path is filtered only.
    assert!(quiet(2.0, 0.0) && folded(2.0, 0.0), "VCF→VCW, VCW path");
    assert!(quiet(2.0, 10.0) && !folded(2.0, 10.0), "VCF→VCW, VCF path");
}

#[test]
fn a_midi_note_triggers_while_stopped() {
    let mut e = engine();
    Instrument::note_on(&mut e, 60, 100);
    let x = render(&mut e, 0.02);
    assert!(peak(&x) > 0.2, "a note triggers: {}", peak(&x));
    let _ = render(&mut e, 0.5);
    Instrument::note_off(&mut e, 60);
    // While RUN is on, notes transpose (W3) and do not trigger.
    e.set("run", 1.0);
    Instrument::note_on(&mut e, 62, 100);
    let x = render(&mut e, 0.02);
    assert!(peak(&x) < 1e-3, "no trigger while running: {}", peak(&x));
}

#[test]
fn envelopes_follow_the_trigger_and_show_as_indicators() {
    let mut e = engine();
    trigger(&mut e);
    let (eg1, eg2) = e.eg_volts();
    assert!(eg1 > 7.0 && eg2 > 7.0, "both EGs near 8 V: {eg1} {eg2}");
    let _ = render(&mut e, 0.5);
    assert!(Instrument::indicator(&e, 0) < 0.1 && Instrument::indicator(&e, 1) < 0.1);
}

#[test]
fn renders_are_reproducible_per_seed() {
    let go = |seed: u64| {
        let mut e = Engine::new(FS, seed);
        for (id, v) in [
            ("noise_level", 6.0),
            ("mod_vco_level", 4.0),
            ("ring_level", 3.0),
            ("fm_amt", 3.0),
        ] {
            e.set(id, v);
        }
        e.settle(0.05);
        trigger(&mut e);
        render(&mut e, 0.2)
    };
    assert_eq!(go(3), go(3));
    assert_ne!(go(3), go(4));
}

/// W2.7a (D-127): the VCW path stays inside the VCA jack's ±5 V [WM p.40] at every FOLD;
/// at FOLD 0 a 5 V sine passes as before (4.86 V, D-116 row 10).
#[test]
fn the_folded_path_stays_within_the_jack_range() {
    let path_peak = |fold: f32| {
        let mut e = engine();
        for (id, v) in [
            ("blend", 0.0),
            ("fold", fold),
            ("volume", 10.0),
            ("eg2_decay", 10.0),
        ] {
            e.set(id, v);
        }
        e.settle(0.05);
        trigger(&mut e);
        // Volts at the VCA jack: OUT_PER_V full scale per volt.
        peak(&render(&mut e, 0.2)[2400..]) / whisk::engine::OUT_PER_V
    };
    let clean = path_peak(0.0);
    // 4.86 V less EG2's slow decay over the window (a few per cent).
    assert!(clean > 4.6 && clean < 4.9, "FOLD 0: {clean} V");
    for fold in [2.5, 5.0, 7.5, 10.0] {
        let v = path_peak(fold);
        // The stage stops at 5 V; read at the output, the 4x decimator's band-limiting
        // overshoots a flattened top by a few per cent (5.11 V measured at FOLD 10).
        assert!(v > 4.5 && v <= 5.2, "FOLD {fold}: {v} V");
    }
}

#[test]
fn the_pitch_ceiling_stays_below_the_voices_nyquist() {
    // W2.8a: 20 kHz (D-126), or 0.45 of the oversampled rate where that is lower: at an
    // 8 kHz host the 4x voice runs at 32 kHz, Nyquist 16 kHz.
    for (fs, os) in [
        (8_000.0f32, 4.0f32),
        (11_025.0, 4.0),
        (44_100.0, 4.0),
        (96_000.0, 2.0),
        (192_000.0, 1.0),
    ] {
        let e = Engine::new(fs, 1);
        let ceiling = e.pitch_ceiling_hz();
        assert!(ceiling <= 0.45 * fs * os + 0.01, "{fs}: {ceiling}");
        assert!(
            ceiling <= whisk::engine::PITCH_CEILING_HZ,
            "{fs}: {ceiling}"
        );
        if fs >= 44_100.0 {
            assert_eq!(ceiling, whisk::engine::PITCH_CEILING_HZ, "{fs}");
        }
    }
    // The ceiling holds with EG1 pushing the VCO 8 octaves above its top: every sample
    // finite and the output bounded at 8 kHz.
    let mut e = Engine::new(8_000.0, 1);
    for (id, v) in [
        ("vco_freq", 10.0),
        ("vco_eg1_amt", 10.0),
        ("eg1_decay", 10.0),
        ("volume", 10.0),
    ] {
        e.set(id, v);
    }
    e.set("trigger", 1.0);
    let mut x = vec![0.0f32; 4_000];
    for c in x.chunks_mut(128) {
        e.process(c);
    }
    assert!(x.iter().all(|v| v.is_finite() && v.abs() <= 1.0));
}
