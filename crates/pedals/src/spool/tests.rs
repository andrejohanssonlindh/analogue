//! FXboard's SPOOL tests (refs/fxboard engine/src/nodes/spool.rs), ported: the same
//! signals, lengths and bounds, with notes through the kit's note calls. FXboard's channel
//! filter is the desk's (the item's MIDI channel: web/tests/desk-spool-audio.spec.ts).
//! Then the port's own: a capture reads out through the sample, a library sample loads
//! back in, ROOT's choices, CLEAR, notes with nothing held, and the bypass.

use super::*;
use crate::Pedal;
use kit::Instrument;

const SR: f32 = 48000.0;

fn new() -> Effect {
    Effect::new(SR, 0).unwrap()
}

/// Control `id`'s index.
fn ctl(id: &str) -> usize {
    params::PATCH_CONTROLS
        .iter()
        .position(|c| c.id == id)
        .unwrap()
}

/// Set a control by its id, in panel units.
fn set(s: &mut Effect, id: &str, v: f32) {
    s.set(ctl(id), v);
}

/// Panel value for `x` on an exponential knob from `lo` to `hi`.
fn exp_at((lo, hi): (f32, f32), x: f32) -> f32 {
    libm::logf(x / lo) / libm::logf(hi / lo)
}

/// Run `secs` of audio, feeding `input(t)`; `before` runs first (notes). Returns the left output.
fn run(
    s: &mut Effect,
    secs: f32,
    input: impl Fn(usize) -> f32,
    before: impl FnOnce(&mut Effect),
) -> Vec<f32> {
    before(s);
    let total = (secs * SR) as usize;
    let mut out = vec![];
    let mut done = 0;
    while done < total {
        let n = (total - done).min(128);
        let inp: Vec<f32> = (0..n).map(|i| input(done + i)).collect();
        let (mut a, mut b) = (vec![0.0; n], vec![0.0; n]);
        s.process([&inp, &inp], [&mut a, &mut b]);
        out.extend_from_slice(&a);
        done += n;
    }
    out
}

fn sine(f: f32) -> impl Fn(usize) -> f32 {
    move |i| 0.5 * libm::sinf(core::f32::consts::TAU * f * i as f32 / SR)
}

/// Frequency from zero crossings (good enough for a clean tone).
fn freq(x: &[f32]) -> f32 {
    let c = x.windows(2).filter(|w| w[0] <= 0.0 && w[1] > 0.0).count();
    c as f32 / (x.len() as f32 / SR)
}

fn rms(x: &[f32]) -> f32 {
    libm::sqrtf(x.iter().map(|v| v * v).sum::<f32>() / x.len().max(1) as f32)
}

/// One second of a sine at `f` captured as the held sound.
fn held(f: f32) -> Effect {
    let mut s = new();
    set(&mut s, "length", exp_at(LENGTH, 1.0));
    run(&mut s, 1.2, sine(f), |_| {});
    s.action(0);
    s
}

#[test]
fn notes_change_pitch_not_length() {
    for (note, want) in [(60u8, 220.0f32), (72, 440.0), (67, 329.6)] {
        let mut s = held(220.0);
        let out = run(&mut s, 0.6, |_| 0.0, |s| s.note_on(note, 100));
        let f = freq(&out[(0.1 * SR) as usize..]);
        assert!(
            (f - want).abs() / want < 0.03,
            "note {note}: {f} Hz, wanted {want}"
        );
    }
}

/// The length half of FXboard's test name, measured (verifier DK5): a note's pitch does
/// not move its playhead faster; SPEED does.
#[test]
fn a_note_s_pitch_leaves_the_playhead_alone_and_speed_moves_it() {
    let head = |note: u8, speed: f32| {
        let mut s = held(220.0);
        set(&mut s, "speed", speed);
        run(&mut s, 0.3, |_| 0.0, |s| s.note_on(note, 100));
        s.indicator(4)
    };
    let (low, high) = (head(36, 1.0), head(84, 1.0));
    // 0.3 s into a 1 s sound at SPEED 1, whatever the note (to a block: 128 / 48000).
    assert!((low - 0.3).abs() < 0.003, "{low}");
    assert_eq!(low, high, "the note moved the playhead");
    let half = head(60, 0.5);
    assert!((half - 0.15).abs() < 0.003, "{half}");
}

#[test]
fn speed_zero_freezes_and_note_off_releases() {
    let mut s = held(220.0);
    set(&mut s, "speed", 0.0);
    set(&mut s, "release", exp_at(RELEASE, 0.05));
    let out = run(&mut s, 0.5, |_| 0.0, |s| s.note_on(60, 127));
    assert!(rms(&out[(0.2 * SR) as usize..]) > 0.1, "frozen note silent");
    let tail = run(&mut s, 0.5, |_| 0.0, |s| s.note_off(60));
    assert!(
        rms(&tail[(0.3 * SR) as usize..]) < 1e-3,
        "note didn't release"
    );
    assert_eq!(s.indicator(0), 0.0, "voices still active");
}

#[test]
fn live_mode_pitches_the_input() {
    let mut s = new();
    set(&mut s, "source", 1.0);
    set(&mut s, "mix", 1.0);
    run(&mut s, 0.3, sine(220.0), |_| {});
    let out = run(&mut s, 0.8, sine(220.0), |s| s.note_on(72, 100));
    let f = freq(&out[(0.2 * SR) as usize..]);
    assert!((f - 440.0).abs() < 15.0, "live octave up gave {f} Hz");
}

