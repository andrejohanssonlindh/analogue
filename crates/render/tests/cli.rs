//! P0.4, P9.1: the render CLI turns patch JSON + events JSON into a WAV and a metrics JSON.

use std::path::PathBuf;
use std::process::Command;

fn scratch(name: &str) -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("render-cli");
    std::fs::create_dir_all(&dir).unwrap();
    dir.join(name)
}

fn write(name: &str, body: &str) -> PathBuf {
    let p = scratch(name);
    std::fs::write(&p, body).unwrap();
    p
}

/// The init patch with some params changed (JSON fragments).
fn patch(changes: &[(&str, &str)]) -> String {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../spec/init_patch.json");
    let mut v: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    for (id, x) in changes {
        v["params"][*id] = serde_json::from_str(x).unwrap();
    }
    v.to_string()
}

fn run(args: &[&std::ffi::OsStr]) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_render"))
        .args(args)
        .output()
        .expect("render binary runs")
}

#[test]
fn renders_wav_with_correct_header_and_length() {
    let patch = write("patch.json", &patch(&[]));
    let events = write(
        "events.json",
        r#"{ "duration_s": 1.5, "events": [
              { "t": 0.0, "type": "note_on", "note": 60, "velocity": 100 },
              { "t": 1.0, "type": "note_off", "note": 60 } ] }"#,
    );
    let out = scratch("out.wav");
    let metrics = scratch("out.metrics.json");
    let _ = std::fs::remove_file(&out);
    let _ = std::fs::remove_file(&metrics);

    let o = run(&[
        "--patch".as_ref(),
        patch.as_os_str(),
        "--events".as_ref(),
        events.as_os_str(),
        "--out".as_ref(),
        out.as_os_str(),
        "--sample-rate".as_ref(),
        "44100".as_ref(),
    ]);
    assert!(
        o.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&o.stderr)
    );

    let mut reader = hound::WavReader::open(&out).expect("valid WAV");
    let spec = reader.spec();
    assert_eq!(spec.sample_rate, 44_100);
    assert_eq!(spec.channels, 1);
    assert_eq!(spec.sample_format, hound::SampleFormat::Float);
    assert_eq!(spec.bits_per_sample, 32);
    assert_eq!(reader.duration(), 66_150); // 1.5 s * 44.1 kHz
    let x: Vec<f32> = reader.samples::<f32>().map(|s| s.unwrap()).collect();
    assert!(x.iter().all(|v| v.is_finite() && v.abs() < 1.0));
    // The note sounds (0..1 s) and is gone after its release.
    let rms = |s: &[f32]| (s.iter().map(|v| v * v).sum::<f32>() / s.len() as f32).sqrt();
    assert!(rms(&x[4_410..44_100]) > 0.01);
    assert!(rms(&x[50_000..]) < 1e-3);

    let m: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&metrics).expect("metrics written")).unwrap();
    assert_eq!(m["sample_rate"], 44_100);
    assert_eq!(m["frames"], 66_150);
    assert!(m["peak"].as_f64().unwrap() > 0.01);
    assert_eq!(m["non_finite"], 0);
}

#[test]
fn default_sample_rate_is_48k() {
    let patch = write("p48.json", &patch(&[]));
    let events = write("e48.json", r#"{ "duration_s": 0.25, "events": [] }"#);
    let out = scratch("out48.wav");
    let o = run(&[
        "--patch".as_ref(),
        patch.as_os_str(),
        "--events".as_ref(),
        events.as_os_str(),
        "--out".as_ref(),
        out.as_os_str(),
    ]);
    assert!(
        o.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&o.stderr)
    );
    let reader = hound::WavReader::open(&out).unwrap();
    assert_eq!(reader.spec().sample_rate, 48_000);
    assert_eq!(reader.duration(), 12_000);
}

