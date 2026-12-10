//! P0.4: the render CLI turns patch JSON + events JSON into a WAV and a metrics JSON.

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

fn run(args: &[&std::ffi::OsStr]) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_render"))
        .args(args)
        .output()
        .expect("render binary runs")
}

#[test]
fn renders_silent_wav_with_correct_header_and_length() {
    let patch = write("patch.json", r#"{ "version": 1 }"#);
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
    assert!(reader.samples::<f32>().all(|s| s.unwrap() == 0.0));

    let m: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&metrics).expect("metrics written")).unwrap();
    assert_eq!(m["sample_rate"], 44_100);
    assert_eq!(m["frames"], 66_150);
    assert_eq!(m["peak"], 0.0);
    assert_eq!(m["non_finite"], 0);
}

#[test]
fn default_sample_rate_is_48k() {
    let patch = write("p48.json", "{}");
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
    let patch = write("pbad.json", "{}");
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
