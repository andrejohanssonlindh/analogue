"""P5.5 resonance report: self-oscillation pitch vs the filter control law (after the
service-style trim, SELF_OSC_TRIM_CENTS), level, THD and onset from silence, at
RESONANCE 10, 50 Hz-10 kHz; passband loss vs RESONANCE (D-022).

Runs crates/dsp/examples/filter_selfosc.rs at 4x (192 kHz, the rate D-019 requires) and
2x (96 kHz, for P5.9). Writes reports/filter-selfosc.json and
reports/metrics/filter_selfosc.json (filter.selfosc.pitch_error_cents: worst absolute
error at 4x).
"""

from __future__ import annotations

import json
import subprocess
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
RATES = {"4x": 192000, "2x": 96000}


def run(rate: int, knob: float = 10.0) -> dict:
    out = subprocess.run(["cargo", "run", "-q", "--release", "-p", "dsp", "--example",
                          "filter_selfosc", "--", str(rate), str(knob)],
                         cwd=ROOT, check=True, capture_output=True, text=True).stdout
    return json.loads(out)


def report() -> dict:
    res = {name: run(rate) for name, rate in RATES.items()}
    summary = {}
    for name, r in res.items():
        so = r["selfosc"]
        assert all(v is not None for v in so.values()), f"{name}: no oscillation"
        summary[name] = {
            "max_abs_pitch_error_cents": round(max(abs(v["cents"]) for v in so.values()), 3),
            "thd_pct_range": [min(v["thd_pct"] for v in so.values()),
                              max(v["thd_pct"] for v in so.values())],
            "rms_range": [min(v["rms"] for v in so.values()),
                          max(v["rms"] for v in so.values())],
            "onset_s_50hz": so["50"]["onset_s"],
        }
    r = {"knob": res["4x"]["knob"], "k": res["4x"]["k"], "summary": summary,
         "passband_db_vs_knob": res["4x"]["passband_db"],
         "selfosc": {name: v["selfosc"] for name, v in res.items()}}
    (ROOT / "reports" / "filter-selfosc.json").write_text(
        json.dumps(r, indent=2) + "\n", encoding="utf-8", newline="\n")
    (ROOT / "reports" / "metrics" / "filter_selfosc.json").write_text(
        json.dumps({"filter.selfosc.pitch_error_cents":
                    summary["4x"]["max_abs_pitch_error_cents"]}, indent=2) + "\n",
        encoding="utf-8", newline="\n")
    return r


if __name__ == "__main__":
    print(json.dumps(report()["summary"], indent=1))