#[test]
fn capture_hands_out_a_copy_to_save() {
    let s = held(220.0);
    let ([l, r], rate) = s.sample(0).expect("capture copy");
    assert_eq!(l.len(), SR as usize);
    assert_eq!(rate, SR);
    assert_eq!(s.indicator(5), 1.0, "captures");
    assert_eq!(s.indicator(6), SR, "frames");
    // The last second of the input, as it came in (1.2 s fed, so from 0.2 s).
    let src = sine(220.0);
    let off = (0.2 * SR) as usize;
    for i in (0..l.len()).step_by(997) {
        assert_eq!(l[i], src(off + i), "frame {i}");
        assert_eq!(r[i], l[i]);
    }
}

// FXboard's fifth test, channel_filter_ignores_other_channels, is the desk's own: an
// item's MIDI channel picks what reaches its engine (desk-spool-audio.spec.ts).

#[test]
fn a_library_sample_loads_through_the_room_and_plays() {
    let mut s = new();
    // Nothing held: notes are ignored, the output is the dry input times (1 - MIX) = 0.
    let out = run(&mut s, 0.2, sine(220.0), |s| s.note_on(60, 100));
    assert_eq!(s.indicator(0), 0.0, "a note with nothing held");
    assert!(rms(&out) < 1e-6);
    let n = SR as usize / 2;
    let src = sine(330.0);
    {
        let [l, r] = s.sample_room(0, n).expect("room");
        for i in 0..n {
            l[i] = src(i);
            r[i] = src(i);
        }
    }
    s.sample_loaded(0, n, SR);
    assert_eq!(s.held(), n);
    assert_eq!(s.indicator(2), 0.5);
    let ([l, _], _) = s.sample(0).unwrap();
    assert_eq!(l[123], src(123));
    let out = run(&mut s, 0.6, |_| 0.0, |s| s.note_on(60, 100));
    let f = freq(&out[(0.1 * SR) as usize..]);
    assert!((f - 330.0).abs() / 330.0 < 0.03, "{f} Hz");
    // Too long for the buffer: no room; too short: ignored, the sound stays.
    assert!(s.sample_room(0, capacity(SR) + 1).is_none());
    assert!(s.sample_room(1, 100).is_none());
    s.sample_room(0, 32).unwrap();
    s.sample_loaded(0, 32, SR);
    assert_eq!(s.held(), n);
}

#[test]
fn root_is_a_note_and_clear_empties_the_sound() {
    let mut s = held(220.0);
    // ROOT's choices start at C1 (24): C3 (48) as the root plays the sound an octave up
    // at C4 (at the default root, C4, it plays at 220 Hz).
    set(&mut s, "root", 48.0 - 24.0);
    let out = run(&mut s, 0.6, |_| 0.0, |s| s.note_on(60, 100));
    let want = 440.0;
    let f = freq(&out[(0.1 * SR) as usize..]);
    assert!((f - want).abs() / want < 0.03, "{f} Hz, wanted {want}");
    assert_eq!(s.indicator(3), 60.0, "last note");
    assert!(s.indicator(4) >= 0.0, "playhead");
    s.action(1);
    assert_eq!(s.held(), 0);
    assert!(s.sample(0).is_none());
    assert_eq!(s.indicator(0), 0.0);
    assert_eq!(s.indicator(4), -1.0);
    let out = run(&mut s, 0.2, |_| 0.0, |s| s.note_on(60, 100));
    assert!(rms(&out) < 1e-6);
}

#[test]
fn eight_voices_then_the_oldest_is_taken() {
    let mut s = held(220.0);
    for n in 0..8 {
        s.note_on(48 + n, 100);
    }
    run(&mut s, 0.05, |_| 0.0, |_| {});
    assert_eq!(s.indicator(0), 8.0);
    s.note_on(70, 100);
    run(&mut s, 0.05, |_| 0.0, |_| {});
    assert_eq!(s.indicator(0), 8.0);
    assert_eq!(s.indicator(3), 70.0);
}

#[test]
fn notes_reach_the_pedal_through_the_kit_and_bypass_passes_the_input() {
    let mut e = Spool::new(SR, 0).unwrap();
    let n = <Spool as Instrument>::param_count();
    let find = |name: &str| {
        (0..n)
            .find(|&i| <Spool as Instrument>::param_id(i) == Some(name))
            .unwrap()
    };
    // A capture of a sine, then a note through the kit.
    let src = sine(220.0);
    let mut t = 0;
    let mut block = |e: &mut Spool| {
        let inp: Vec<f32> = (0..128).map(|i| src(t + i)).collect();
        t += 128;
        let (mut l, mut r) = ([0.0f32; 128], [0.0f32; 128]);
        e.process_audio([&inp, &inp], [&mut l, &mut r]);
        (inp, l)
    };
    for _ in 0..(SR as usize * 5 / 2 / 128) {
        block(&mut e);
    }
    e.set(find("capture"), 1.0);
    Instrument::note_on(&mut e, 60, 100);
    let mut wet = 0.0;
    for _ in 0..100 {
        let (_, l) = block(&mut e);
        wet += l.iter().map(|v| v * v).sum::<f32>();
    }
    assert!(wet > 1.0, "a note through the kit is silent");
    assert_eq!(e.indicator(0), 1.0);
    Instrument::note_off(&mut e, 60);
    // Bypassed: the input bit for bit.
    e.set(find("bypass"), 1.0);
    for _ in 0..10 {
        block(&mut e);
    }
    let (inp, l) = block(&mut e);
    assert_eq!(inp.as_slice(), &l[..]);
}
