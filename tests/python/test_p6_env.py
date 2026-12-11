"""P6.1: ADSR attack, decay and release times follow the D-006 knob law across the full
range (knobs 0..10) within env.segment_time_error_pct."""

import sys
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools"))
import env_report  # noqa: E402


def test_segment_times_follow_the_knob_law():
    limit = tomllib.loads((ROOT / "tests" / "thresholds.toml").read_text(encoding="utf-8"))
    limit = limit["env"]["segment_time_error_pct"]["max"]
    r = env_report.report()
    assert len(r["rows"]) == 21
    assert r["summary"]["worst_error_pct"] <= limit, r["summary"]
