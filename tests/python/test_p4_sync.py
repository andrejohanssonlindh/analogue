"""P4.7: hard sync (OSC A to OSC B) with fractional-position BLEP/BLAMP meets the sync
alias threshold for ratios up to 1:8 at master f0 <= 2 kHz (saw, pulse; triangle
reported and held to the same bound)."""

import sys
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools"))
import osc_mod_report  # noqa: E402


def test_sync_alias_threshold():
    limit = tomllib.loads((ROOT / "tests" / "thresholds.toml").read_text(encoding="utf-8"))[
        "osc"]["sync_polymod"]["alias_db"]["max"]
    r = osc_mod_report.sync_report()
    assert r["worst_saw_pulse_db"] <= limit, r["worst_saw_pulse_db"]
    assert max(r["alias_db"]["tri"].values()) <= limit
    assert len(r["alias_db"]["saw"]) == len(osc_mod_report.SYNC_F0S) * len(osc_mod_report.SYNC_RATIOS)
