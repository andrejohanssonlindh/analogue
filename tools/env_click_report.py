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


def report() -> dict:
    with tempfile.TemporaryDirectory() as tmp:
        subprocess.run(["cargo", "run", "-q", "--release", "-p", "dsp", "--example", "env_clicks", "--", tmp],
                       cwd=ROOT, check=True)
        cases = {}
        for name in CASES:
            for f0 in F0S:
                y = np.fromfile(Path(tmp) / f"{name}_{f0:g}.f32", "<f4")
                clicks = measure_clicks.detect(y, FS)
                cases[f"{name}_{f0:g}"] = {
                    "count": len(clicks),
                    "clicks": [{"time_s": round(float(c["time_s"]), 4),
                                "re_programme_db": round(float(c["level_db"]) - PEAK_DBFS, 1)} for c in clicks],
                    "worst_re_programme_db": round(max((float(c["level_db"]) for c in clicks),
                                                       default=-200.0) - PEAK_DBFS, 1),
                }
    return {"task": "P6.4", "fs": FS, "source": "sine, 0.5 peak", "cases": cases}


def main() -> int:
    r = report()
    (ROOT / "reports" / "env-clicks.json").write_text(json.dumps(r, indent=2) + "\n", encoding="utf-8",
                                                      newline="\n")
    for k, v in r["cases"].items():
        print(f"{k:28s} {v['count']:2d}  worst {v['worst_re_programme_db']:7.1f} dB re programme")
    return 0


if __name__ == "__main__":
    sys.exit(main())
