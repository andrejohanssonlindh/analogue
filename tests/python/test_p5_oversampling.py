"""P5.9: the oversampling report is generated from the Phase 5 measurements at 2x and 4x;
the chosen factor (D-028) meets every filter threshold it is measured against."""

import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools"))
import filter_os_report  # noqa: E402


def test_oversampling_report():
    r = filter_os_report.report()
    assert r["choice"] == "4x"
    assert r["all_pass"]["4x"], r["verdict"]["4x"]
    assert set(r["verdict"]["4x"]) == {"filter.linear.max_dev_db", "filter.selfosc.pitch_error_cents",
                                       "filter.fm.alias_db", "filter.solver.error_energy_db"}
    assert r["cpu"]["ns_per_output_sample_per_voice"]["4x"] > 0
    assert (ROOT / "reports" / "filter-oversampling.md").exists()
    assert "## D-028 " in (ROOT / "DECISIONS.md").read_text(encoding="utf-8")
