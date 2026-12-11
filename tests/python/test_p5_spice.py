"""P5.8a: the committed ngspice cross-check (reports/filter-spice.json, written by
tools/filter_spice_report.py with ngspice). Reads the report only, so it runs without
ngspice: SPICE and the DOP853 reference must agree far below the filter's own
discretisation error, and the Newton filter's error against SPICE must repeat its error
against the DOP853 reference (D-027)."""

import json
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
REPORT = ROOT / "reports" / "filter-spice.json"


def test_spice_agrees_with_continuous_reference():
    r = json.loads(REPORT.read_text(encoding="utf-8"))
    assert r["ngspice"].startswith("ngspice-")
    e = r["error_energy_db"]
    assert len(e["spice_vs_ct"]) == 8
    for case, db in e["spice_vs_ct"].items():
        # Independent integrators agree to well below the 4x filter's error (-48.5 dB
        # worst, D-027).
        assert db < -65.0, (case, db)
        # The two references differ by -69 to -95 dB, which moves a -75 dB filter error
        # by up to about 0.9 dB; 2 dB allows for that.
        assert abs(e["nr4x_vs_spice"][case] - e["nr4x_vs_ct"][case]) < 2.0, case
