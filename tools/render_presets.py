#!/usr/bin/env python3
"""P12.1/P12.2, K5.2: render every factory preset with a demo phrase for its kind and measure it.

Per instrument with a bank (tools/instruments.py), writes the renders (gitignored; for Fivefold
reports/presets/<name>.wav) and the report (reports/presets.json; Kettle's
reports/presets-kettle.json): per preset the
peak, RMS, non-finite count and integrated loudness (ITU-R BS.1770-4: K-weighting,
400 ms blocks, 75 % overlap, -70 LUFS absolute and -10 LU relative gates), plus the
set's median loudness and each preset's distance from it.

Usage: tools/render_presets.py [--instrument <id>] [--only <substring>]
(no --instrument: every instrument with a factory bank)
"""

from __future__ import annotations

import argparse
import hashlib
import json
import subprocess
import sys
import tempfile
from pathlib import Path

import numpy as np
import soundfile as sf
from scipy.signal import lfilter

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "tools"))
import instruments  # noqa: E402

RATE = 48_000
SEED = 1


def _on(t, n, v=100):
    return {"t": t, "type": "note_on", "note": n, "velocity": v}


def _off(t, n):
    return {"t": t, "type": "note_off", "note": n}


def _set(t, i, v):
    return {"t": t, "type": "set", "id": i, "value": v}


def _phrase(notes, step, gate):
    ev = []
    for i, n in enumerate(notes):
        ev += [_on(i * step, n), _off(i * step + gate, n)]
    return ev


CHORD = [48, 55, 60, 64]
DEMOS = {
    # 2.5 s chord, then the release tail.
    "chord": lambda: {"duration_s": 5.0, "events": [_on(0, n) for n in CHORD] + [_off(2.5, n) for n in CHORD]},
    "chord-wheel": lambda: {"duration_s": 5.0, "events": [_on(0, n) for n in CHORD]
                            + [_set(1.0, "mod_wheel", 0.7)] + [_off(2.5, n) for n in CHORD]},
    # Overlapping notes so unison presets glide.
    "lead": lambda: {"duration_s": 3.5, "events": _phrase([60, 64, 67, 72, 67, 64], 0.4, 0.45)},
    "lead-wheel": lambda: {"duration_s": 3.5, "events": [_set(0.0, "mod_wheel", 0.0), _set(1.2, "mod_wheel", 0.6)]
                           + _phrase([60, 64, 67, 72, 67, 64], 0.4, 0.45)},
    "bass": lambda: {"duration_s": 3.0, "events": _phrase([48, 48, 55, 53, 48, 60], 0.4, 0.25)},
    "bass-wheel": lambda: {"duration_s": 3.0, "events": [_set(0.0, "mod_wheel", 0.5)]
                           + _phrase([48, 48, 55, 53, 48, 60], 0.4, 0.25)},
    "bells": lambda: {"duration_s": 4.0, "events": _phrase([72, 79, 76, 84], 0.6, 0.1)},
    "hits": lambda: {"duration_s": 2.5, "events": _phrase([48, 48, 50, 48, 45, 48], 0.35, 0.05)},
    # Sequencer instruments: RUN from the first step for `run` seconds, then the tail.
    "pattern": lambda: _pattern(4.0),
    "pattern-long": lambda: _pattern(6.0),
    # A sequencer started and stopped by a momentary RUN/STOP button (S5.4).
    "run-stop": lambda: {"duration_s": 5.0, "events": [_set(0.0, "run_stop", 1), _set(0.01, "run_stop", 0),
                                                        _set(4.0, "run_stop", 1), _set(4.01, "run_stop", 0)]},
    # One held note, then its release.
    "hold": lambda: {"duration_s": 6.0, "events": [_on(0.0, 48), _off(4.5, 48)]},
    # A sequencer started and stopped by a latching PLAY switch (C5.2).
    "play": lambda: {"duration_s": 5.5, "events": [_set(0.0, "play", 1), _set(4.5, "play", 0)]},
    # Nothing to play: the program sounds by itself (envelopes held open, C5.2).
    "drone": lambda: {"duration_s": 5.0, "events": []},
    # Curdle (CU1.6): a chord held long enough to curdle and bond, then its release.
    "chord-hold": lambda: {"duration_s": 9.0, "events": [_on(0, n) for n in CHORD] + [_off(6.5, n) for n in CHORD]},
    # One low note held long: a far-down swarm of clicks falling into time.
    "crowd": lambda: {"duration_s": 9.0, "events": [_on(0.0, 48), _off(8.0, 48)]},
    # A held note with the MOD wheel (coupling) swelling up and back down.
    "wheel-swell": lambda: {"duration_s": 8.0, "events": [_set(0.0, "mod_wheel", 0.0), _on(0.0, 52)]
                            + [_set(0.5 + 0.25 * i, "mod_wheel", round(min(i, 24 - i) / 12, 3)) for i in range(25)]
                            + [_off(7.0, 52)]},
}


