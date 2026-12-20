"""Fuzz driver for the render CLI: random patches + event streams, checked for
NaN/Inf, bounded peak and DC runaway. Fully seeded: the same --seed gives the same cases.

Usage:
  python tools/fuzz.py --cases 100 --seed 1 [--duration-s 1.0]
                       [--render-bin target/release/render.exe]
                       [--summary reports/fuzz-summary.json]
                       [--metrics reports/metrics/stability.json] [--keep]

Exit 0 when every case passes, 1 otherwise. Failing cases keep their inputs in
--work-dir so they can be re-rendered by hand.

Every control in spec/controls.json gets a value: knobs and wheels uniform in their panel
range or at an end, switches on or off. Programmable controls go into a versioned patch
(tools/patch_model.py, validated before use: P9.2a); global and performance controls are
"set" events at t = 0. Some cases also change controls during the render with "set"
events, and some of the instrument's actions (Fivefold: retune).
"""

from __future__ import annotations

import argparse
import json
import random
import shutil
import subprocess
import sys
from pathlib import Path

import numpy as np
import soundfile as sf

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(Path(__file__).resolve().parent))
import instruments  # noqa: E402
import patch_model  # noqa: E402

# What counts as a failure (see DECISIONS.md D-001, D-040).
PEAK_MAX = 2.0  # linear full scale; +6 dBFS headroom over nominal output
DC_WINDOW_S = 0.1  # trailing window for the DC check
DC_MAX = 0.1  # |mean| over the trailing window
DC_SMOOTH_S = 0.01  # moving average that removes audio-rate content (D-040)
DC_SWING = 0.5  # ... and only if the smoothed render never reached -DC_SWING x the offset
DC_DECAY_MAX = 0.95  # ... and only if the offset is not draining away (D-054): mean of the
# last half-window over the first half; the 0.6 Hz output coupling alone gives 0.83

SAMPLE_RATES = (44_100, 48_000, 96_000)
KIND_CYCLE = ("random", "random", "chord_overflow", "random", "burst", "edges", "random", "empty",
              "sweep")
# The instrument under test (K0.2): its controls and patch model. `use_instrument` rebinds
# these; the default is Fivefold.
INSTRUMENT = "fivefold"
MODEL = patch_model.FIVEFOLD
CONTROLS = MODEL.controls
# Actions are the buttons with scope "action"; a momentary parameter button (Skillet) is
# set like any control, to 0 or 1.
SETTABLE = [c for c in CONTROLS if c["scope"] != "action"]
ACTIONS = [c["id"] for c in CONTROLS if c["scope"] == "action"]


def use_instrument(id: str) -> None:
    """Fuzz instrument `id` (tools/instruments.py) from now on."""
    global INSTRUMENT, MODEL, CONTROLS, SETTABLE, ACTIONS
    inst = instruments.get(id)
    INSTRUMENT = id
    MODEL = patch_model.PatchModel.load(id, inst.controls)
    CONTROLS = MODEL.controls
    SETTABLE = [c for c in CONTROLS if c["scope"] != "action"]
    ACTIONS = [c["id"] for c in CONTROLS if c["scope"] == "action"]


# ------------------------------------------------------------- case generation


def _t(rng: random.Random, duration: float) -> float:
    return round(rng.uniform(0.0, duration), 6)


def _note_on(t: float, note: int, velocity: int) -> dict:
    return {"t": t, "type": "note_on", "note": note, "velocity": velocity}


def _note_off(t: float, note: int) -> dict:
    return {"t": t, "type": "note_off", "note": note}


