"""P6.1: ADSR segment times vs the D-006 knob law across the full range.

Runs crates/dsp/examples/env_times (48 kHz, knobs 0..10 in 0.5 steps) and writes
reports/env-times.json and reports/metrics/env.json
(env.segment_time_error_pct: worst absolute error of attack, decay and release time
vs t(k) = 10^(-2.82 + 0.45 k) s, in percent).

Usage: .venv/Scripts/python tools/env_report.py
"""

from __future__ import annotations

import json
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]


def report() -> dict:
    out = subprocess.run(
        ["cargo", "run", "-q", "--release", "-p", "dsp", "--example", "env_times"],
        cwd=ROOT, check=True, capture_output=True, text=True,
    ).stdout
    rows = json.loads(out)
    worst = 0.0
    for r in rows:
        for seg in ("attack_s", "decay_s", "release_s"):
            err = abs(r[seg] / r["law_s"] - 1.0) * 100.0
            r[seg.replace("_s", "_err_pct")] = round(err, 3)
            worst = max(worst, err)
    return {"task": "P6.1", "fs": 48_000, "rows": rows,
            "summary": {"worst_error_pct": round(worst, 3)}}


def main() -> int:
    r = report()
    (ROOT / "reports" / "env-times.json").write_text(json.dumps(r, indent=2) + "\n",
                                                     encoding="utf-8", newline="\n")
    (ROOT / "reports" / "metrics" / "env.json").write_text(
        json.dumps({"env.segment_time_error_pct": r["summary"]["worst_error_pct"]}) + "\n",
        encoding="utf-8", newline="\n")
    print(json.dumps(r["summary"]))
    return 0


if __name__ == "__main__":
    sys.exit(main())
