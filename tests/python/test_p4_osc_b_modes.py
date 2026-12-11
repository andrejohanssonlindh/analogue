"""P4.9: OSC B LO FREQ and keyboard-off modes. The rendered oscillator's frequency at the
panel extremes matches the ranges in spec/controls.json (D-005 pitch reference, D-007
knob codes, D-017 LO FREQ / keyboard-off), and the LO FREQ range agrees with the manuals.
Writes reports/osc-range.json."""

import json
import subprocess
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
C0_HZ = 16.351598  # D-005
KEY_MAX_V = 5.0  # keyboard C0..C5 [S2 4-11]
REL_TOL = 1e-4  # 0.17 cent


def _controls() -> dict:
    data = json.loads((ROOT / "spec" / "controls.json").read_text(encoding="utf-8"))
    return {c["id"]: c for c in data["controls"]}


def _render() -> dict:
    out = subprocess.run(
        ["cargo", "run", "-q", "-p", "dsp", "--release", "--example", "osc_range"],
        cwd=ROOT, check=True, capture_output=True, text=True).stdout
    r = json.loads(out)
    (ROOT / "reports" / "osc-range.json").write_text(json.dumps(r, indent=2) + "\n",
                                                     encoding="utf-8", newline="\n")
    return r


def _expected(c: dict) -> dict:
    semis = lambda cid, end: c[cid]["value"][end] / 12.0  # noqa: E731
    lo = c["osc_b_lo_freq"]["effect"]
    knob_max = semis("osc_b_freq", "at_max")
    return {
        "a_key0_knob0": semis("osc_a_freq", "at_min"),
        "a_key5_knob10": KEY_MAX_V + semis("osc_a_freq", "at_max"),
        "b_key0_knob0": semis("osc_b_freq", "at_min"),
        "b_key5_knob10": KEY_MAX_V + knob_max,
        "b_key0_knob0_fine10": c["osc_b_fine"]["value"]["at_max"] / 12.0,
        "b_kbdoff_key0_knob0": 0.0,
        "b_kbdoff_key5_knob0": 0.0,
        "b_kbdoff_key0_knob10": knob_max,
        "b_kbdoff_key5_knob10": knob_max,
        "b_lo_kbdoff_key0_knob0": lo["offset_v"],
        "b_lo_kbdoff_key5_knob0": lo["offset_v"],
        "b_lo_kbdoff_key0_knob10": lo["offset_v"] + lo["knob_range_v"],
        "b_lo_kbdon_key3_knob0": 3.0 + lo["offset_v"],
        "b_lo_kbdon_key5_knob10": KEY_MAX_V + lo["offset_v"] + lo["knob_range_v"],
    }


def test_rendered_ranges_match_controls():
    c = _controls()
    r = _render()
    exp = _expected(c)
    assert set(r) == set(exp)
    for name, volts in exp.items():
        hz = C0_HZ * 2.0 ** volts
        got = r[name]["measured_hz"]
        assert abs(got / hz - 1.0) < REL_TOL, (name, got, hz)


def test_keyboard_off_ignores_the_key():
    r = json.loads((ROOT / "reports" / "osc-range.json").read_text(encoding="utf-8"))
    for knob in ("knob0", "knob10"):
        assert r[f"b_kbdoff_key0_{knob}"]["measured_hz"] == r[f"b_kbdoff_key5_{knob}"]["measured_hz"]
    assert r["b_lo_kbdoff_key0_knob0"]["measured_hz"] == r["b_lo_kbdoff_key5_knob0"]["measured_hz"]


def test_lo_freq_range_agrees_with_the_manuals():
    c = _controls()
    lo = c["osc_b_lo_freq"]["effect"]
    f_lo = C0_HZ * 2.0 ** lo["offset_v"]
    f_hi = C0_HZ * 2.0 ** (lo["offset_v"] + lo["knob_range_v"])
    stated_lo, stated_hi = lo["range_hz_stated"]  # 0.1-40 Hz fixed [S2 4-4]
    # The model must reach the stated ends and overshoot them by less than 25 %.
    assert stated_lo / 1.25 < f_lo <= stated_lo
    assert stated_hi <= f_hi < stated_hi * 1.25
    assert c["osc_b_lo_freq"]["decision"] == "D-017"
    assert c["osc_b_kbd"]["decision"] == "D-017"