#[test]
fn rejects_bad_events_with_nonzero_exit() {
    let patch = write("pbad.json", &patch(&[]));
    let events = write("ebad.json", r#"{ "duration_s": -1, "events": [] }"#);
    let out = scratch("bad.wav");
    let o = run(&[
        "--patch".as_ref(),
        patch.as_os_str(),
        "--events".as_ref(),
        events.as_os_str(),
        "--out".as_ref(),
        out.as_os_str(),
    ]);
    assert!(!o.status.success());
    assert!(!String::from_utf8_lossy(&o.stderr).is_empty());
}

#[test]
fn missing_arguments_print_usage() {
    let o = run(&[]);
    assert!(!o.status.success());
    assert!(String::from_utf8_lossy(&o.stderr).contains("--patch"));
}

fn render_rms(name: &str, patch: &str, events: &str) -> Result<f64, String> {
    let patch = write(&format!("{name}.patch.json"), patch);
    let events = write(&format!("{name}.events.json"), events);
    let out = scratch(&format!("{name}.wav"));
    let o = run(&[
        "--patch".as_ref(),
        patch.as_os_str(),
        "--events".as_ref(),
        events.as_os_str(),
        "--out".as_ref(),
        out.as_os_str(),
    ]);
    if !o.status.success() {
        return Err(String::from_utf8_lossy(&o.stderr).into_owned());
    }
    let x: Vec<f32> = hound::WavReader::open(&out)
        .unwrap()
        .samples::<f32>()
        .map(|s| s.unwrap())
        .collect();
    Ok((x.iter().map(|&v| f64::from(v * v)).sum::<f64>() / x.len() as f64).sqrt())
}

const NOTE: &str = r#"{ "duration_s": 0.5, "events": [
    { "t": 0.0, "type": "note_on", "note": 60 } ] }"#;

#[test]
fn patch_params_and_set_events_apply() {
    let open = render_rms("open", &patch(&[("filter_cutoff", "10")]), NOTE).unwrap();
    let shut = render_rms(
        "shut",
        &patch(&[("filter_cutoff", "0"), ("osc_a_saw", "true")]),
        NOTE,
    )
    .unwrap();
    assert!(shut < 0.1 * open, "cutoff 0 rms {shut} vs 10 {open}");
    // The same change as a timed event at t = 0 (knobs are smoothed, D-003, so the note
    // starts 50 ms later).
    let set = render_rms(
        "set",
        &patch(&[]),
        r#"{ "duration_s": 0.5, "events": [
            { "t": 0.0, "type": "set", "id": "filter_cutoff", "value": 0 },
            { "t": 0.05, "type": "note_on", "note": 60 },
            { "t": 0.25, "type": "retune" } ] }"#,
    )
    .unwrap();
    assert!(set < 0.1 * open, "set event rms {set}");
}

#[test]
fn rejects_unknown_controls() {
    let e = render_rms("unk", &patch(&[("cutof", "3")]), NOTE).unwrap_err();
    assert!(e.contains("unknown control id"), "{e}");
    // A file that is not a versioned patch.
    let e = render_rms("old", r#"{ "version": 1 }"#, NOTE).unwrap_err();
    assert!(e.contains("format"), "{e}");
    let e = render_rms(
        "unkev",
        &patch(&[]),
        r#"{ "duration_s": 0.1, "events": [ { "t": 0.0, "type": "set", "id": "nope", "value": 1 } ] }"#,
    )
    .unwrap_err();
    assert!(e.contains("unknown control id"), "{e}");
}

#[test]
fn dump_patch_writes_canonical_form() {
    let p = write(
        "dump_in.json",
        &patch(&[("filter_cutoff", "3.3"), ("unison", "true")]),
    );
    let events = write("dump_ev.json", r#"{ "duration_s": 0.01 }"#);
    let (out, dump) = (scratch("dump.wav"), scratch("dump_out.json"));
    let o = run(&[
        "--patch".as_ref(),
        p.as_os_str(),
        "--events".as_ref(),
        events.as_os_str(),
        "--out".as_ref(),
        out.as_os_str(),
        "--settle-s".as_ref(),
        "0".as_ref(),
        "--dump-patch".as_ref(),
        dump.as_os_str(),
    ]);
    assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
    let v: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&dump).unwrap()).unwrap();
    // 3.3 snaps to code 40 = 3.3333 (D-007).
    assert_eq!(v["params"]["filter_cutoff"], serde_json::json!(3.3333));
    assert_eq!(v["params"]["unison"], serde_json::json!(true));
    assert_eq!(v["format"], "fivefold-patch");
}

