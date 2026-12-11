"""P5.8: the nonlinear ladder against its continuous-time model (D-027, in place of an
ngspice behavioural netlist). Large drive must add no error beyond the linear
discretisation error, and that error must fall at second order (about 12 dB) from 2x
to 4x."""

import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools"))
import filter_ct_report  # noqa: E402


def test_large_signal_matches_continuous_model():
    r = filter_ct_report.report()
    e = r["error_energy_db"]
    for rate in ("2x", "4x"):
        for fc in filter_ct_report.FCS:
            for knob in filter_ct_report.KNOBS:
                lo = e[rate][f"d0.5_fc{fc:g}_r{knob:g}"]
                hi = e[rate][f"d4_fc{fc:g}_r{knob:g}"]
                assert hi <= lo + 3.0, (rate, fc, knob, lo, hi)
    for case, v4 in e["4x"].items():
        assert v4 <= e["2x"][case] - 9.0, (case, v4, e["2x"][case])