def make_events(rng: random.Random, kind: str, duration: float) -> list[dict]:
    ev: list[dict] = []
    if kind == "empty":
        return ev
    if kind == "random":
        for _ in range(rng.randint(1, 40)):
            note = rng.randint(0, 127)
            t_on = _t(rng, duration)
            ev.append(_note_on(t_on, note, rng.randint(0, 127)))
            if rng.random() < 0.8:
                ev.append(_note_off(round(rng.uniform(t_on, duration), 6), note))
    elif kind == "chord_overflow":
        # More simultaneous notes than voices, then release in random order.
        notes = rng.sample(range(24, 109), rng.randint(6, 16))
        t0 = _t(rng, duration / 2)
        ev += [_note_on(t0, n, rng.randint(1, 127)) for n in notes]
        rng.shuffle(notes)
        ev += [_note_off(_t(rng, duration), n) for n in notes]
    elif kind == "burst":
        # Many very short notes, including retriggers of the same note.
        note = rng.randint(0, 127)
        step = duration / 200
        for k in range(200):
            n = note if rng.random() < 0.5 else rng.randint(0, 127)
            ev.append(_note_on(round(k * step, 6), n, rng.randint(1, 127)))
            ev.append(_note_off(round(k * step + step / 2, 6), n))
    elif kind == "edges":
        # Extreme notes and velocities at the very start and very end.
        for n in (0, 127, 0, 127):
            ev.append(_note_on(0.0, n, rng.choice((0, 1, 127))))
        ev.append(_note_off(duration, 0))
        ev.append(_note_on(duration, 64, 127))
        ev.append(_note_off(0.0, 127))  # note-off before/without a matching note-on
    elif kind == "sweep":
        # Held chord while controls change, plus one of the instrument's actions.
        notes = rng.sample(range(24, 109), rng.randint(1, 6))
        ev += [_note_on(0.0, n, 100) for n in notes]
        for _ in range(rng.randint(5, 40)):
            c = rng.choice(SETTABLE)
            ev.append({"t": _t(rng, duration), "type": "set", "id": c["id"],
                       "value": control_value(rng, c)})
        if rng.random() < 0.5 and ACTIONS:
            # One action needs no draw, so Fivefold's cases (retune only) stay as they were.
            a = ACTIONS[0] if len(ACTIONS) == 1 else rng.choice(ACTIONS)
            ev.append({"t": _t(rng, duration), "type": "action", "id": a})
        ev += [_note_off(_t(rng, duration), n) for n in notes]
    else:
        raise ValueError(f"unknown kind {kind}")
    return ev


def control_value(rng: random.Random, c: dict) -> float | bool:
    """Random value for one control: switches on/off; ranges uniform or at an end."""
    if c["kind"] in ("switch", "pedal"):
        return rng.random() < 0.5
    if c["kind"] == "button":
        return float(rng.random() < 0.5)
    lo, hi = float(c["panel"]["min"]), float(c["panel"]["max"])
    r = rng.random()
    if r < 0.15:
        return lo
    if r < 0.3:
        return hi
    return round(rng.uniform(lo, hi), 4)


def _sub(seed: int, name: str) -> random.Random:
    """An independent stream per name: adding a control or an event kind does not shift
    the values drawn for the others (a new control reshuffled every case, P15.3)."""
    return random.Random(f"{seed}:{name}")


def make_patch(rng: random.Random) -> dict:
    """A versioned patch with every programmable control set; raises if it does not
    validate against the patch model."""
    seed = rng.getrandbits(64)
    params = {c["id"]: control_value(_sub(seed, c["id"]), c) for c in MODEL.patch_controls}
    p = MODEL.to_dict(patch_model.Patch(f"fuzz {rng.getrandbits(32):08x}", params))
    MODEL.from_dict(p)
    return p


def live_events(rng: random.Random) -> list[dict]:
    """Global, performance and extended (the arpeggiator, D-053) controls as set events
    at t = 0."""
    seed = rng.getrandbits(64)
    return [{"t": 0.0, "type": "set", "id": c["id"], "value": control_value(_sub(seed, c["id"]), c)}
            for c in SETTABLE if c["scope"] in ("global", "performance", "extended")]


def make_settings(rng: random.Random) -> list[str]:
    """Random global settings as render CLI flags (the instrument's own generator in
    SETTINGS_MAKERS; none: the engine's defaults)."""
    maker = SETTINGS_MAKERS.get(INSTRUMENT)
    return maker(rng) if maker else []


def fivefold_settings(rng: random.Random) -> list[str]:
    """Fivefold's global settings (P9.3)."""
    flags = ["--voices", str(rng.choice((1, 2, 5, 5, 5, 8, 10))),
             "--slop", str(rng.choice((0.0, 1.0, 1.0, 2.0, round(rng.uniform(0, 2), 3)))),
             "--quality", rng.choice(("2", "4", "4")),
             "--a4", str(rng.choice((440.0, 440.0, 415.0, 466.0, round(rng.uniform(415, 466), 2))))]
    if rng.random() < 0.5:
        flags.append("--stepped")
    if rng.random() < 0.5:
        flags.append("--velocity")
    return flags


def curdle_settings(rng: random.Random) -> list[str]:
    """Curdle: 1 to 4 voices (CU1.4)."""
    return ["--voices", str(rng.randint(1, 4))]


SETTINGS_MAKERS = {"fivefold": fivefold_settings, "curdle": curdle_settings}

