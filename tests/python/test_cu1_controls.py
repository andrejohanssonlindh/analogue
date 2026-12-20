"""CU1.1: spec/curdle/controls.json (D-204) validates against the shared schema and the
semantic rules, every knob has its law and cites D-204 (Curdle is post-original: no
UNVERIFIED values), the selectors are stepped, Curdle is registered with an engine, and the
generated files are current."""

import json
import sys
from pathlib import Path

import jsonschema

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools"))
import controls as ctl  # noqa: E402
import gen_patch  # noqa: E402
import instruments  # noqa: E402

CU = ROOT / "spec" / "curdle"
DATA = json.loads((CU / "controls.json").read_text(encoding="utf-8"))
BY = {c["id"]: c for c in DATA["controls"]}


def test_schema_and_semantic_rules():
    jsonschema.validate(DATA, json.loads((ROOT / "spec" / "controls.schema.json").read_text(encoding="utf-8")))
    errors = ctl.validate(DATA, program_slots=False)
    assert not errors, "\n".join(errors)


def test_every_knob_has_its_law():
    law = lambda id: tuple(BY[id]["value"][k] for k in ("unit", "curve", "at_min", "at_max"))  # noqa: E731
    knobs = [c for c in DATA["controls"] if c["kind"] == "knob"]
    assert len(knobs) == 24
    for c in knobs:
        assert c["sources"] == ["D-204"] and not c.get("unverified"), c["id"]
    assert law("couple") == ("× edge", "linear", 0, 4)
    assert law("spread") == ("cents", "squared", 0, 400)
    assert law("twist") == ("degrees", "linear", 0, 88)
    assert law("tide_rate") == ("Hz", "exp", 0.02, 20)
    assert law("cutoff") == ("Hz", "exp", 20, 20000)
    assert BY["clusters"]["value"]["choices"] == ["1", "2", "3", "4"]
    assert BY["range"]["value"]["choices"][0] == "−7" and BY["range"]["value"]["choices"][-1] == "+2"
    for id in ("pitch_wheel", "mod_wheel"):
        assert BY[id]["scope"] == "performance", id


def test_generated_files_are_current_and_curdle_is_registered():
    inst = instruments.INSTRUMENTS["curdle"]
    assert inst.engine and "curdle" in instruments.ENGINES
    for path, text in gen_patch.outputs(inst).items():
        assert path.read_text(encoding="utf-8") == text, path
