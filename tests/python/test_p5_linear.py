"""P5.1: the linear ladder (TPT core + warp correction, D-019) matches the analog 4-pole
prototype within filter.linear.max_dev_db at the 4x internal rate."""

import sys
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools"))
import filter_response_report  # noqa: E402


def test_linear_response_threshold():
    limit = tomllib.loads((ROOT / "tests" / "thresholds.toml").read_text(encoding="utf-8"))[
        "filter"]["linear"]["max_dev_db"]["max"]
    r = filter_response_report.report()["max_dev_db"]
    assert r["4x_worst_db"] <= limit, r["4x"]
    # Low cutoffs are near-exact at either rate.
    for key in ("2x", "4x"):
        for k in ("0", "1", "2", "3"):
            assert r[key][f"100:{k}"] < 0.01 and r[key][f"300:{k}"] < 0.05
