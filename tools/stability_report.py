#!/usr/bin/env python3
"""P13.2: long-run stability. Runs crates/engine/examples/stability.rs (held chord, slow
modulation, slop 1) and checks against tests/thresholds.toml:

- no non-finite samples;
- no level growth: every minute's RMS within stability.longrun_level_db of the median
  minute, and the last 10 minutes' mean within it of the first 10 (minute 1 excluded:
  envelopes and coupling settle);
- no DC growth: every minute's |mean| below stability.longrun_dc;
- drift within the slop setting: pooled RMS of all oscillators within
  drift.rms_cents_slop1, and no oscillator beyond stability.longrun_drift_peak_cents.

Usage: tools/stability_report.py [--minutes 60] [--seed 1] [--write]
(--write: reports/stability-longrun.json and reports/metrics/stability_longrun.json)
"""

from __future__ import annotations

import argparse
import json
import subprocess
import sys
import tempfile
import tomllib
from pathlib import Path

import numpy as np

ROOT = Path(__file__).resolve().parents[1]


def run(minutes: int, seed: int) -> dict:
    subprocess.run(["cargo", "build", "-q", "--release", "-p", "engine", "--example", "stability"],
                   cwd=ROOT, check=True)
    exe = ROOT / "target" / "release" / "examples" / "stability.exe"
    if not exe.exists():
        exe = exe.with_suffix("")
    with tempfile.TemporaryDirectory() as t:
        out = Path(t) / "raw.json"
        subprocess.run([str(exe), "--minutes", str(minutes), "--seed", str(seed), "--out", str(out)],
                       check=True)
        return json.loads(out.read_text(encoding="utf-8"))


def summarise(raw: dict) -> dict:
    rms = np.array(raw["minute_rms"][1:])
    dc = np.array(raw["minute_dc"])
    db = 20 * np.log10(rms / np.median(rms))
    k = min(10, len(rms) // 2)
    first_last_db = float(20 * np.log10(np.mean(rms[-k:]) / np.mean(rms[:k]))) if k else 0.0
    d = np.array(raw["drift_cents"])
    per_osc_rms = np.sqrt(np.mean(d ** 2, axis=1))
    return {
        "minutes": raw["minutes"], "seed": raw["seed"], "slop": raw["slop"],
        "non_finite": raw["non_finite"],
        "level_db_worst_minute": round(float(np.max(np.abs(db))), 3),
        "level_db_last_vs_first": round(first_last_db, 3),
        "dc_worst_minute": float(f"{np.max(np.abs(dc)):.3g}"),
        "dc_first_last": [float(f"{dc[1]:.3g}"), float(f"{dc[-1]:.3g}")],
        "drift_rms_cents_pooled": round(float(np.sqrt(np.mean(d ** 2))), 3),
        "drift_rms_cents_per_osc": [round(float(x), 3) for x in per_osc_rms],
        "drift_peak_cents": round(float(np.max(np.abs(d))), 3),
        "minute_rms": [round(float(x), 5) for x in raw["minute_rms"]],
    }


def problems(s: dict) -> list[str]:
    lim = tomllib.loads((ROOT / "tests" / "thresholds.toml").read_text(encoding="utf-8"))
    st, dr = lim["stability"], lim["drift"]["rms_cents_slop1"]
    p = []
    if s["non_finite"]:
        p.append(f"{s['non_finite']} non-finite samples")
    lv = st["longrun_level_db"]["max"]
    if s["level_db_worst_minute"] > lv or abs(s["level_db_last_vs_first"]) > lv:
        p.append(f"level moved {s['level_db_worst_minute']} / {s['level_db_last_vs_first']} dB > {lv}")
    if s["dc_worst_minute"] > st["longrun_dc"]["max"]:
        p.append(f"DC {s['dc_worst_minute']} > {st['longrun_dc']['max']}")
    if not dr["min"] <= s["drift_rms_cents_pooled"] <= dr["max"]:
        p.append(f"drift RMS {s['drift_rms_cents_pooled']} outside [{dr['min']}, {dr['max']}]")
    if s["drift_peak_cents"] > st["longrun_drift_peak_cents"]["max"]:
        p.append(f"drift peak {s['drift_peak_cents']} > {st['longrun_drift_peak_cents']['max']}")
    return p


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("--minutes", type=int, default=60)
    ap.add_argument("--seed", type=int, default=1)
    ap.add_argument("--write", action="store_true")
    a = ap.parse_args()
    s = summarise(run(a.minutes, a.seed))
    s["problems"] = problems(s)
    print(json.dumps({k: v for k, v in s.items() if k != "minute_rms"}, indent=2))
    if a.write:
        (ROOT / "reports" / "stability-longrun.json").write_text(json.dumps(s, indent=2) + "\n", encoding="utf-8", newline="\n")
        (ROOT / "reports" / "metrics" / "stability_longrun.json").write_text(json.dumps({
            "stability.longrun_level_db": max(s["level_db_worst_minute"], abs(s["level_db_last_vs_first"])),
            "stability.longrun_dc": s["dc_worst_minute"],
            "stability.longrun_drift_peak_cents": s["drift_peak_cents"],
        }) + "\n", encoding="utf-8", newline="\n")
    return 1 if s["problems"] else 0


if __name__ == "__main__":
    sys.exit(main())
