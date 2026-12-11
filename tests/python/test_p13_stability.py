"""P13.2: long-run stability (tools/stability_report.py, D-047).

The 60-minute run takes about 9 minutes, so check.py does not repeat it: the committed
reports/stability-longrun.json must be a full 60-minute run with no problems against the
current thresholds. A 2-minute run here checks that the tool and engine still agree
(no non-finite samples, no DC, level steady); drift statistics need the full hour."""

import json
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools"))

import stability_report  # noqa: E402


def test_committed_60_minute_run_passes():
    s = json.loads((ROOT / "reports" / "stability-longrun.json").read_text(encoding="utf-8"))
    assert s["minutes"] >= 60 and s["slop"] == 1.0
    assert stability_report.problems(s) == []


def test_short_run_is_clean():
    s = stability_report.summarise(stability_report.run(2, 1))
    assert s["non_finite"] == 0
    assert s["dc_worst_minute"] < 1e-3
    assert s["minute_rms"][0] > 0.01
