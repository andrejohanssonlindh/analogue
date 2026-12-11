"""P5.6: the filter cutoff control law takes its modulation depths from spec/routing.json,
and audio-rate cutoff FM (coefficients recomputed per sample) is stable, with alias at or
below the osc.sync_polymod bound within its scope (D-024)."""

import re
import sys
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools"))
import filter_fm_report  # noqa: E402
import json  # noqa: E402

ROUTING = json.loads((ROOT / "spec" / "routing.json").read_text(encoding="utf-8"))
SRC = (ROOT / "crates" / "dsp" / "src" / "filter_cv.rs").read_text(encoding="utf-8")


def const(name: str) -> float:
    m = re.search(rf"pub const {name}: f32 = ([0-9.]+)(?: / ([0-9.]+))?;", SRC)
    assert m, name
    return float(m.group(1)) / (float(m.group(2)) if m.group(2) else 1.0)


def test_depth_constants_match_routing():
    pm, wm = ROUTING["poly_mod"], ROUTING["wheel_mod"]
    d = pm["dest"]["filter"]
    assert const("PMOD_FILTER_GAIN") == d["r_ref"] / d["r_in"]
    assert const("PMOD_BUS_MAX_V") == pm["source_max_v"]["osc_b"] == pm["source_max_v"]["filt_env"]
    d = wm["dest"]["filter"]
    assert const("WMOD_FILTER_GAIN") == d["r_ref"] / d["r_in"]
    assert const("WMOD_BUS_MAX_V") == wm["source_max_v"]
    controls = json.loads((ROOT / "spec" / "controls.json").read_text(encoding="utf-8"))
    env = next(c for c in controls["controls"] if c["id"] == "filter_env_amount")
    assert const("ENV_AMOUNT_FULL_OCT") == env["value"]["at_max"]


def test_audio_rate_cutoff_fm():
    limit = tomllib.loads((ROOT / "tests" / "thresholds.toml").read_text(encoding="utf-8"))[
        "osc"]["sync_polymod"]["alias_db"]["max"]
    r = filter_fm_report.report()
    s = r["summary"]["4x"]
    assert s["all_depths"]["finite_and_bounded"], s
    assert s["in_scope"]["worst_alias_db"] <= limit, s
    # P5.6a (D-025): with the cutoff knee, full-depth poly-mod meets the bound too.
    assert s["all_depths"]["worst_alias_db"] <= limit, s
    assert not s["all_depths"]["cap_hit"], s
