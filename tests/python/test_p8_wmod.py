"""P8.2: wheel-mod depths in crates/dsp/src/wmod.rs come from spec/routing.json, and the
destination switches are the ones in spec/controls.json."""

import json
import re
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
ROUTING = json.loads((ROOT / "spec" / "routing.json").read_text(encoding="utf-8"))["wheel_mod"]
CONTROLS = json.loads((ROOT / "spec" / "controls.json").read_text(encoding="utf-8"))["controls"]
SRC = (ROOT / "crates" / "dsp" / "src" / "wmod.rs").read_text(encoding="utf-8")


def const(name: str) -> float:
    m = re.search(rf"pub const {name}: f32 = ([0-9.]+)(?: / ([0-9.]+))?;", SRC)
    assert m, name
    return float(m.group(1)) / (float(m.group(2)) if m.group(2) else 1.0)


def test_depths_match_routing():
    d = ROUTING["dest"]
    for key, name in (("freq_a", "WMOD_FREQ_A_GAIN"), ("freq_b", "WMOD_FREQ_B_GAIN"), ("pw_a", "WMOD_PW_GAIN"),
                      ("pw_b", "WMOD_PW_GAIN")):
        assert const(name) == d[key]["r_ref"] / d[key]["r_in"], key
    assert const("PW_STAGE_GAIN") == d["pw_a"]["chip_stage_gain"] == d["pw_b"]["chip_stage_gain"]
    # Expected depths at the full bus level.
    v = ROUTING["source_max_v"]
    assert abs(v * const("WMOD_FREQ_A_GAIN") - ROUTING["expected"]["freq_oct"]) < 1e-3
    pw = v * const("WMOD_PW_GAIN") * const("PW_STAGE_GAIN") / d["pw_a"]["full_scale_v"] * 100
    assert abs(pw - ROUTING["expected"]["pw_percent"]) < 0.01


def test_destination_switches_match_controls():
    ids = {c["id"] for c in CONTROLS if c["id"].startswith("wmod_") and c["kind"] == "switch"}
    fields = set(re.search(r"pub struct Dest \{(.*?)\}", SRC, re.S).group(1).split())
    names = {f.rstrip(":,") for f in fields if f.endswith(":")}
    assert {"wmod_" + n for n in names} == ids