/// Render with extra flags; the WAV's samples, or stderr on failure.
fn render_with(name: &str, events: &str, flags: &[&str]) -> Result<Vec<f32>, String> {
    let patch = write(&format!("{name}.patch.json"), &patch(&[]));
    let events = write(&format!("{name}.events.json"), events);
    let out = scratch(&format!("{name}.wav"));
    let mut args: Vec<&std::ffi::OsStr> = vec![
        "--patch".as_ref(),
        patch.as_os_str(),
        "--events".as_ref(),
        events.as_os_str(),
        "--out".as_ref(),
        out.as_os_str(),
        "--settle-s".as_ref(),
        "0.1".as_ref(),
    ];
    args.extend(flags.iter().map(|f| -> &std::ffi::OsStr { f.as_ref() }));
    let o = run(&args);
    if !o.status.success() {
        return Err(String::from_utf8_lossy(&o.stderr).into_owned());
    }
    Ok(hound::WavReader::open(&out)
        .unwrap()
        .samples::<f32>()
        .map(|s| s.unwrap())
        .collect())
}

#[test]
fn generic_settings_and_actions_match_the_shorthands() {
    // K0.2: --setting name=value is the same as the shorthand flag.
    let a = render_with(
        "sh1",
        NOTE,
        &["--voices", "1", "--quality", "2", "--a4", "415"],
    )
    .unwrap();
    let b = render_with(
        "sh2",
        NOTE,
        &[
            "--setting",
            "voices=1",
            "--setting",
            "quality=2",
            "--setting",
            "a4_hz=415",
        ],
    )
    .unwrap();
    assert_eq!(a, b);
    // An "action" event is the same as the "retune" shorthand.
    let ev = |kind: &str| {
        format!(
            r#"{{ "duration_s": 0.3, "events": [ {{ "t": 0.0, "type": "note_on", "note": 60 }},
                 {{ "t": 0.1, {kind} }} ] }}"#
        )
    };
    let r1 = render_with("act1", &ev(r#""type": "retune""#), &[]).unwrap();
    let r2 = render_with("act2", &ev(r#""type": "action", "id": "retune""#), &[]).unwrap();
    assert_eq!(r1, r2);
}

#[test]
fn rejects_unknown_instruments_settings_and_out_of_range_values() {
    let e = render_with("bad1", NOTE, &["--instrument", "nope"]).unwrap_err();
    assert!(
        e.contains("unknown instrument") && e.contains("fivefold"),
        "{e}"
    );
    let e = render_with("bad2", NOTE, &["--setting", "colour=1"]).unwrap_err();
    assert!(e.contains("no setting"), "{e}");
    let e = render_with("bad3", NOTE, &["--voices", "11"]).unwrap_err();
    assert!(e.contains("out of range"), "{e}");
    // Integer and two-choice settings are checked strictly, and errors name the setting.
    for (i, bad) in ["voices=2.5", "quality=3", "stepped=0.5", "midi_channel=3.7"]
        .iter()
        .enumerate()
    {
        let e = render_with(&format!("bad3{i}"), NOTE, &["--setting", bad]).unwrap_err();
        let name = bad.split('=').next().unwrap();
        assert!(
            e.contains("not one of the steps") && e.contains(name),
            "{e}"
        );
    }
    let e = render_with("bad3x", NOTE, &["--setting", "voices=0"]).unwrap_err();
    assert!(e.contains("voices=0") && e.contains("out of range"), "{e}");
    let ev = r#"{ "duration_s": 0.1, "events": [ { "t": 0.0, "type": "action", "id": "filter_cutoff" } ] }"#;
    let e = render_with("bad4", ev, &[]).unwrap_err();
    assert!(e.contains("no action"), "{e}");
    let ev = r#"{ "duration_s": 0.1, "events": [ { "t": 0.0, "type": "set", "id": "retune", "value": 1 } ] }"#;
    let e = render_with("bad5", ev, &[]).unwrap_err();
    assert!(e.contains("retune is an action"), "{e}");
}

/// K2.4: the CLI renders Kettle: silence before a hit, a decaying hit after a note-on
/// and after the TRIGGER action; Fivefold's patch format is refused.
#[test]
fn renders_a_kettle_hit() {
    let init = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../spec/kettle/init_patch.json"
    );
    let ev = r#"{ "duration_s": 2.0, "events": [
        { "t": 0.25, "type": "note_on", "note": 48, "velocity": 127 },
        { "t": 1.25, "type": "action", "id": "trigger" } ] }"#;
    let events = write("kettle.events.json", ev);
    let out = scratch("kettle.wav");
    let o = run(&[
        "--instrument".as_ref(),
        "kettle".as_ref(),
        "--patch".as_ref(),
        init.as_ref(),
        "--events".as_ref(),
        events.as_os_str(),
        "--out".as_ref(),
        out.as_os_str(),
    ]);
    assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
    let x: Vec<f32> = hound::WavReader::open(&out)
        .unwrap()
        .samples::<f32>()
        .map(|s| s.unwrap())
        .collect();
    let sr = 48_000usize;
    let peak = |a: usize, b: usize| x[a..b].iter().fold(0.0f32, |m, v| m.max(v.abs()));
    assert!(peak(0, sr / 5) < 1e-6, "sound before the hit");
    let (h1, h2) = (peak(sr / 4, sr / 2), peak(5 * sr / 4, 3 * sr / 2));
    assert!(h1 > 0.05 && h2 > 0.05, "hits {h1} {h2}");
    assert!(
        peak(sr + sr / 5, 5 * sr / 4) < 0.1 * h1,
        "first hit has not decayed"
    );

    let fivefold = concat!(env!("CARGO_MANIFEST_DIR"), "/../../spec/init_patch.json");
    let o = run(&[
        "--instrument".as_ref(),
        "kettle".as_ref(),
        "--patch".as_ref(),
        fivefold.as_ref(),
        "--events".as_ref(),
        events.as_os_str(),
        "--out".as_ref(),
        out.as_os_str(),
    ]);
    assert!(!o.status.success());
}

