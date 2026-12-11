"""P4.10: oscillator drift within the PLAN section 7 target at slop 1 and zero at slop 0;
seeded start phases; rendered pitch follows the drift (D-018). Writes
reports/osc-drift.json and reports/metrics/drift.json."""

import json
import subprocess
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]


def _run() -> dict:
    out = subprocess.run(
        ["cargo", "run", "-q", "-p", "dsp", "--release", "--example", "osc_drift"],
        cwd=ROOT, check=True, capture_output=True, text=True).stdout
    r = json.loads(out)
    (ROOT / "reports" / "osc-drift.json").write_text(json.dumps(r, indent=2) + "\n",
                                                     encoding="utf-8", newline="\n")
    metrics = {
        "drift.rms_cents_slop1": round(r["slop_1"]["rms_cents"], 4),
        "drift.rms_cents_slop0": round(r["slop_0"]["rms_cents"], 4),
        "drift.tracking_error_cents": round(r["audio"]["max_window_error_cents"], 4),
    }
    (ROOT / "reports" / "metrics" / "drift.json").write_text(
        json.dumps(metrics, indent=2) + "\n", encoding="utf-8", newline="\n")
    return r


def test_drift_magnitude_and_start_phase():
    r = _run()
    assert r["slop_0"]["rms_cents"] == 0.0 and r["slop_0"]["max_abs_cents"] == 0.0
    assert 0.5 <= r["slop_1"]["rms_cents"] <= 3.0
    # Drift scales with slop.
    assert abs(r["slop_2"]["rms_cents"] / r["slop_1"]["rms_cents"] - 2.0) < 1e-3
    assert all(p == 0.0 for p in r["slop_0"]["start_phases"])
    ph = r["slop_1"]["start_phases"]
    assert len(set(ph)) == len(ph) and all(0.0 <= p < 1.0 for p in ph)
    assert r["audio"]["max_window_error_cents"] < 0.05


def test_drift_is_reproducible():
    a = subprocess.run(["cargo", "run", "-q", "-p", "dsp", "--release", "--example", "osc_drift"],
                       cwd=ROOT, check=True, capture_output=True, text=True).stdout
    b = (ROOT / "reports" / "osc-drift.json").read_text(encoding="utf-8")
    assert json.loads(a) == json.loads(b)
