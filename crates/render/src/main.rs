//! Native render CLI: patch JSON + events JSON -> 32-bit float WAV + metrics JSON,
//! for any instrument that implements `kit::Instrument` (`--instrument`, default
//! fivefold; the list is `INSTRUMENTS` in `main`).
//!
//! Events file format:
//! ```json
//! { "duration_s": 2.0,
//!   "events": [ { "t": 0.0, "type": "note_on", "note": 60, "velocity": 100 },
//!               { "t": 0.5, "type": "set", "id": "filter_cutoff", "value": 4.0 },
//!               { "t": 0.9, "type": "action", "id": "retune" },
//!               { "t": 0.9, "type": "retune" },
//!               { "t": 0.95, "type": "midi", "status": 248 },
//!               { "t": 1.0, "type": "note_off", "note": 60 } ] }
//! ```
//! `retune` is shorthand for the action of that id. `midi` sends a MIDI message: a
//! real-time byte (0xF8 clock = 248, 0xFA start = 250, 0xFB continue = 251, 0xFC stop =
//! 252) alone, or a channel message (note off/on, poly pressure, CC, program change,
//! channel pressure, pitch bend; channel nibble ignored) or song position (242) with its
//! `data` bytes, e.g. `{ "type": "midi", "status": 224, "data": [0, 96] }` (J4). Patch file: the versioned patch
//! format (P9.2, tools/patch_model.py, `patch.rs`), e.g. spec/init_patch.json. Global and
//! performance controls (volume, wheels, ...) are not part of a patch: set them with
//! `set` events. `--dump-patch <json>` writes the loaded patch back in canonical form.
//! After loading, the engine warms up for `--settle-s` seconds (default: the
//! instrument's `SETTLE_S`) before t = 0.
//!
//! Global settings: `--setting <name>=<value>` for any name in the instrument's
//! `SETTINGS`, with the shorthands `--voices`, `--slop`, `--quality 2|4`, `--stepped`,
//! `--velocity` and `--a4` (setting `a4_hz`).
//!
//! Audio (DK0.1): the WAV has the engine's `AUDIO_OUT` channels (1 for the instruments).
//! `--audio-in <wav>` feeds a mono or stereo file at the render's sample rate into an
//! engine with audio in (`AUDIO_IN` = 2; a mono file plays on both sides; silence after
//! its end). `--instrument probe` is the kit's pass-through test engine (`kit::probe`).

mod patch;

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use kit::Instrument;
use kit::instrument_wasm::MAX_FRAMES as BLOCK_FRAMES;
use serde::{Deserialize, Serialize};

const USAGE: &str = "usage: render --patch <json> --events <json> --out <wav> \
[--instrument <id>] [--sample-rate <hz>] [--metrics <json>] [--seed <u64>] \
[--settle-s <s>] [--dump-patch <json>] [--audio-in <wav>] [--setting <name>=<value>]... \
[--voices <n>] [--slop <x>] [--quality 2|4] [--stepped] [--velocity] [--a4 <hz>]";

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
    Action {
        t: f64,
        id: String,
    },
    Midi {
        t: f64,
        status: u8,
        #[serde(default)]
        data: Vec<u8>,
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
            | TimedEvent::Retune { t }
            | TimedEvent::Action { t, .. }
            | TimedEvent::Midi { t, .. } => *t,
        }
    }
}

/// An event resolved against an instrument: control ids are indices.
#[derive(Clone, Copy)]
enum Resolved {
    NoteOn(u8, u8),
    NoteOff(u8),
    Set(usize, f32),
    Midi(u8),
    Message(u8, u8, u8),
}