#[test]
fn kettle_follows_midi_clock_events() {
    let init = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../spec/kettle/init_patch.json"
    );
    // START at 0.25 s, then a 1/4-note SCALE (24 ticks): one step at the first tick only.
    let mut evs = vec![
        r#"{ "t": 0.0, "type": "set", "id": "clock_scale", "value": 0 }"#.to_string(),
        r#"{ "t": 0.25, "type": "midi", "status": 250 }"#.to_string(),
    ];
    for k in 0..20 {
        evs.push(format!(
            r#"{{ "t": {}, "type": "midi", "status": 248 }}"#,
            0.25 + 0.05 * f64::from(k)
        ));
    }
    let ev = format!(r#"{{ "duration_s": 1.5, "events": [{}] }}"#, evs.join(","));
    let events = write("kettle.midi.events.json", &ev);
    let out = scratch("kettle.midi.wav");
    let args = |extra: &str| {
        vec![
            "--instrument".to_string(),
            "kettle".into(),
            "--patch".into(),
            init.into(),
            "--events".into(),
            events.to_string_lossy().into_owned(),
            "--out".into(),
            out.to_string_lossy().into_owned(),
            "--setting".into(),
            extra.into(),
        ]
    };
    let peak_after = |a: f64| {
        let x: Vec<f32> = hound::WavReader::open(&out)
            .unwrap()
            .samples::<f32>()
            .map(|s| s.unwrap())
            .collect();
        let i = (a * 48_000.0) as usize;
        x[i..].iter().fold(0.0f32, |m, v| m.max(v.abs()))
    };
    let o = run_strings(&args("clock_source=1"));
    assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
    assert!(peak_after(0.2) > 0.05, "MIDI clock plays the first step");
    let o = run_strings(&args("clock_source=0"));
    assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
    assert!(peak_after(0.0) < 1e-6, "internal clock source ignores MIDI");

    let bad = write(
        "kettle.badmidi.events.json",
        r#"{ "duration_s": 1.0, "events": [ { "t": 0.0, "type": "midi", "status": 144 } ] }"#,
    );
    let o = run(&[
        "--instrument".as_ref(),
        "kettle".as_ref(),
        "--patch".as_ref(),
        init.as_ref(),
        "--events".as_ref(),
        bad.as_os_str(),
        "--out".as_ref(),
        out.as_os_str(),
    ]);
    assert!(!o.status.success());
    assert!(String::from_utf8_lossy(&o.stderr).contains("needs 2 data bytes"));
}

