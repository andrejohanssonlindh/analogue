//! Native render CLI: patch JSON + events JSON -> mono 32-bit float WAV + metrics JSON.
//!
//! Events file format:
//! ```json
//! { "duration_s": 2.0,
//!   "events": [ { "t": 0.0, "type": "note_on", "note": 60, "velocity": 100 },
//!               { "t": 0.5, "type": "set", "id": "filter_cutoff", "value": 4.0 },
//!               { "t": 0.9, "type": "retune" },
//!               { "t": 1.0, "type": "note_off", "note": 60 } ] }
//! ```
//! Patch file: the versioned patch format (P9.2, tools/patch_model.py, `patch.rs`), e.g.
//! spec/init_patch.json. Global and performance controls (volume, wheels, ...) are not
//! part of a patch: set them with `set` events. `--dump-patch <json>` writes the loaded
//! patch back in canonical form. After loading, the engine warms up for `--settle-s`
//! seconds (default `engine::SETTLE_S`) before t = 0.

mod patch;

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use engine::{BLOCK_FRAMES, Engine, Event, Options, SETTLE_S, SetResult};
use serde::{Deserialize, Serialize};

const USAGE: &str = "usage: render --patch <json> --events <json> --out <wav> \
[--sample-rate <hz>] [--metrics <json>] [--voices <n>] [--seed <u64>] [--slop <x>] \
[--settle-s <s>] [--dump-patch <json>] [--quality 2|4] [--stepped] [--velocity] \
[--a4 <hz>]";

/// Longest render accepted, to catch unit mistakes (ms instead of s).
const MAX_DURATION_S: f64 = 4.0 * 3600.0;

#[derive(Deserialize)]
struct EventsFile {
    duration_s: f64,
    #[serde(default)]
    events: Vec<TimedEvent>,
}

#[derive(Deserialize)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
enum TimedEvent {
    NoteOn {
        t: f64,
        note: u8,
        #[serde(default = "default_velocity")]
        velocity: u8,
    },
    NoteOff {
        t: f64,
        note: u8,
    },
    Set {
        t: f64,
        id: String,
        value: ParamValue,
    },
    Retune {
        t: f64,
    },
}

/// A control value: a number, or true/false for switches.
#[derive(Deserialize, Clone, Copy)]
#[serde(untagged)]
enum ParamValue {
    Bool(bool),
    Num(f64),
}

impl ParamValue {
    fn get(self) -> f64 {
        match self {
            ParamValue::Bool(b) => f64::from(u8::from(b)),
            ParamValue::Num(x) => x,
        }
    }
}

fn default_velocity() -> u8 {
    100
}

impl TimedEvent {
    fn time(&self) -> f64 {
        match self {
            TimedEvent::NoteOn { t, .. }
            | TimedEvent::NoteOff { t, .. }
            | TimedEvent::Set { t, .. }
            | TimedEvent::Retune { t } => *t,
        }
    }
    fn apply(&self, engine: &mut Engine) {
        match self {
            &TimedEvent::NoteOn { note, velocity, .. } => {
                engine.handle(Event::NoteOn { note, velocity })
            }
            &TimedEvent::NoteOff { note, .. } => engine.handle(Event::NoteOff { note }),
            TimedEvent::Set { id, value, .. } => {
                engine.set(id, value.get() as f32);
            }
            TimedEvent::Retune { .. } => engine.handle(Event::Retune),
        }
    }
}

#[derive(Serialize)]
struct Metrics {
    sample_rate: u32,
    frames: u64,
    duration_s: f64,
    peak: f64,
    rms: f64,
    dc: f64,
    non_finite: u64,
}

struct Args {
    patch: PathBuf,
    events: PathBuf,
    out: PathBuf,
    metrics: PathBuf,
    sample_rate: u32,
    options: Options,
    settle_s: f64,
    dump_patch: Option<PathBuf>,
}

