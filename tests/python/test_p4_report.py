"""P4.11: the Phase 4 report exists with the alias plots PLAN section 5 P4 asks for, and its
metric table matches the current measured metrics (regenerate with
tools/phase4_report.py after any change)."""

import json
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
PLOTS = ["alias_vs_f0.png", "saw_spectra.png", "sync_alias.png", "polymod_alias.png"]


def test_report_has_plots_and_current_metrics():
    md = (ROOT / "reports" / "phase4.md").read_text(encoding="utf-8")
    for p in PLOTS:
        assert (ROOT / "reports" / "phase4" / p).stat().st_size > 10_000
        assert f"phase4/{p}" in md
    metrics = {}
    for f in (ROOT / "reports" / "metrics").glob("*.json"):
        metrics.update(json.loads(f.read_text(encoding="utf-8")))
    for k, v in metrics.items():
        if k.split(".")[0] in ("osc", "tuning", "drift"):
            assert f"| {k} | {v} |" in md, k
