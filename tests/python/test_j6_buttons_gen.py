"""J6: parameter buttons in the control table: gen_patch copies `button` and `hold` and gives
the button its range; the schemas accept them."""
import json
import sys
from pathlib import Path

import jsonschema

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools"))
import gen_patch  # noqa: E402


def table(controls):
    src = gen_patch.ts_source({"controls": controls, "sections": [{"id": "s", "label": "S"}]})
    body = src.split("export const CONTROLS: readonly ControlDef[] = ", 1)[1].split(";\n", 1)[0]
    return {c["id"]: c for c in json.loads(body)}


def btn(id, **kw):
    return {"id": id, "label": id, "section": "s", "kind": "button", "scope": "performance",
            "programmable": False, **kw}


def test_parameter_buttons_get_their_range_and_fields():
    t = table([
        btn("shift", button={"mode": "momentary", "touch_latch": True}),
        btn("eg", button={"mode": "tristate"}),
        btn("quant", button={"mode": "cycle"}, panel={"min": 0, "max": 3, "default": 1},
            hold={"id": "quant_off", "label": "Unquantized"}),
        btn("retune", scope="action"),
    ])
    assert t["shift"]["button"] == {"mode": "momentary", "touch_latch": True}
    assert (t["shift"]["min"], t["shift"]["max"], t["shift"]["default"]) == (0, 1, 0)
    assert (t["eg"]["min"], t["eg"]["max"]) == (0, 2)
    assert (t["quant"]["max"], t["quant"]["default"]) == (3, 1)
    assert t["quant"]["hold"] == {"id": "quant_off", "label": "Unquantized"}
    assert "button" not in t["retune"] and "max" not in t["retune"]


def test_schemas_take_button_and_hold():
    schema = json.loads((ROOT / "spec" / "controls.schema.json").read_text(encoding="utf-8"))
    for d in ("button", "hold"):
        jsonschema.validate({"mode": "cycle"} if d == "button" else {"id": "a_b", "label": "A"},
                            {**schema["$defs"][d], "$defs": schema["$defs"]})
    preview = json.loads((ROOT / "spec" / "preview.schema.json").read_text(encoding="utf-8"))
    props = preview["properties"]["controls"]["items"]["properties"]
    assert props["button"]["$ref"].endswith("#/$defs/button")
    assert props["hold"]["$ref"].endswith("#/$defs/hold")
