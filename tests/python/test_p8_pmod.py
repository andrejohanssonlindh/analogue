"""P8.3: poly-mod depths in crates/dsp/src/pmod.rs come from spec/routing.json, and
audio-rate cutoff FM through the real poly-mod path (OSC B triangle and saw, amounts 5 and
10, resonance up to 95 % of the self-oscillation knob) stays within filter.fm.alias_db at
4x (D-038)."""

import json
import re
import sys
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools"))
import pmod_fm_report  # noqa: E402

ROUTING = json.loads((ROOT / "spec" / "routing.json").read_text(encoding="utf-8"))["poly_mod"]
SRC = (ROOT / "crates" / "dsp" / "src" / "pmod.rs").read_text(encoding="utf-8")


def const(name: str) -> float:
    m = re.search(rf"pub const {name}: f32 = ([0-9._]+)(?: / ([0-9._]+))?;", SRC)
    assert m, name
    num = float(m.group(1).replace("_", ""))
    return num / (float(m.group(2).replace("_", "")) if m.group(2) else 1.0)


def test_depths_match_routing():
    d = ROUTING["dest"]
    assert const("PMOD_FREQ_A_GAIN") == d["freq_a"]["r_ref"] / d["freq_a"]["r_in"]
    assert const("PMOD_PW_A_GAIN") == d["pw_a"]["r_ref"] / d["pw_a"]["r_in"]
    assert const("PMOD_BUS_MAX_V") == ROUTING["source_max_v"]["osc_b"] == ROUTING["source_max_v"]["filt_env"]
    e = ROUTING["expected"]["osc_b"]
    assert abs(6.0 * const("PMOD_FREQ_A_GAIN") - e["freq_a_oct"]) < 1e-3
    assert abs(6.0 * const("PMOD_PW_A_GAIN") / d["pw_a"]["full_scale_v"] * 100 - e["pw_a_percent"]) < 0.1


def test_polymod_cutoff_fm_alias():
    limit = tomllib.loads((ROOT / "tests" / "thresholds.toml").read_text(encoding="utf-8"))[
        "filter"]["fm"]["alias_db"]["max"]
    r = pmod_fm_report.report()
    assert r["finite_and_bounded"], r
    assert r["worst_alias_db"] <= limit, {k: c["alias_db"] for k, c in r["cases"].items() if c["alias_db"] > limit}
