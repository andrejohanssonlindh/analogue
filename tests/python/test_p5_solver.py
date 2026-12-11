"""P5.4: the chosen filter solver (Newton-Raphson, D-021) meets filter.solver.error_energy_db
against a tight-tolerance Newton-Raphson reference at the same rate (2x, 4x, 8x), over
drive and resonance sweeps; the comparison report is regenerated."""

import sys
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools"))
import filter_solver_report  # noqa: E402


def test_chosen_solver_meets_threshold():
    limit = tomllib.loads((ROOT / "tests" / "thresholds.toml").read_text(encoding="utf-8"))[
        "filter"]["solver"]["error_energy_db"]["max"]
    assert filter_solver_report.CHOSEN == "nr"
    r = filter_solver_report.report()
    same = r["summary"]["solver_error_same_rate"]
    for rate in (2, 4, 8):
        assert same[f"nr_{rate}x"]["worst_db"] <= limit, (rate, same[f"nr_{rate}x"])
    # Both candidates were measured, CPU included (D-021 compares them).
    assert set(r["ns_per_sample_96k"]) == {"nr", "lin"}
    dec = (ROOT / "DECISIONS.md").read_text(encoding="utf-8")
    assert "## D-021 " in dec