/// J4 (ABI 8): `midi` events carry channel messages and song position with `data`;
/// an engine that ignores them renders exactly as without them; malformed ones are refused.
#[test]
fn midi_channel_messages_reach_the_engine_and_are_checked() {
    let init = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../spec/kettle/init_patch.json"
    );
    let render = |name: &str, events: &str| {
        let ev = write(
            &format!("kettle.{name}.events.json"),
            &format!(
                r#"{{ "duration_s": 0.5, "events": [ {{ "t": 0.0, "type": "action", "id": "trigger" }}{events} ] }}"#
            ),
        );
        let out = scratch(&format!("kettle.{name}.wav"));
        let o = run(&[
            "--instrument".as_ref(),
            "kettle".as_ref(),
            "--patch".as_ref(),
            init.as_ref(),
            "--events".as_ref(),
            ev.as_os_str(),
            "--out".as_ref(),
            out.as_os_str(),
        ]);
        (o, out)
    };
    let (o, plain) = render("plainmsg", "");
    assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
    let msgs = r#", { "t": 0.1, "type": "midi", "status": 224, "data": [0, 96] },
        { "t": 0.1, "type": "midi", "status": 176, "data": [5, 64] },
        { "t": 0.2, "type": "midi", "status": 192, "data": [3] },
        { "t": 0.2, "type": "midi", "status": 208, "data": [100] },
        { "t": 0.3, "type": "midi", "status": 242, "data": [16, 0] }"#;
    let (o, with) = render("msgs", msgs);
    assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
    assert_eq!(
        std::fs::read(&plain).unwrap(),
        std::fs::read(&with).unwrap(),
        "Kettle ignores them"
    );
    for (bad, why) in [
        (
            r#", { "t": 0.1, "type": "midi", "status": 224, "data": [0] }"#,
            "needs 2 data bytes",
        ),
        (
            r#", { "t": 0.1, "type": "midi", "status": 192, "data": [1, 2] }"#,
            "needs 1 data byte",
        ),
        (
            r#", { "t": 0.1, "type": "midi", "status": 176, "data": [1, 200] }"#,
            "data byte",
        ),
        (
            r#", { "t": 0.1, "type": "midi", "status": 248, "data": [1] }"#,
            "needs 0 data bytes",
        ),
        (
            r#", { "t": 0.1, "type": "midi", "status": 240, "data": [] }"#,
            "not supported",
        ),
    ] {
        let (o, _) = render("badmsg", bad);
        assert!(!o.status.success(), "{bad}");
        let err = String::from_utf8_lossy(&o.stderr);
        assert!(err.contains(why), "{bad}: {err}");
    }
}

fn run_strings(args: &[String]) -> std::process::Output {
    let a: Vec<&std::ffi::OsStr> = args.iter().map(|s| s.as_ref()).collect();
    run(&a)
}

#[test]
fn kettle_cables_in_the_patch_file_take_effect() {
    // Noise only into the mixer; a cable from the PITCH output (0 V) at EXT AUDIO
    // replaces the noise, so the hit is silent.
    let init = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../spec/kettle/init_patch.json"
    );
    let mut p: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(init).unwrap()).unwrap();
    p["params"]["vco1_level"] = serde_json::json!(0.0);
    p["params"]["noise_level"] = serde_json::json!(10.0);
    let ev = write(
        "kettle.cable.events.json",
        r#"{ "duration_s": 0.5, "events": [ { "t": 0.1, "type": "action", "id": "trigger" } ] }"#,
    );
    let peak = |patch: &serde_json::Value, name: &str| {
        let pf = write(name, &patch.to_string());
        let out = scratch(&format!("{name}.wav"));
        let dump = scratch(&format!("{name}.dump.json"));
        let o = run(&[
            "--instrument".as_ref(),
            "kettle".as_ref(),
            "--patch".as_ref(),
            pf.as_os_str(),
            "--events".as_ref(),
            ev.as_os_str(),
            "--out".as_ref(),
            out.as_os_str(),
            "--dump-patch".as_ref(),
            dump.as_os_str(),
        ]);
        assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
        let d: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(&dump).unwrap()).unwrap();
        assert_eq!(d["cables"], patch["cables"], "cables survive --dump-patch");
        hound::WavReader::open(&out)
            .unwrap()
            .samples::<f32>()
            .map(|s| s.unwrap().abs())
            .fold(0.0f32, f32::max)
    };
    assert!(peak(&p, "kettle.nocable.json") > 0.05);
    p["cables"] = serde_json::json!({ "in_ext_audio": "out_pitch" });
    assert!(peak(&p, "kettle.cable.json") < 1e-4);
}

