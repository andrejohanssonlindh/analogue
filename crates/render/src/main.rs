//! Native render CLI: patch JSON + events JSON -> mono 32-bit float WAV + metrics JSON.
//!
//! Events file format:
//! ```json
//! { "duration_s": 2.0,
//!   "events": [ { "t": 0.0, "type": "note_on", "note": 60, "velocity": 100 },
//!               { "t": 1.0, "type": "note_off", "note": 60 } ] }
//! ```
//! The patch file must be a JSON object; its schema arrives with the patch model (P9.2).

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use engine::{BLOCK_FRAMES, Engine, Event};
use serde::{Deserialize, Serialize};

const USAGE: &str = "usage: render --patch <json> --events <json> --out <wav> \
[--sample-rate <hz>] [--metrics <json>]";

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
}

fn default_velocity() -> u8 {
    100
}

impl TimedEvent {
    fn time(&self) -> f64 {
        match self {
            TimedEvent::NoteOn { t, .. } | TimedEvent::NoteOff { t, .. } => *t,
        }
    }
    fn event(&self) -> Event {
        match *self {
            TimedEvent::NoteOn { note, velocity, .. } => Event::NoteOn { note, velocity },
            TimedEvent::NoteOff { note, .. } => Event::NoteOff { note },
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
}

fn parse_args(mut it: impl Iterator<Item = String>) -> Result<Args, String> {
    let (mut patch, mut events, mut out, mut metrics) = (None, None, None, None);
    let mut sample_rate = 48_000u32;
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
        let note = match *ev {
            TimedEvent::NoteOn { note, .. } | TimedEvent::NoteOff { note, .. } => note,
        };
        if note > 127 {
            return Err(format!("{}: event {i} note {note} > 127", path.display()));
        }
    }
    // Stable sort keeps file order for simultaneous events.
    f.events.sort_by(|a, b| a.time().total_cmp(&b.time()));
    Ok(f)
}

fn render(args: &Args) -> Result<Metrics, String> {
    let patch: serde_json::Value = read_json(&args.patch)?;
    if !patch.is_object() {
        return Err(format!(
            "{}: patch must be a JSON object",
            args.patch.display()
        ));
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

    let mut engine = Engine::new(f64::from(sr));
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
            engine.handle(ev.event());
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
