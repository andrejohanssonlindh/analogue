"""P5.5: self-oscillation pitch follows the filter control law within
filter.selfosc.pitch_error_cents (50 Hz-10 kHz, RESONANCE 10, after the trim), starts from
silence via the internal noise, and the passband loses level as resonance rises."""

import math
import sys
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools"))
import filter_selfosc_report  # noqa: E402


def test_selfosc_pitch_level_and_passband():
    limit = tomllib.loads((ROOT / "tests" / "thresholds.toml").read_text(encoding="utf-8"))[
        "filter"]["selfosc"]["pitch_error_cents"]["max"]
    r = filter_selfosc_report.report()
    s4 = r["summary"]["4x"]
    assert s4["max_abs_pitch_error_cents"] <= limit, s4
    so = r["selfosc"]["4x"]
    assert set(so) == {"50", "100", "220", "440", "880", "1760", "3520", "5000", "7040",
                       "10000"}
    # Started from silence by the internal noise, at every pitch, within a second.
    assert all(v["onset_s"] < 1.0 for v in so.values())
    # A sine (V3320: THD-SINE 0.5 % typ, 1.5 % max) at a steady level.
    assert s4["thd_pct_range"][1] <= 1.5
    lo, hi = s4["rms_range"]
    assert 0.3 < lo and hi / lo < 1.05
    # Passband loss: 1/(1+k) below self-oscillation (k = 4 knob / 8, D-026).
    for knob, db in r["passband_db_vs_knob"].items():
        k = 4.0 * float(knob) / 8.0
        assert abs(db - 20 * math.log10(1 / (1 + k))) < 0.1, (knob, db)