/// S2.6: the CLI renders Skillet: silence before a note, the note while held, a release
/// after the note-off; a pitch bend reaches `midi_message` (J13).
#[test]
fn renders_a_skillet_note_and_a_bend() {
    let init = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../spec/skillet/init_patch.json"
    );
    let ev = r#"{ "duration_s": 1.5, "events": [
        { "t": 0.0, "type": "set", "id": "volume", "value": 10 },
        { "t": 0.0, "type": "set", "id": "vcf_cutoff", "value": 7 },
        { "t": 0.25, "type": "note_on", "note": 57, "velocity": 100 },
        { "t": 0.6, "type": "midi", "status": 224, "data": [0, 127] },
        { "t": 1.0, "type": "note_off", "note": 57 } ] }"#;
    let events = write("skillet.events.json", ev);
    let out = scratch("skillet.wav");
    let o = run(&[
        "--instrument".as_ref(),
        "skillet".as_ref(),
        "--patch".as_ref(),
        init.as_ref(),
        "--events".as_ref(),
        events.as_os_str(),
        "--out".as_ref(),
        out.as_os_str(),
    ]);
    assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
    let x: Vec<f32> = hound::WavReader::open(&out)
        .unwrap()
        .samples::<f32>()
        .map(|s| s.unwrap())
        .collect();
    let sr = 48_000usize;
    let peak = |a: usize, b: usize| x[a..b].iter().fold(0.0f32, |m, v| m.max(v.abs()));
    assert!(peak(0, sr / 5) < 1e-5, "sound before the note");
    assert!(peak(sr / 2, 3 * sr / 5) > 0.05, "the held note");
    assert!(peak(13 * sr / 10, 3 * sr / 2) < 1e-3, "no release");
    // The bend (up an octave at 0.6 s): the zero crossings double.
    let rate = |a: usize, b: usize| {
        x[a..b]
            .windows(2)
            .filter(|w| w[0] < 0.0 && w[1] >= 0.0)
            .count() as f64
            / ((b - a) as f64 / sr as f64)
    };
    let (before, after) = (rate(2 * sr / 5, 3 * sr / 5), rate(7 * sr / 10, 9 * sr / 10));
    assert!(
        (after / before - 2.0).abs() < 0.1,
        "bend: {before} -> {after} crossings/s"
    );
}

/// S3.10: Skillet's setup settings by name, each at a value other than its default;
/// out of range, off the steps, and a PPQN the setup page does not list are refused.
#[test]
fn skillet_setup_settings_are_strict() {
    let init = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../spec/skillet/init_patch.json"
    );
    let ev = r#"{ "duration_s": 0.05, "events": [ { "t": 0.0, "type": "note_on", "note": 60 } ] }"#;
    let events = write("skillet.settings.events.json", ev);
    let go = |name: &str, flags: &[&str]| -> Result<(), String> {
        let out = scratch(&format!("skillet.settings.{name}.wav"));
        let mut args: Vec<&std::ffi::OsStr> = vec![
            "--instrument".as_ref(),
            "skillet".as_ref(),
            "--patch".as_ref(),
            init.as_ref(),
            "--events".as_ref(),
            events.as_os_str(),
            "--out".as_ref(),
            out.as_os_str(),
            "--settle-s".as_ref(),
            "0".as_ref(),
        ];
        args.extend(flags.iter().map(|f| -> &std::ffi::OsStr { f.as_ref() }));
        let o = run(&args);
        if o.status.success() {
            Ok(())
        } else {
            Err(String::from_utf8_lossy(&o.stderr).into_owned())
        }
    };
    let good = [
        "midi_channel=16",
        "follow_midi_clock=0",
        "follow_midi_start_stop=0",
        "tempo_jack_mode=3",
        "clock_in_ppqn=24",
        "tempo_jack_unipolar=1",
        "delay_pattern_change=0",
        "load_saved_timing=0",
        "save_mode=2",
        "assign_source=15",
        "clock_out_ppqn=48",
        "clock_out_swing=0",
        "accent_out_cv_only=1",
    ];
    for (i, g) in good.iter().enumerate() {
        go(&format!("ok{i}"), &["--setting", g]).unwrap_or_else(|e| panic!("{g}: {e}"));
    }
    for (i, (bad, why)) in [
        ("assign_source=16", "out of range"),
        ("save_mode=3", "out of range"),
        ("tempo_jack_mode=1.5", "not one of the steps"),
        ("clock_in_ppqn=20", "not one of the values"),
        ("clock_out_ppqn=15", "not one of the values"),
    ]
    .iter()
    .enumerate()
    {
        let e = go(&format!("bad{i}"), &["--setting", bad]).unwrap_err();
        assert!(e.contains(why) && e.contains(bad), "{bad}: {e}");
    }
}

