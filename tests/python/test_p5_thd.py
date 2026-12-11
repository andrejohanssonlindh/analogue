"""P5.5a: with the section asymmetry, pass-band distortion is predominantly second
harmonic (V3320 [S10 p4]) at RESONANCE 0 for every drive and cutoff tested."""

import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools"))
import filter_thd_report  # noqa: E402


def test_second_harmonic_dominates_passband():
    r = filter_thd_report.report()
    assert r["asym"] < 0
    res0 = [row for row in r["rows"] if row["knob"] == 0]
    assert len(res0) == 10
    for row in res0:
        assert row["h2_db"] > row["h3_db"], row
    assert r["min_h2_minus_h3_db_res0"] >= 6.0
