"""P4.3-P4.5: alias reports for each band-limiting candidate are generated, and each
candidate is a real improvement over the naive oscillator. Whether a candidate meets
the alias thresholds is decided in P4.6 (choice of method), not here."""

import subprocess
import sys
from pathlib import Path

import pytest

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools"))
import osc_alias_report  # noqa: E402

CANDIDATES = ["polyblep4", "minblep", "os2"]


@pytest.fixture(scope="module")
def naive():
    return osc_alias_report.report("naive")


@pytest.mark.parametrize("method", CANDIDATES)
def test_report_generated_and_better_than_naive(naive, method):
    r = osc_alias_report.report(method)
    assert (ROOT / "reports" / f"osc-alias-{method}.json").exists()
    for wave in osc_alias_report.WAVES:
        assert set(r["alias_db"][wave]) == {f"{f:g}" for f in osc_alias_report.F0S}
    # At 440 Hz every wave must be at least 20 dB cleaner than naive.
    for wave in osc_alias_report.WAVES:
        assert r["alias_db"][wave]["440"] <= naive["alias_db"][wave]["440"] - 20, wave


def test_minblep_table_is_current():
    r = subprocess.run([sys.executable, str(ROOT / "tools" / "design_minblep.py"), "--check"])
    assert r.returncode == 0


def test_minblep_kernel_stopband():
    import design_minblep
    assert design_minblep.stopband_db() >= 100.0


CHOSEN = "minblep"  # D-015


def test_chosen_method_meets_alias_thresholds():
    """P4.6: the chosen method meets every osc.alias threshold; writes the metrics file
    checked by tools/check.py."""
    import json
    r = osc_alias_report.report(CHOSEN)
    assert r["all_pass"], r["thresholds"]
    metrics = {k: v["worst_db"] for k, v in r["thresholds"].items()}
    (ROOT / "reports" / "metrics" / "osc_alias.json").write_text(
        json.dumps(metrics, indent=2) + "\n", encoding="utf-8", newline="\n")
    src = (ROOT / "crates" / "dsp" / "src" / "blosc.rs").read_text(encoding="utf-8")
    assert "pub type VoiceOsc = BlOsc<MinBlep>;" in src
    assert "D-015" in (ROOT / "DECISIONS.md").read_text(encoding="utf-8")