/// C2.7: the CLI renders Colander: silence before a note, the held note (VOLUME raised
/// from the init patch's 0) and its decay after the note-off; fine tune by name.
#[test]
fn renders_a_colander_held_note() {
    let init = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../spec/colander/init_patch.json"
    );
    let ev = r#"{ "duration_s": 2.5, "events": [
        { "t": 0.0, "type": "set", "id": "volume", "value": 10 },
        { "t": 0.25, "type": "note_on", "note": 60, "velocity": 100 },
        { "t": 1.25, "type": "note_off", "note": 60 } ] }"#;
    let events = write("colander.events.json", ev);
    let out = scratch("colander.wav");
    let o = run(&[
        "--instrument".as_ref(),
        "colander".as_ref(),
        "--patch".as_ref(),
        init.as_ref(),
        "--events".as_ref(),
        events.as_os_str(),
        "--out".as_ref(),
        out.as_os_str(),
        "--setting".as_ref(),
        "fine_tune=-20".as_ref(),
    ]);
    assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
    let x: Vec<f32> = hound::WavReader::open(&out)
        .unwrap()
        .samples::<f32>()
        .map(|s| s.unwrap())
        .collect();
    let sr = 48_000usize;
    let peak = |a: usize, b: usize| x[a..b].iter().fold(0.0f32, |m, v| m.max(v.abs()));
    assert!(peak(0, sr / 5) < 1e-5, "sound before the note");
    assert!(peak(sr / 2, sr) > 0.05, "the held note");
    assert!(peak(sr / 2, sr) < 0.9, "below the output's knee");
    assert!(peak(23 * sr / 10, 5 * sr / 2) < 1e-3, "no release");
}

/// W2.6: the CLI renders Whisk: the initialized panel plus TRIGGER gives a decaying sine,
/// silent before the trigger.
#[test]
fn renders_a_whisk_trigger() {
    let init = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../spec/whisk/init_patch.json"
    );
    let ev = r#"{ "duration_s": 1.0, "events": [
        { "t": 0.25, "type": "set", "id": "trigger", "value": 1 },
        { "t": 0.26, "type": "set", "id": "trigger", "value": 0 } ] }"#;
    let events = write("whisk.events.json", ev);
    let out = scratch("whisk.wav");
    let o = run(&[
        "--instrument".as_ref(),
        "whisk".as_ref(),
        "--patch".as_ref(),
        init.as_ref(),
        "--events".as_ref(),
        events.as_os_str(),
        "--out".as_ref(),
        out.as_os_str(),
    ]);
    assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
    let x: Vec<f32> = hound::WavReader::open(&out)
        .unwrap()
        .samples::<f32>()
        .map(|s| s.unwrap())
        .collect();
    let sr = 48_000usize;
    let peak = |a: usize, b: usize| x[a..b].iter().fold(0.0f32, |m, v| m.max(v.abs()));
    assert!(peak(0, sr / 5) < 1e-4, "sound before the trigger");
    let hit = peak(sr / 4, sr / 4 + sr / 50);
    assert!(hit > 0.2 && hit < 0.9, "the hit: {hit}");
    assert!(peak(sr / 2, sr) < 0.02 * hit, "it decays");
}

/// Write a WAV of `channels` interleaved float samples.
fn write_wav(name: &str, channels: u16, rate: u32, samples: &[f32]) -> PathBuf {
    let p = scratch(name);
    let spec = hound::WavSpec {
        channels,
        sample_rate: rate,
        bits_per_sample: 32,
        sample_format: hound::SampleFormat::Float,
    };
    let mut w = hound::WavWriter::create(&p, spec).unwrap();
    for &s in samples {
        w.write_sample(s).unwrap();
    }
    w.finalize().unwrap();
    p
}

