"""P1.11: modulation depth constants agree with the summing resistors they come from.

spec/routing.json holds the summing-resistor values read from the schematics and the
provisional maximum source voltages chosen in D-008. Depths are derived, never typed in
twice: this test recomputes every depth from the resistors and checks the `expected`
values that SPEC.md and D-008 quote, and the ratios between destinations.
DSP code that applies these depths must read them from routing.json (or code generated
from it), so the test also guards the DSP constants.
"""

import json
import math
import re
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
ROUTING = json.loads((ROOT / "spec" / "routing.json").read_text(encoding="utf-8"))


def gain(dest):
    """Volts (or octaves, at 1 V/oct) at the destination per volt of source."""
    return dest["r_ref"] / dest["r_in"]


def test_poly_mod_depths_follow_resistors():
    pm = ROUTING["poly_mod"]
    d = pm["dest"]
    v = pm["source_max_v"]
    assert math.isclose(gain(d["freq_a"]), 100 / 301, rel_tol=1e-9)
    assert math.isclose(gain(d["filter"]), 100 / 54.9, rel_tol=1e-9)
    ratio = gain(d["filter"]) / gain(d["freq_a"])
    assert math.isclose(ratio, 5.48, rel_tol=2e-3)  # verifier P1 finding 2
    for src, vmax in v.items():
        exp = pm["expected"][src]
        assert math.isclose(vmax * gain(d["freq_a"]), exp["freq_a_oct"], rel_tol=5e-3), src
        assert math.isclose(vmax * gain(d["filter"]), exp["filter_oct"], rel_tol=5e-3), src
        pw = vmax * gain(d["pw_a"]) / d["pw_a"]["full_scale_v"] * 100
        assert math.isclose(pw, exp["pw_a_percent"], rel_tol=5e-3), src


def test_wheel_mod_depths_follow_resistors():
    wm = ROUTING["wheel_mod"]
    d, vmax, exp = wm["dest"], wm["source_max_v"], wm["expected"]
    assert d["freq_a"]["r_in"] == d["freq_b"]["r_in"] == 182e3
    assert math.isclose(vmax * gain(d["freq_a"]), exp["freq_oct"], rel_tol=5e-3)
    assert math.isclose(vmax * gain(d["filter"]), exp["filter_oct"], rel_tol=5e-3)
    assert math.isclose(gain(d["filter"]) / gain(d["freq_a"]), 182 / 13.3, rel_tol=1e-9)


def test_master_summer_rev32():
    ms = ROUTING["master_summer"]
    assert ms["revision"] == "3.2" and ms["sheet"] == "SD354"
    span_v = ms["master_tune_wiper_span_v"] * ms["r_feedback"] / ms["master_tune_r_in"]
    assert math.isclose(span_v * 12 / 2, ms["expected"]["master_tune_semitones"], rel_tol=5e-3)
    assert math.isclose(ms["r_feedback"] / ms["pitch_wheel_r_in"],
                        ms["expected"]["pitch_wheel_gain"], rel_tol=1e-9)


def test_controls_and_decisions_quote_the_same_numbers():
    controls = json.loads((ROOT / "spec" / "controls.json").read_text(encoding="utf-8"))
    mt = next(c for c in controls["controls"] if c["id"] == "master_tune")
    exp = ROUTING["master_summer"]["expected"]["master_tune_semitones"]
    assert math.isclose(mt["value"]["at_max"], exp, rel_tol=5e-3)
    assert math.isclose(mt["value"]["at_min"], -exp, rel_tol=5e-3)
    dec = (ROOT / "DECISIONS.md").read_text(encoding="utf-8")
    d008 = dec[dec.index("## D-008"):dec.index("## D-009")]
    assert "spec/routing.json" in d008
    assert "×1.82 of those" not in d008
    for src in ROUTING["poly_mod"]["expected"].values():
        assert re.search(rf"±?{src['filter_oct']:.1f} oct", d008), src
