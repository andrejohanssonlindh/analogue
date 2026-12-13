"""S1.4: spec/skillet/controls.json in the engine form: it validates against the shared
schema and the semantic rules (sources from spec/skillet/sources.md, UNVERIFIED values
cite a DECISIONS entry), every knob has a value law, every jack a range and unit, the
buttons are momentary parameter buttons, the shifted functions are live controls, and
the generated files are current."""

import json
import sys
from pathlib import Path

import jsonschema

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools"))
import controls as ctl  # noqa: E402
import gen_patch  # noqa: E402
import instruments  # noqa: E402

SK = ROOT / "spec" / "skillet"
DATA = json.loads((SK / "controls.json").read_text(encoding="utf-8"))
BY = {c["id"]: c for c in DATA["controls"]}


def test_schema_and_semantic_rules():
    assert "preview" not in DATA
    jsonschema.validate(DATA, json.loads((ROOT / "spec" / "controls.schema.json").read_text(encoding="utf-8")))
    errors = ctl.validate(DATA, SK / "sources.md", program_slots=False)
    assert not errors, "\n".join(errors)


def test_every_knob_has_a_law_and_every_jack_a_range():
    for c in DATA["controls"]:
        if c["kind"] == "knob":
            assert {"unit", "curve", "at_min", "at_max"} <= set(c["value"]), c["id"]
            assert c["panel"]["min"] <= c["panel"]["default"] <= c["panel"]["max"], c["id"]
    for j in DATA["jacks"]:
        lo, hi = j["range"]
        assert lo < hi and j["unit"] == "V", j["id"]
    normals = {j["id"]: j.get("normal") for j in DATA["jacks"] if j.get("normal")}
    assert set(normals) == {"in_ext_audio", "in_vco_mod", "in_mix_1", "in_mix_2"}


def test_laws_follow_the_decisions():
    v = BY["vcf_cutoff"]["value"]
    assert (v["unit"], v["curve"], v["at_min"], v["at_max"]) == ("Hz", "exp", 20, 20000)
    v = BY["tempo"]["value"]
    assert (v["unit"], v["at_min"], v["at_max"], BY["tempo"]["decision"]) == ("BPM", 20, 300, "D-084")
    v = BY["eg_decay"]["value"]
    assert (v["at_min"], v["at_max"]) == (0.00125, 7.0)
    v = BY["lfo_rate"]["value"]
    assert (v["at_min"], v["at_max"]) == (0.1, 350)


def test_buttons_are_momentary_parameters_and_the_shifted_functions_live():
    buttons = [c for c in DATA["controls"] if c["kind"] == "button"]
    assert len(buttons) == 20
    assert all(c["button"]["mode"] == "momentary" and c["taper"] == "momentary" for c in buttons)
    assert BY["shift"]["button"].get("touch_latch") is True
    for id in ("swing_amount", "swing_interval", "clock_division", "live_ratchet", "octave", "step_gate", "step_glide"):
        c = BY[id]
        assert c["section"] == "shifted" and c["scope"] == "performance" and not c["programmable"], id
    assert len(BY["clock_division"]["value"]["choices"]) == 24
    assert BY["clock_division"]["value"]["choices"][BY["clock_division"]["panel"]["default"]] == "1/16"
    assert BY["octave"]["decision"] == "D-087"


def test_generated_files_are_current_and_skillet_is_an_engine():
    inst = instruments.INSTRUMENTS["skillet"]
    # S1.4 registered it without an engine; S2.6 built the engine.
    assert inst.engine and "skillet" in instruments.ENGINES and "skillet" not in instruments.PREVIEWS
    for path, text in gen_patch.outputs(inst).items():
        assert path.read_text(encoding="utf-8") == text, path
    rs = (ROOT / "crates" / "skillet" / "src" / "params.rs").read_text(encoding="utf-8")
    assert "Kind::Button" in rs and '"swing_amount"' in rs