fn parse_args(mut it: impl Iterator<Item = String>) -> Result<Args, String> {
    let (mut patch, mut events, mut out, mut metrics) = (None, None, None, None);
    let mut sample_rate = 48_000u32;
    let mut options = Options::default();
    let mut settle_s = SETTLE_S;
    let mut dump_patch = None;
    while let Some(flag) = it.next() {
        let mut value = || it.next().ok_or_else(|| format!("{flag} needs a value"));
        match flag.as_str() {
            "--patch" => patch = Some(PathBuf::from(value()?)),
            "--events" => events = Some(PathBuf::from(value()?)),
            "--out" => out = Some(PathBuf::from(value()?)),
            "--metrics" => metrics = Some(PathBuf::from(value()?)),
            "--sample-rate" => {
                let v = value()?;
                sample_rate = v.parse().map_err(|_| format!("bad --sample-rate {v}"))?;
                if !(8_000..=384_000).contains(&sample_rate) {
                    return Err(format!(
                        "--sample-rate {sample_rate} out of range 8000..=384000"
                    ));
                }
            }
            "--voices" => {
                let v = value()?;
                options.settings.voices = v.parse().map_err(|_| format!("bad --voices {v}"))?;
                if !(1..=engine::alloc::MAX_VOICES).contains(&options.settings.voices) {
                    return Err(format!("--voices {v} out of range 1..=10"));
                }
            }
            "--seed" => {
                let v = value()?;
                options.seed = v.parse().map_err(|_| format!("bad --seed {v}"))?;
            }
            "--slop" => {
                let v = value()?;
                options.settings.slop = v.parse().map_err(|_| format!("bad --slop {v}"))?;
                if !(0.0..=engine::settings::SLOP_MAX).contains(&options.settings.slop) {
                    return Err(format!("--slop {v} out of range 0..=2"));
                }
            }
            "--quality" => {
                options.settings.quality = match value()?.as_str() {
                    "2" | "standard" => engine::Quality::Standard,
                    "4" | "high" => engine::Quality::High,
                    v => return Err(format!("bad --quality {v} (2|4)")),
                };
            }
            "--stepped" => options.settings.stepped = true,
            "--velocity" => options.settings.velocity = true,
            "--a4" => {
                let v = value()?;
                let hz: f32 = v.parse().map_err(|_| format!("bad --a4 {v}"))?;
                if !(engine::settings::A4_MIN_HZ..=engine::settings::A4_MAX_HZ).contains(&hz) {
                    return Err(format!("--a4 {v} out of range 415..=466"));
                }
                options.settings.a4_hz = hz;
            }
            "--settle-s" => {
                let v = value()?;
                settle_s = v.parse().map_err(|_| format!("bad --settle-s {v}"))?;
                if !(0.0..=60.0).contains(&settle_s) {
                    return Err(format!("--settle-s {v} out of range 0..=60"));
                }
            }
            "--dump-patch" => dump_patch = Some(PathBuf::from(value()?)),
            "-h" | "--help" => return Err(String::new()),
            other => return Err(format!("unknown argument {other}")),
        }
    }
    let out: PathBuf = out.ok_or("missing --out")?;
    Ok(Args {
        patch: patch.ok_or("missing --patch")?,
        events: events.ok_or("missing --events")?,
        metrics: metrics.unwrap_or_else(|| out.with_extension("metrics.json")),
        out,
        sample_rate,
        options,
        settle_s,
        dump_patch,
    })
}

fn read_json<T: for<'de> Deserialize<'de>>(path: &Path) -> Result<T, String> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    serde_json::from_str(&text).map_err(|e| format!("{}: {e}", path.display()))
}

fn load_events(path: &Path) -> Result<EventsFile, String> {
    let mut f: EventsFile = read_json(path)?;
    if !(f.duration_s.is_finite() && f.duration_s > 0.0 && f.duration_s <= MAX_DURATION_S) {
        return Err(format!(
            "{}: duration_s must be in (0, {MAX_DURATION_S}], got {}",
            path.display(),
            f.duration_s
        ));
    }
    for (i, ev) in f.events.iter().enumerate() {
        let t = ev.time();
        if !(t.is_finite() && (0.0..=f.duration_s).contains(&t)) {
            return Err(format!(
                "{}: event {i} time {t} outside [0, duration_s]",
                path.display()
            ));
        }
        match ev {
            &TimedEvent::NoteOn { note, .. } | &TimedEvent::NoteOff { note, .. } if note > 127 => {
                return Err(format!("{}: event {i} note {note} > 127", path.display()));
            }
            TimedEvent::Set { id, value, .. } => check_param(id, value.get())
                .map_err(|e| format!("{}: event {i}: {e}", path.display()))?,
            _ => {}
        }
    }
    // Stable sort keeps file order for simultaneous events.
    f.events.sort_by(|a, b| a.time().total_cmp(&b.time()));
    Ok(f)
}

