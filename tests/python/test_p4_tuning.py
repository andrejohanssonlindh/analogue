"""P4.1: exponential converter tuning accuracy.

Runs crates/dsp/examples/osc_tuning.rs, which plays every semitone C0-C8 through
dsp::expconv (converter + TUNE bias table) for several voices and slop settings, and
prints the pitch error in cents against equal temperament (A4 = 440 Hz, D-005).
Writes reports/metrics/tuning.json (threshold tuning.pitch_error_cents, slop = 0) and
reports/osc-tuning.json (all slop settings, for information).
"""

import json
import subprocess
from pathlib import Path

import pytest

ROOT = Path(__file__).resolve().parents[2]


@pytest.fixture(scope="module")
def table():
    out = subprocess.run(
        ["cargo", "run", "-q", "--release", "-p", "dsp", "--example", "osc_tuning"],
        cwd=ROOT, check=True, capture_output=True, text=True,
    ).stdout
    data = json.loads(out)
    (ROOT / "reports" / "osc-tuning.json").write_text(
        json.dumps(data, indent=2) + "\n", encoding="utf-8", newline="\n")
    metrics = {"tuning.pitch_error_cents": data["slop_0"]["tuned_max_abs_cents"]}
    (ROOT / "reports" / "metrics").mkdir(parents=True, exist_ok=True)
    (ROOT / "reports" / "metrics" / "tuning.json").write_text(
        json.dumps(metrics, indent=2) + "\n", encoding="utf-8", newline="\n")
    return data


def test_slop0_is_within_one_cent(table):
    assert table["slop_0"]["tuned_max_abs_cents"] <= 1.0


def test_tune_corrects_tolerances(table):
    """With component tolerances (slop 1, 2) TUNE must pull every oscillator to within
    half a DAC step (1/256 semitone = 0.39 cent) at the measured points C3-C9, and the
    untuned error must be much larger than the tuned one (the model is not trivial)."""
    for key in ("slop_1", "slop_2"):
        row = table[key]
        assert row["tuned_at_measured_points_max_abs_cents"] <= 0.40, row
        assert row["untuned_max_abs_cents"] > 10 * row["tuned_max_abs_cents"], row


def test_high_octaves_go_flat_untuned(table):
    """Bulk emitter resistance makes the raw converter go flat at the top [S5 p4]."""
    row = table["slop_1"]
    assert row["bulk_only_c9_cents"] < -1.0
    assert row["bulk_only_c3_cents"] > -0.1