impl Resolved {
    fn apply<I: Instrument>(self, engine: &mut I) {
        match self {
            Resolved::NoteOn(note, velocity) => engine.note_on(note, velocity),
            Resolved::NoteOff(note) => engine.note_off(note),
            Resolved::Midi(status) => engine.midi_realtime(status),
            Resolved::Message(status, d1, d2) => match status {
                0x80 => engine.note_off(d1),
                0x90 if d2 == 0 => engine.note_off(d1),
                0x90 => engine.note_on(d1, d2),
                _ => engine.midi_message(status, d1, d2),
            },
            Resolved::Set(i, v) => {
                engine.set(i, v);
            }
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
    /// The global settings rendered with, in the engine's `SETTINGS` order.
    settings: Vec<(&'static str, f32)>,
    /// Event-to-output delay the engine states (`kit::Instrument::latency_s`), seconds.
    latency_s: Option<f64>,
}

struct Args {
    instrument: String,
    patch: PathBuf,
    events: PathBuf,
    out: PathBuf,
    metrics: PathBuf,
    sample_rate: u32,
    /// `None`: the instrument's `DEFAULT_SEED`.
    seed: Option<u64>,
    /// Setting overrides by name, in command-line order, with the flag that gave them.
    settings: Vec<(String, f32, String)>,
    settle_s: Option<f64>,
    dump_patch: Option<PathBuf>,
    audio_in: Option<PathBuf>,
}

fn parse_args(mut it: impl Iterator<Item = String>) -> Result<Args, String> {
    let (mut patch, mut events, mut out, mut metrics) = (None, None, None, None);
    let mut instrument = "fivefold".to_string();
    let mut sample_rate = 48_000u32;
    let mut seed = None;
    let mut settings = Vec::new();
    let mut settle_s = None;
    let mut dump_patch = None;
    let mut audio_in = None;
    while let Some(flag) = it.next() {
        let mut value = || it.next().ok_or_else(|| format!("{flag} needs a value"));
        let num = |v: &str| v.parse::<f32>().map_err(|_| format!("bad {flag} {v}"));
        match flag.as_str() {
            "--instrument" => instrument = value()?,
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
            "--seed" => {
                let v = value()?;
                seed = Some(v.parse().map_err(|_| format!("bad --seed {v}"))?);
            }
            "--setting" => {
                let v = value()?;
                let (name, x) = v
                    .split_once('=')
                    .ok_or_else(|| format!("bad --setting {v} (name=value)"))?;
                settings.push((name.to_string(), num(x)?, flag.clone()));
            }
            "--voices" | "--slop" => {
                let v = value()?;
                settings.push((flag[2..].to_string(), num(&v)?, flag.clone()));
            }
            "--a4" => {
                let v = value()?;
                settings.push(("a4_hz".into(), num(&v)?, flag.clone()));
            }
            "--quality" => {
                let q = match value()?.as_str() {
                    "2" | "standard" => 2.0,
                    "4" | "high" => 4.0,
                    v => return Err(format!("bad --quality {v} (2|4)")),
                };
                settings.push(("quality".into(), q, flag.clone()));
            }
            "--stepped" | "--velocity" => settings.push((flag[2..].to_string(), 1.0, flag.clone())),
            "--settle-s" => {
                let v = value()?;
                let s: f64 = v.parse().map_err(|_| format!("bad --settle-s {v}"))?;
                if !(0.0..=60.0).contains(&s) {
                    return Err(format!("--settle-s {v} out of range 0..=60"));
                }
                settle_s = Some(s);
            }
            "--dump-patch" => dump_patch = Some(PathBuf::from(value()?)),
            "--audio-in" => audio_in = Some(PathBuf::from(value()?)),
            "-h" | "--help" => return Err(String::new()),
            other => return Err(format!("unknown argument {other}")),
        }
    }
    let out: PathBuf = out.ok_or("missing --out")?;
    Ok(Args {
        instrument,
        patch: patch.ok_or("missing --patch")?,
        events: events.ok_or("missing --events")?,
        metrics: metrics.unwrap_or_else(|| out.with_extension("metrics.json")),
        out,
        sample_rate,
        seed,
        settings,
        settle_s,
        dump_patch,
        audio_in,
    })
}

/// A mono or stereo WAV at `rate` as (left, right) samples in -1..1 (`--audio-in`).
fn read_audio_in(path: &Path, rate: u32) -> Result<(Vec<f32>, Vec<f32>), String> {
    let err = |e: hound::Error| format!("{}: {e}", path.display());
    let mut r = hound::WavReader::open(path).map_err(err)?;
    let spec = r.spec();
    if spec.sample_rate != rate {
        return Err(format!(
            "--audio-in {} is {} Hz; the render runs at {rate} Hz",
            path.display(),
            spec.sample_rate
        ));
    }
    let ch = usize::from(spec.channels);
    if !(1..=2).contains(&ch) {
        return Err(format!(
            "--audio-in {}: {ch} channels (1 or 2)",
            path.display()
        ));
    }
    let x: Vec<f32> = match spec.sample_format {
        hound::SampleFormat::Float => r.samples::<f32>().collect::<Result<_, _>>().map_err(err)?,
        hound::SampleFormat::Int => {
            let scale = 1.0 / (1u64 << (spec.bits_per_sample - 1)) as f32;
            r.samples::<i32>()
                .map(|s| s.map(|v| v as f32 * scale))
                .collect::<Result<_, _>>()
                .map_err(err)?
        }
    };
    let l: Vec<f32> = x.iter().step_by(ch).copied().collect();
    let rr: Vec<f32> = if ch == 2 {
        x.iter().skip(1).step_by(2).copied().collect()
    } else {
        l.clone()
    };
    Ok((l, rr))
}

fn read_json<T: for<'de> Deserialize<'de>>(path: &Path) -> Result<T, String> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    serde_json::from_str(&text).map_err(|e| format!("{}: {e}", path.display()))
}

/// Read, check and sort the events, with control ids resolved for instrument `I`.
fn load_events<I: Instrument>(path: &Path) -> Result<(f64, Vec<(f64, Resolved)>), String> {
    let f: EventsFile = read_json(path)?;
    if !(f.duration_s.is_finite() && f.duration_s > 0.0 && f.duration_s <= MAX_DURATION_S) {
        return Err(format!(
            "{}: duration_s must be in (0, {MAX_DURATION_S}], got {}",
            path.display(),
            f.duration_s
        ));
    }
    let mut out = Vec::with_capacity(f.events.len());
    for (i, ev) in f.events.iter().enumerate() {
        let at = |e: String| format!("{}: event {i}: {e}", path.display());
        let t = ev.time();
        if !(t.is_finite() && (0.0..=f.duration_s).contains(&t)) {
            return Err(format!(
                "{}: event {i} time {t} outside [0, duration_s]",
                path.display()
            ));
        }
        let r = match ev {
            &TimedEvent::NoteOn { note, .. } | &TimedEvent::NoteOff { note, .. } if note > 127 => {
                return Err(format!("{}: event {i} note {note} > 127", path.display()));
            }
            &TimedEvent::NoteOn { note, velocity, .. } => Resolved::NoteOn(note, velocity),
            &TimedEvent::NoteOff { note, .. } => Resolved::NoteOff(note),
            TimedEvent::Set { id, value, .. } => {
                let v = value.get();
                Resolved::Set(control::<I>(id, v).map_err(at)?, v as f32)
            }
            TimedEvent::Retune { .. } => Resolved::Set(action::<I>("retune").map_err(at)?, 1.0),
            TimedEvent::Action { id, .. } => Resolved::Set(action::<I>(id).map_err(at)?, 1.0),
            TimedEvent::Midi { status, data, .. } => {
                let status = *status;
                let need = match status {
                    0xF8..=0xFF => 0,
                    0xC0..=0xDF => 1,
                    0x80..=0xBF | 0xE0..=0xEF | 0xF2 => 2,
                    _ => {
                        return Err(format!(
                            "{}: event {i} midi status {status} is not supported (real-time, channel messages, song position)",
                            path.display()
                        ));
                    }
                };
                if data.len() != need {
                    return Err(format!(
                        "{}: event {i} midi status {status} needs {need} data byte{}",
                        path.display(),
                        if need == 1 { "" } else { "s" }
                    ));
                }
                if let Some(b) = data.iter().find(|&&b| b > 127) {
                    return Err(format!(
                        "{}: event {i} midi data byte {b} is over 127",
                        path.display()
                    ));
                }
                let d = |k: usize| data.get(k).copied().unwrap_or(0);
                match need {
                    0 => Resolved::Midi(status),
                    _ if status == 0xF2 => Resolved::Message(0xF2, d(0), d(1)),
                    _ => Resolved::Message(status & 0xF0, d(0), d(1)),
                }
            }
        };
        out.push((t, r));
    }
    // Stable sort keeps file order for simultaneous events.
    out.sort_by(|a, b| a.0.total_cmp(&b.0));
    Ok((f.duration_s, out))
}

/// Index of a settable control id with a finite value.
fn control<I: Instrument>(id: &str, value: f64) -> Result<usize, String> {
    if !value.is_finite() {
        return Err(format!("{id}: value {value} not finite"));
    }
    let i = I::index_of(id).ok_or_else(|| format!("unknown control id {id:?}"))?;
    if I::is_action(i) {
        return Err(if id == "retune" {
            "retune is an action: use a \"retune\" event".into()
        } else {
            format!("{id} is an action: use an \"action\" event")
        });
    }
    Ok(i)
}

/// Index of an action id.
fn action<I: Instrument>(id: &str) -> Result<usize, String> {
    match I::index_of(id) {
        Some(i) if I::is_action(i) => Ok(i),
        _ => Err(format!("{} has no action {id:?}", I::ID)),
    }
}

/// Global settings: the engine's defaults with the command line's overrides.
fn settings<I: Instrument>(args: &Args) -> Result<Vec<f32>, String> {
    let probe = I::new(
        args.sample_rate as f32,
        args.seed.unwrap_or(I::DEFAULT_SEED),
    )
    .ok_or("sample rate not supported")?;
    let mut v: Vec<f32> = (0..I::SETTINGS.len()).map(|k| probe.setting(k)).collect();
    for (name, x, flag) in &args.settings {
        let k = I::SETTINGS
            .iter()
            .position(|s| s == name)
            .ok_or_else(|| format!("{flag}: {} has no setting {name:?}", I::ID))?;
        let what = if flag == "--setting" {
            format!("--setting {name}={x}")
        } else {
            format!("{flag} {x}")
        };
        if let Some((lo, hi)) = I::setting_range(k) {
            if !(lo..=hi).contains(x) {
                return Err(format!("{what} out of range {lo}..={hi}"));
            }
            if let Some(step) = I::setting_step(k)
                && ((x - lo) / step).fract() != 0.0
            {
                return Err(format!(
                    "{what} is not one of the steps {lo}, {}, …",
                    lo + step
                ));
            }
        }
        if !I::setting_ok(k, *x) {
            return Err(format!("{what} is not one of the values {name} takes"));
        }
        v[k] = *x;
    }
    Ok(v)
}

fn render<I: Instrument>(args: &Args) -> Result<Metrics, String> {
    let format = patch::Format {
        id: I::ID,
        version: I::PATCH_VERSION,
        controls: I::PATCH,
        jacks_in: I::JACKS_IN,
        jacks_out: I::JACKS_OUT,
        data: I::DATA,
    };
    let loaded = format
        .read(&read_json::<serde_json::Value>(&args.patch)?)
        .map_err(|e| format!("{}: {e}", args.patch.display()))?;
    if let Some(path) = &args.dump_patch {
        let text = serde_json::to_string_pretty(&format.write(
            &loaded.name,
            &loaded.values,
            &loaded.cables,
            &loaded.data,
        ))
        .expect("patch serialises");
        std::fs::write(path, text + "\n").map_err(|e| format!("{}: {e}", path.display()))?;
    }
    let (duration_s, events) = load_events::<I>(&args.events)?;
    let settings = settings::<I>(args)?;
    let audio_in = match &args.audio_in {
        Some(_) if I::AUDIO_IN == 0 => {
            return Err(format!("instrument {} has no audio in (--audio-in)", I::ID));
        }
        Some(path) => Some(read_audio_in(path, args.sample_rate)?),
        None => None,
    };

    let sr = args.sample_rate;
    let frames = (duration_s * f64::from(sr)).round() as u64;
    let channels = I::AUDIO_OUT;
    let spec = hound::WavSpec {
        channels: channels as u16,
        sample_rate: sr,
        bits_per_sample: 32,
        sample_format: hound::SampleFormat::Float,
    };
    let mut writer = hound::WavWriter::create(&args.out, spec)
        .map_err(|e| format!("{}: {e}", args.out.display()))?;

    let mut engine = I::with_settings(sr as f32, args.seed.unwrap_or(I::DEFAULT_SEED), &settings)
        .ok_or("sample rate not supported")?;
    engine.load_patch(&loaded.values);
    for &(i, o) in &loaded.cables {
        engine.set_cable(i, Some(o));
    }
    for (k, block) in loaded.data.iter().enumerate() {
        engine.set_data(k, block);
    }
    engine.settle(args.settle_s.unwrap_or(I::SETTLE_S));
    let (mut buf, mut buf_r) = ([0.0f32; BLOCK_FRAMES], [0.0f32; BLOCK_FRAMES]);
    let (mut in_l, mut in_r) = ([0.0f32; BLOCK_FRAMES], [0.0f32; BLOCK_FRAMES]);
    let mut next_event = 0;
    let (mut peak, mut sum, mut sum_sq, mut non_finite) = (0.0f64, 0.0f64, 0.0f64, 0u64);
    let mut pos = 0u64;
    let frame_of = |t: f64| (t * f64::from(sr)).round() as u64;
    while pos < frames {
        // Apply every event due at or before this frame, then render up to the next one.
        while let Some(&(t, ev)) = events.get(next_event) {
            if frame_of(t) > pos {
                break;
            }
            ev.apply(&mut engine);
            next_event += 1;
        }
        let until_event = events
            .get(next_event)
            .map(|&(t, _)| frame_of(t) - pos)
            .unwrap_or(u64::MAX);
        let n = (BLOCK_FRAMES as u64).min(frames - pos).min(until_event) as usize;
        if let Some((l, r)) = &audio_in {
            for i in 0..n {
                let k = pos as usize + i;
                in_l[i] = l.get(k).copied().unwrap_or(0.0);
                in_r[i] = r.get(k).copied().unwrap_or(0.0);
            }
        }
        let inp: [&[f32]; 2] = if I::AUDIO_IN == 2 {
            [&in_l[..n], &in_r[..n]]
        } else {
            [&[], &[]]
        };
        engine.process_audio(inp, [&mut buf[..n], &mut buf_r[..n]]);
        for i in 0..n * channels {
            let s = if channels == 2 && i % 2 == 1 {
                buf_r[i / 2]
            } else {
                buf[i / channels]
            };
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

    let count = (frames * channels as u64).max(1) as f64;
    Ok(Metrics {
        sample_rate: sr,
        frames,
        duration_s: frames as f64 / f64::from(sr),
        peak,
        rms: (sum_sq / count).sqrt(),
        dc: sum / count,
        non_finite,
        settings: I::SETTINGS
            .iter()
            .copied()
            .zip(settings.iter().copied())
            .collect(),
        latency_s: engine.latency_s(),
    })
}

/// Stack of the render thread, bytes.
const RENDER_STACK: usize = 256 << 20;

type RenderFn = fn(&Args) -> Result<Metrics, String>;

/// The instruments this CLI renders, by `kit::Instrument::ID`.
const INSTRUMENTS: &[(&str, RenderFn)] = &[
    (engine::Engine::ID, render::<engine::Engine>),
    (kettle::Engine::ID, render::<kettle::Engine>),
    (skillet::Engine::ID, render::<skillet::Engine>),
    (colander::Engine::ID, render::<colander::Engine>),
    (whisk::Engine::ID, render::<whisk::Engine>),
    (curdle::Engine::ID, render::<curdle::Engine>),
    (kit::probe::Probe::ID, render::<kit::probe::Probe>),
];

fn render_any(args: &Args) -> Result<Metrics, String> {
    let (_, f) = INSTRUMENTS
        .iter()
        .find(|(id, _)| *id == args.instrument)
        .ok_or_else(|| {
            let known: Vec<_> = INSTRUMENTS.iter().map(|(id, _)| *id).collect();
            format!(
                "unknown instrument {:?} (known: {})",
                args.instrument,
                known.join(", ")
            )
        })?;
    f(args)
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
    // Engines are large values; a debug build moves them through several stack frames,
    // so render on a thread with room for that.
    let result = std::thread::Builder::new()
        .stack_size(RENDER_STACK)
        .spawn(move || (render_any(&args), args))
        .expect("render thread starts")
        .join()
        .expect("render thread finishes");
    let (result, args) = result;
    match result {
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

#[cfg(test)]
mod tests {
    #[test]
    fn block_size_is_fivefolds() {
        assert_eq!(super::BLOCK_FRAMES, engine::BLOCK_FRAMES);
    }
}
