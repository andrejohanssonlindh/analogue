"""D-075: the panel-only instruments (tools/instruments.py PREVIEWS): each controls.json
follows the preview schema, every control sits in a known section, ids and bay places
are unique, levers are well formed, no protected names appear, and the generated web
tables are current."""

import json
import sys
from pathlib import Path

import jsonschema
import pytest
from referencing import Registry, Resource

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools"))
import gen_patch  # noqa: E402
import instruments  # noqa: E402

PROTECTED = ["prophet", "sequential", "moog", "behringer", "dfam", "mother", "subharmonicon", "labyrinth",
             "plaits", "eurorack"]
SCHEMAS = {n: json.loads((ROOT / "spec" / n).read_text(encoding="utf-8"))
           for n in ("controls.schema.json", "preview.schema.json")}
REGISTRY = Registry().with_resources((n, Resource.from_contents(s)) for n, s in SCHEMAS.items())


@pytest.mark.parametrize("pid", sorted(instruments.PREVIEWS))
def test_preview_panel(pid):
    p = instruments.PREVIEWS[pid]
    data = json.loads(p.controls.read_text(encoding="utf-8"))
    jsonschema.Draft202012Validator(SCHEMAS["preview.schema.json"], registry=REGISTRY).validate(data)

    sections = [s["id"] for s in data["sections"]]
    assert len(set(sections)) == len(sections)
    ids = [c["id"] for c in data["controls"]]
    assert len(set(ids)) == len(ids), "duplicate control ids"
    for c in data["controls"]:
        assert c["section"] in sections, c["id"]
        if c["kind"] == "knob":
            pnl = c["panel"]
            assert pnl["min"] <= pnl["default"] <= pnl["max"], c["id"]
            if "lever" in c:
                assert len(c["lever"]["labels"]) == pnl["max"] - pnl["min"] + 1 == 3, c["id"]
                assert c["lever"]["top"] in ("min", "max"), c["id"]
            if "value" in c:
                assert len(c["value"]["choices"]) == pnl["max"] - pnl["min"] + 1, c["id"]
        elif c["kind"] == "switch":
            assert "default_on" in c, c["id"]
            if "lever" in c:
                assert len(c["lever"]["labels"]) == 2 and c["lever"]["top"] in ("on", "off"), c["id"]
    jacks = data["jacks"]
    assert len({j["id"] for j in jacks}) == len(jacks), "duplicate jack ids"
    places = [tuple(j["pos"]) for j in jacks]
    assert len(set(places)) == len(places), "two jacks in one bay place"
    rows, cols = max(r for r, _ in places), max(c for _, c in places)
    assert len(places) == rows * cols, "the bay grid has holes"

    text = json.dumps(data, ensure_ascii=False).lower()
    for w in PROTECTED:
        assert w not in text, f"{pid}: protected name {w!r}"

    out = gen_patch.outputs(p)
    assert p.controls_ts.read_text(encoding="utf-8") == out[p.controls_ts], "run: py -3 tools/gen_patch.py"