# P13.1 extreme cases (Fivefold): every modulation route at full amount.
EXTREME_PATCH = {
    "pmod_osc_b": 10.0, "pmod_filt_env": 10.0, "pmod_freq_a": True, "pmod_pw_a": True,
    "pmod_filter": True, "wmod_freq_a": True, "wmod_freq_b": True, "wmod_pw_a": True,
    "wmod_pw_b": True, "wmod_filter": True, "filter_env_amount": 10.0, "lfo_freq": 10.0,
}
EXTREME_LIVE = {"mod_wheel": 1.0, "volume": 10.0}


def make_extreme_patch(rng: random.Random) -> dict:
    p = make_patch(rng)
    p["params"].update(EXTREME_PATCH)
    p["params"]["filter_resonance"] = rng.choice((8.0, 9.0, 10.0))
    p["params"]["wmod_source_mix"] = rng.choice((0.0, 10.0))
    MODEL.from_dict(p)
    return p


def make_case(rng: random.Random, index: int, duration: float, extreme: bool = False) -> dict:
    kind = KIND_CYCLE[index % len(KIND_CYCLE)]
    seed = rng.getrandbits(64)  # one draw per case; each part has its own stream
    part = lambda name: _sub(seed, name)  # noqa: E731
    patch = make_extreme_patch(part("patch")) if extreme else make_patch(part("patch"))
    settings = make_settings(part("settings"))
    live = live_events(part("live"))
    rng = part("rest")
    if extreme:
        settings = ["--voices", "10", "--slop", "2.0", "--quality", rng.choice(("2", "4")),
                    "--a4", rng.choice(("415.0", "466.0"))] + [f for f in settings if f in ("--stepped", "--velocity")]
        fixed = {**EXTREME_LIVE, "pitch_wheel": rng.choice((-1.0, 1.0))}
        live = [{**e, "value": fixed[e["id"]]} if e["id"] in fixed else e for e in live]
    return {
        "index": index,
        "kind": kind,
        "extreme": extreme,
        "sample_rate": rng.choice(SAMPLE_RATES),
        "patch": patch,
        "settings": settings,
        "events": {"duration_s": duration, "events": live + make_events(rng, kind, duration)},
    }


# ------------------------------------------------------------- checks


def check_audio(x: np.ndarray, sr: int) -> list[str]:
    x = np.asarray(x, dtype=np.float64)
    if x.ndim == 2:  # stereo (CU1.4): each channel on its own
        return [f"ch{c}: {p}" for c in range(x.shape[1]) for p in check_audio(x[:, c], sr)]
    problems = []
    finite = np.isfinite(x)
    if not finite.all():
        problems.append(f"non-finite samples: {int((~finite).sum())}")
        x = np.where(finite, x, 0.0)
    if x.size:
        peak = float(np.max(np.abs(x)))
        if peak > PEAK_MAX:
            problems.append(f"peak {peak:.3f} > {PEAK_MAX}")
        tail = x[-max(1, int(DC_WINDOW_S * sr)) :]
        dc = float(np.mean(tail))
        if abs(dc) > DC_MAX:
            # D-040: sub-audio signals (OSC B LO FREQ, slow FM) move the trailing mean too.
            # A stuck offset or a runaway ramp stays on one side of zero; a sub-audio wave
            # swings to the other side somewhere in the render.
            n = max(1, int(DC_SMOOTH_S * sr))
            smooth = np.convolve(x, np.ones(n) / n, mode="valid") if len(x) > n else x
            swing = float(-np.min(smooth) if dc > 0 else np.max(smooth))
            # D-054: a note's DC step (an asymmetric pulse, say) passes the output
            # coupling and drains with its 0.27 s time constant; in a short render it is
            # still there at the end, but shrinking. A stuck offset stays, a runaway grows.
            h = len(tail) // 2
            m1, m2 = float(np.mean(tail[:h])), float(np.mean(tail[h:]))
            draining = m1 * m2 > 0 and abs(m2) < DC_DECAY_MAX * abs(m1)
            if swing < DC_SWING * abs(dc) and not draining:
                problems.append(f"dc {dc:.3f} over last {DC_WINDOW_S}s exceeds {DC_MAX} "
                                f"(opposite swing {swing:.3f})")
    return problems