def _pattern(run: float) -> dict:
    return {"duration_s": run + 1.0, "events": [_set(0.0, "run", 1), _set(run, "run", 0)]}


def bank(inst: instruments.Instrument) -> list[dict]:
    """The instrument's factory bank index entries (file paths relative to inst.presets)."""
    return json.loads((inst.presets / "index.json").read_text(encoding="utf-8"))["presets"]


def with_bank() -> list[instruments.Instrument]:
    return [i for i in instruments.ENGINES.values() if i.presets and (i.presets / "index.json").exists()]

# K-weighting at 48 kHz (BS.1770-4, table 1 and 2).
K1 = ([1.53512485958697, -2.69169618940638, 1.19839281085285], [1.0, -1.69065929318241, 0.73248077421585])
K2 = ([1.0, -2.0, 1.0], [1.0, -1.99004745483398, 0.99007225036621])


def integrated_lufs(x: np.ndarray) -> float:
    """Integrated loudness, LUFS: mono, or stereo (frames × 2) as BS.1770 sums the
    channels' mean squares (left and right weighted 1). -inf for silence."""
    y = lfilter(*K2, lfilter(*K1, x.astype(np.float64), axis=0), axis=0)
    block, hop = int(0.4 * RATE), int(0.1 * RATE)
    if len(y) < block:
        return float("-inf")
    z = np.array([np.sum(np.mean(y[i:i + block] ** 2, axis=0)) for i in range(0, len(y) - block + 1, hop)])
    lk = -0.691 + 10 * np.log10(np.maximum(z, 1e-30))
    g = z[lk > -70.0]
    if g.size == 0:
        return float("-inf")
    rel = -0.691 + 10 * np.log10(np.mean(g)) - 10.0
    g = z[(lk > -70.0) & (lk > rel)]
    return float(-0.691 + 10 * np.log10(np.mean(g)))


def render_exe() -> Path:
    subprocess.run(["cargo", "build", "-q", "--release", "-p", "render"], cwd=ROOT, check=True)
    exe = ROOT / "target" / "release" / "render.exe"
    return exe if exe.exists() else exe.with_suffix("")


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("--instrument", choices=sorted(instruments.ENGINES))
    ap.add_argument("--only")
    a = ap.parse_args()
    exe = render_exe()
    for inst in [instruments.get(a.instrument)] if a.instrument else with_bank():
        render_bank(inst, exe, a.only)
    return 0


def render_bank(inst: instruments.Instrument, exe: Path, only: str | None = None) -> None:
    index = bank(inst)
    out_dir = inst.preset_renders
    out_dir.mkdir(parents=True, exist_ok=True)
    rows = []
    with tempfile.TemporaryDirectory() as t:
        for e in index:
            if only and only.lower() not in e["name"].lower():
                continue
            ev = Path(t) / "events.json"
            ev.write_text(json.dumps(DEMOS[e["demo"]]()), encoding="utf-8")
            wav = out_dir / (Path(e["file"]).stem + ".wav")
            subprocess.run([str(exe), "--instrument", inst.id, "--patch", str(inst.presets / e["file"]), "--events", str(ev),
                            "--out", str(wav), "--sample-rate", str(RATE), "--seed", str(SEED)],
                           cwd=ROOT, check=True, capture_output=True)
            x, _ = sf.read(wav, dtype="float32")
            finite = np.isfinite(x)
            xf = np.where(finite, x, 0.0)
            rows.append({
                "file": e["file"], "name": e["name"], "category": e["category"], "demo": e["demo"],
                "sha256": hashlib.sha256((inst.presets / e["file"]).read_bytes()).hexdigest()[:16],
                "peak": round(float(np.max(np.abs(xf))), 4),
                "rms": round(float(np.sqrt(np.mean(xf.astype(np.float64) ** 2))), 5),
                "non_finite": int((~finite).sum()),
                "lufs": round(integrated_lufs(xf), 2),
            })
            print(f"{e['name']:<20} peak {rows[-1]['peak']:.3f}  {rows[-1]['lufs']:7.2f} LUFS")
    med = float(np.median([r["lufs"] for r in rows]))
    for r in rows:
        r["lu_from_median"] = round(r["lufs"] - med, 2)
    if not only:
        rep = {"sample_rate": RATE, "seed": SEED, "median_lufs": round(med, 2), "presets": rows}
        inst.preset_report.write_text(json.dumps(rep, indent=2) + "\n", encoding="utf-8", newline="\n")
    print(f"{inst.name}: median {med:.2f} LUFS")


if __name__ == "__main__":
    sys.exit(main())
