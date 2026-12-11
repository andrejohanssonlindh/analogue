"""P6.4 click behaviour of the amplifier envelope + final VCA (D-032).

Renders crates/dsp/examples/env_clicks (a 0.5-peak sine, the click detector's valid
source per D-002, at 110 / 440 / 880 Hz) and runs tools/measure_clicks.py on each case.
Levels are reported re the programme peak (0.5 = -6.02 dBFS). Writes
reports/env-clicks.json (no metric; criteria in tests/python/test_p6_clicks.py, D-032).

Usage: .venv/Scripts/python tools/env_click_report.py
"""

from __future__ import annotations

import json
import subprocess
import sys
import tempfile
from pathlib import Path

import numpy as np

ROOT = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(ROOT / "tools"))
import measure_clicks  # noqa: E402

FS = 48_000
F0S = (110.0, 440.0, 880.0)
CASES = ("moderate", "retrigger_in_release", "retrigger_in_attack", "release_switch_off",
         "fastest_attack", "instant_gate")
PEAK_DBFS = 20 * np.log10(0.5)


PHASES = 4  # events shifted by 0, 1/8, 1/4, 3/8 cycle (P6.4a)


def report() -> dict:
    with tempfile.TemporaryDirectory() as tmp:
        out = subprocess.run(["cargo", "run", "-q", "--release", "-p", "dsp", "--example", "env_clicks", "--", tmp],
                             cwd=ROOT, check=True, capture_output=True, text=True).stdout
        bounds = json.loads(out)
        cases = {}
        for name in CASES:
            for f0 in F0S:
                per_phase = []
                for k in range(PHASES):
                    rid = f"{name}_{f0:g}_p{k}"
                    y = np.fromfile(Path(tmp) / f"{rid}.f32", "<f4")
                    clicks = measure_clicks.detect(y, FS)
                    b = np.asarray(bounds[rid], dtype=float)
                    rows = []
                    for c in clicks:
                        t = float(c["peak_time_s"])
                        rows.append({"time_s": round(float(c["time_s"]), 4), "peak_time_s": round(t, 4),
                                     "re_programme_db": round(float(c["level_db"]) - PEAK_DBFS, 1),
                                     "from_boundary_ms": round(float(np.min(np.abs(b - t))) * 1e3, 2)
                                     if len(b) else None})
                    per_phase.append({"phase_eighths": k, "clicks": rows,
                                      "worst_re_programme_db": max((r["re_programme_db"] for r in rows),
                                                                   default=-200.0)})
                cases[f"{name}_{f0:g}"] = {
                    "worst_re_programme_db": max(p["worst_re_programme_db"] for p in per_phase),
                    "phases": per_phase,
                }
    return {"task": "P6.4", "fs": FS, "source": "sine, 0.5 peak",
            "phases": "events shifted by 0, 1/8, 1/4, 3/8 cycle", "cases": cases}


def main() -> int:
    r = report()
    (ROOT / "reports" / "env-clicks.json").write_text(json.dumps(r, indent=2) + "\n", encoding="utf-8",
                                                      newline="\n")
    for k, v in r["cases"].items():
        per = " ".join(f"{p['worst_re_programme_db']:7.1f}" for p in v["phases"])
        far = max((c["from_boundary_ms"] or 0 for p in v["phases"] for c in p["clicks"]), default=0)
        print(f"{k:28s} worst {v['worst_re_programme_db']:7.1f}  per phase {per}  max from boundary {far} ms")
    return 0


if __name__ == "__main__":
    sys.exit(main())