def run_case(case: dict, render_cmd: list[str], work: Path) -> list[str]:
    work.mkdir(parents=True, exist_ok=True)
    patch, events, out = work / "patch.json", work / "events.json", work / "out.wav"
    patch.write_text(json.dumps(case["patch"]), encoding="utf-8")
    events.write_text(json.dumps(case["events"]), encoding="utf-8")
    sr = case["sample_rate"]
    cmd = [*render_cmd, "--patch", str(patch), "--events", str(events), "--out", str(out),
           "--sample-rate", str(sr), *case.get("settings", [])]
    try:
        proc = subprocess.run(cmd, capture_output=True, text=True, timeout=120)
    except (OSError, subprocess.TimeoutExpired) as e:
        return [f"render did not run: {e}"]
    if proc.returncode != 0:
        return [f"render exit {proc.returncode}: {proc.stderr.strip()[-300:]}"]
    try:
        metrics = json.loads(out.with_suffix(".metrics.json").read_text(encoding="utf-8"))
        x, sr_read = sf.read(out, dtype="float64", always_2d=False)
    except Exception as e:  # unreadable output is a failure, not a crash
        return [f"output unreadable: {type(e).__name__}: {e}"]
    problems = []
    expected = round(case["events"]["duration_s"] * sr)
    if sr_read != sr:
        problems.append(f"sample rate {sr_read} != {sr}")
    if len(x) != expected or metrics.get("frames") != expected:
        problems.append(f"length wav={len(x)} metrics={metrics.get('frames')} expected={expected}")
    if metrics.get("non_finite", 0) != 0:
        problems.append(f"renderer reported {metrics['non_finite']} non-finite samples")
    problems += check_audio(x, sr)
    return problems


# ------------------------------------------------------------- driver


def default_render_bin() -> Path:
    name = "render.exe" if sys.platform == "win32" else "render"
    return ROOT / "target" / "release" / name


def main(argv: list[str] | None = None) -> int:
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("--instrument", default="fivefold", choices=sorted(instruments.ENGINES))
    ap.add_argument("--cases", type=int, default=100)
    ap.add_argument("--seed", type=int, default=1)
    ap.add_argument("--duration-s", type=float, default=1.0)
    ap.add_argument("--render-bin", type=Path, default=default_render_bin())
    ap.add_argument("--render-prefix-arg", action="append", default=[],
                    help="argument inserted before the render arguments (testing aid)")
    ap.add_argument("--work-dir", type=Path, default=ROOT / "target" / "fuzz")
    ap.add_argument("--summary", type=Path, default=ROOT / "reports" / "fuzz-summary.json")
    ap.add_argument("--metrics", type=Path, help="also write {stability.fuzz_failures: n} here")
    ap.add_argument("--keep", action="store_true", help="keep inputs/outputs of passing cases")
    ap.add_argument("--extreme", action="store_true",
                    help="P13.1: every modulation route at full amount, 10 voices, slop 2")
    args = ap.parse_args(argv)
    use_instrument(args.instrument)
    if args.extreme and args.instrument != "fivefold":
        ap.error("--extreme cases exist for fivefold only")

    if not args.render_bin.is_file():
        print(f"fuzz: render binary not found: {args.render_bin} "
              "(build with: cargo build -p render --release)", file=sys.stderr)
        return 2
    render_cmd = [str(args.render_bin), *args.render_prefix_arg, "--instrument", args.instrument]

    rng = random.Random(args.seed)
    failed = []
    for i in range(args.cases):
        case = make_case(rng, i, args.duration_s, extreme=args.extreme)
        work = args.work_dir / f"case_{i:05d}"
        problems = run_case(case, render_cmd, work)
        if problems:
            failed.append({"case": i, "kind": case["kind"], "sample_rate": case["sample_rate"],
                           "problems": problems, "inputs": str(work)})
        elif not args.keep:
            shutil.rmtree(work, ignore_errors=True)

    summary = {"instrument": args.instrument, "seed": args.seed, "cases": args.cases,
               "duration_s": args.duration_s,
               "extreme": args.extreme,
               "failures": len(failed), "failed": failed,
               "limits": {"peak_max": PEAK_MAX, "dc_max": DC_MAX, "dc_window_s": DC_WINDOW_S}}
    args.summary.parent.mkdir(parents=True, exist_ok=True)
    args.summary.write_text(json.dumps(summary, indent=2) + "\n", encoding="utf-8", newline="\n")
    if args.metrics:
        args.metrics.parent.mkdir(parents=True, exist_ok=True)
        args.metrics.write_text(json.dumps({"stability.fuzz_failures": len(failed)}) + "\n",
                                encoding="utf-8", newline="\n")
    print(f"fuzz: {args.cases} cases, seed {args.seed}, {len(failed)} failures")
    for f in failed[:10]:
        print(f"  case {f['case']} ({f['kind']}, {f['sample_rate']} Hz): {'; '.join(f['problems'])}")
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())