fn probe_args<'a>(
    patch: &'a std::path::Path,
    events: &'a std::path::Path,
    out: &'a std::path::Path,
) -> Vec<&'a std::ffi::OsStr> {
    vec![
        "--instrument".as_ref(),
        "probe".as_ref(),
        "--patch".as_ref(),
        patch.as_os_str(),
        "--events".as_ref(),
        events.as_os_str(),
        "--out".as_ref(),
        out.as_os_str(),
    ]
}

/// DK0.1: `--audio-in` feeds a stereo file into an engine with audio in; the probe test
/// engine returns it sample for sample as a stereo file, and pads with silence past
/// the input's end. A mono input plays on both sides.
#[test]
fn audio_in_passes_through_the_probe() {
    let patch = write(
        "probe.patch.json",
        r#"{ "format": "probe-patch", "version": 1, "params": {} }"#,
    );
    // 1000 frames over several blocks, with an event mid-way so blocks split.
    let events = write(
        "probe.events.json",
        r#"{ "duration_s": 0.025, "events": [ { "t": 0.01, "type": "set", "id": "gain", "value": 1 } ] }"#,
    );
    let frames = 1000usize;
    let mut inter = Vec::new();
    for i in 0..frames {
        inter.push(((i * 37) % 101) as f32 / 101.0 - 0.5);
        inter.push(-(((i * 13) % 97) as f32) / 97.0);
    }
    let wav_in = write_wav("probe.in.wav", 2, 48_000, &inter);
    let out = scratch("probe.out.wav");
    let mut args = probe_args(&patch, &events, &out);
    args.extend(["--audio-in".as_ref(), wav_in.as_os_str()]);
    let o = run(&args);
    assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
    let r = hound::WavReader::open(&out).unwrap();
    assert_eq!(r.spec().channels, 2, "a stereo engine writes a stereo file");
    let x: Vec<f32> = r.into_samples::<f32>().map(|s| s.unwrap()).collect();
    assert_eq!(x.len(), 2 * 1200, "0.025 s at 48 kHz, two channels");
    assert_eq!(&x[..2 * frames], &inter[..], "sample for sample");
    assert!(
        x[2 * frames..].iter().all(|&v| v == 0.0),
        "silence after the input"
    );

    // Mono input: both sides.
    let mono: Vec<f32> = (0..frames).map(|i| i as f32 / frames as f32).collect();
    let wav_mono = write_wav("probe.mono.wav", 1, 48_000, &mono);
    let out2 = scratch("probe.out2.wav");
    let mut args = probe_args(&patch, &events, &out2);
    args.extend(["--audio-in".as_ref(), wav_mono.as_os_str()]);
    assert!(run(&args).status.success());
    let y: Vec<f32> = hound::WavReader::open(&out2)
        .unwrap()
        .into_samples::<f32>()
        .map(|s| s.unwrap())
        .collect();
    for i in 0..frames {
        assert_eq!((y[2 * i], y[2 * i + 1]), (mono[i], mono[i]), "frame {i}");
    }
}

#[test]
fn audio_in_is_refused_where_it_cannot_apply() {
    let patch = write(
        "probe2.patch.json",
        r#"{ "format": "probe-patch", "version": 1, "params": {} }"#,
    );
    let events = write("probe2.events.json", r#"{ "duration_s": 0.01 }"#);
    let out = scratch("probe2.out.wav");
    // Another sample rate.
    let wav = write_wav("probe2.44k.wav", 2, 44_100, &[0.0; 20]);
    let mut args = probe_args(&patch, &events, &out);
    args.extend(["--audio-in".as_ref(), wav.as_os_str()]);
    let o = run(&args);
    let e = String::from_utf8_lossy(&o.stderr);
    assert!(!o.status.success() && e.contains("44100"), "{e}");
    // An instrument without audio in.
    let init = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../spec/whisk/init_patch.json"
    );
    let wav = write_wav("probe2.48k.wav", 2, 48_000, &[0.0; 20]);
    let o = run(&[
        "--instrument".as_ref(),
        "whisk".as_ref(),
        "--patch".as_ref(),
        init.as_ref(),
        "--events".as_ref(),
        events.as_os_str(),
        "--out".as_ref(),
        out.as_os_str(),
        "--audio-in".as_ref(),
        wav.as_os_str(),
    ]);
    let e = String::from_utf8_lossy(&o.stderr);
    assert!(!o.status.success() && e.contains("no audio in"), "{e}");
}