/// A known id with a finite value.
fn check_param(id: &str, value: f64) -> Result<(), String> {
    if !value.is_finite() {
        return Err(format!("{id}: value {value} not finite"));
    }
    let (mut patch, mut live) = (engine::Patch::default(), engine::Live::default());
    match engine::params::set(&mut patch, &mut live, id, value as f32) {
        SetResult::Unknown => Err(format!("unknown control id {id:?}")),
        SetResult::Retune => Err("retune is an action: use a \"retune\" event".into()),
        _ => Ok(()),
    }
}

fn render(args: &Args) -> Result<Metrics, String> {
    let loaded = patch::from_value(&read_json::<serde_json::Value>(&args.patch)?)
        .map_err(|e| format!("{}: {e}", args.patch.display()))?;
    if let Some(path) = &args.dump_patch {
        let text = serde_json::to_string_pretty(&patch::to_value(&loaded.name, &loaded.patch))
            .expect("patch serialises");
        std::fs::write(path, text + "\n").map_err(|e| format!("{}: {e}", path.display()))?;
    }
    let events = load_events(&args.events)?;

    let sr = args.sample_rate;
    let frames = (events.duration_s * f64::from(sr)).round() as u64;
    let spec = hound::WavSpec {
        channels: 1,
        sample_rate: sr,
        bits_per_sample: 32,
        sample_format: hound::SampleFormat::Float,
    };
    let mut writer = hound::WavWriter::create(&args.out, spec)
        .map_err(|e| format!("{}: {e}", args.out.display()))?;

    let mut engine = Engine::with_options(f64::from(sr), args.options);
    engine.set_patch(&loaded.patch);
    engine.settle(args.settle_s);
    let mut buf = [0.0f32; BLOCK_FRAMES];
    let mut next_event = 0;
    let (mut peak, mut sum, mut sum_sq, mut non_finite) = (0.0f64, 0.0f64, 0.0f64, 0u64);
    let mut pos = 0u64;
    while pos < frames {
        // Apply every event due at or before this frame, then render up to the next one.
        while let Some(ev) = events.events.get(next_event) {
            let at = (ev.time() * f64::from(sr)).round() as u64;
            if at > pos {
                break;
            }
            ev.apply(&mut engine);
            next_event += 1;
        }
        let until_event = events
            .events
            .get(next_event)
            .map(|ev| (ev.time() * f64::from(sr)).round() as u64 - pos)
            .unwrap_or(u64::MAX);
        let n = (BLOCK_FRAMES as u64).min(frames - pos).min(until_event) as usize;
        let block = &mut buf[..n];
        engine.process(block);
        for &s in block.iter() {
            let s64 = f64::from(s);
            // Non-finite samples are counted and written as 0 so the file length stays correct.
            let out = if s64.is_finite() {
                peak = peak.max(s64.abs());
                sum += s64;
                sum_sq += s64 * s64;
                s
            } else {
                non_finite += 1;
                0.0
            };
            writer.write_sample(out).map_err(|e| e.to_string())?;
        }
        pos += n as u64;
    }
    writer.finalize().map_err(|e| e.to_string())?;

    let count = frames.max(1) as f64;
    Ok(Metrics {
        sample_rate: sr,
        frames,
        duration_s: frames as f64 / f64::from(sr),
        peak,
        rms: (sum_sq / count).sqrt(),
        dc: sum / count,
        non_finite,
    })
}

fn main() -> ExitCode {
    let args = match parse_args(std::env::args().skip(1)) {
        Ok(a) => a,
        Err(msg) => {
            if !msg.is_empty() {
                eprintln!("error: {msg}");
            }
            eprintln!("{USAGE}");
            return ExitCode::from(2);
        }
    };
    match render(&args) {
        Ok(m) => {
            let json = serde_json::to_string_pretty(&m).expect("metrics serialise");
            if let Err(e) = std::fs::write(&args.metrics, json + "\n") {
                eprintln!("error: {}: {e}", args.metrics.display());
                return ExitCode::FAILURE;
            }
            println!(
                "wrote {} ({} frames @ {} Hz, peak {:.6})",
                args.out.display(),
                m.frames,
                m.sample_rate,
                m.peak
            );
            ExitCode::SUCCESS
        }
        Err(msg) => {
            eprintln!("error: {msg}");
            ExitCode::FAILURE
        }
    }
}
