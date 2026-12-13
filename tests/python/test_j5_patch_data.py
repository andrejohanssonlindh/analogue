"""J5: patch format v3, named data blocks declared in controls.json `data` (sequencer
memory, engine state). Python model, gen_patch outputs, and the v1/v2 instruments
unchanged."""
import json
import sys
from pathlib import Path

import pytest

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools"))
import gen_patch  # noqa: E402
import patch_model as pm  # noqa: E402

CONTROLS = [
    {"id": "cutoff", "label": "Cutoff", "section": "s", "kind": "knob", "scope": "patch",
     "panel": {"min": 0, "max": 10, "default": 5}},
]
JACKS = [{"id": "in_a", "label": "A", "direction": "in"}, {"id": "out_b", "label": "B", "direction": "out"}]
DATA = [
    {"id": "steps", "label": "Step notes", "length": 4, "min": -5, "max": 5, "default": 0},
    {"id": "flags", "label": "Step flags", "length": 2, "min": 0, "max": 255, "default": 1},
]


def model(data=DATA, jacks=JACKS):
    return pm.PatchModel("test", CONTROLS, jacks, data)


def test_version_3_with_data_round_trips():
    m = model()
    assert m.version == pm.VERSION_DATA == 3
    p = m.init_patch()
    assert p.data == {"steps": [0.0] * 4, "flags": [1.0] * 2}
    p.data["steps"] = [1.25, -5, 5, 0.5]
    d = m.to_dict(p)
    assert d["version"] == 3 and d["data"]["steps"] == [1.25, -5.0, 5.0, 0.5]
    q = m.from_dict(json.loads(json.dumps(d)))
    assert q.data == p.data and q.missing == []


def test_older_versions_load_with_default_data():
    m = model()
    d = m.to_dict(m.init_patch())
    for v in (1, 2):
        old = {k: d[k] for k in ("format", "name", "params")} | {"version": v}
        if v == 2:
            old["cables"] = {}
        p = m.from_dict(old)
        assert p.data == {"steps": [0.0] * 4, "flags": [1.0] * 2}
        assert p.missing == ["data:steps", "data:flags"]
        old["data"] = {}
        with pytest.raises(pm.PatchError, match="unknown keys"):
            m.from_dict(old)


@pytest.mark.parametrize("bad,why", [
    ({"steps": [0, 0, 0]}, "length"),
    ({"steps": [0, 0, 0, 9]}, "outside"),
    ({"steps": [0, 0, 0, "x"]}, "number"),
    ({"steps": [0, 0, 0, float("nan")]}, "number"),
    ({"nope": [0]}, "unknown data"),
    ([1, 2], "object"),
])
def test_bad_data_is_refused(bad, why):
    m = model()
    d = m.to_dict(m.init_patch())
    d["data"] = bad
    with pytest.raises(pm.PatchError, match=why):
        m.from_dict(d)


def test_a_missing_block_takes_its_default():
    m = model()
    d = m.to_dict(m.init_patch())
    del d["data"]["flags"]
    p = m.from_dict(d)
    assert p.data["flags"] == [1.0, 1.0] and p.missing == ["data:flags"]


def test_without_data_nothing_changes():
    assert model(data=[]).version == 2
    assert model(data=[], jacks=[]).version == 1
    for inst in ("fivefold", "kettle"):
        path = ROOT / ("spec/init_patch.json" if inst == "fivefold" else f"spec/{inst}/init_patch.json")
        d = json.loads(path.read_text(encoding="utf-8"))
        assert "data" not in d and d["version"] <= 2


def test_gen_patch_writes_the_blocks():
    rust = gen_patch.rust_source(CONTROLS, 3, data=DATA)
    assert "pub const PATCH_VERSION: u32 = 3;" in rust
    assert 'DataBlock { id: "steps", len: 4, min: -5.0, max: 5.0, default: 0.0, memory: false }' in rust
    assert "pub const DATA: [DataBlock; 2]" in rust
    web = gen_patch.ts_source({"controls": CONTROLS, "sections": [{"id": "s", "label": "S"}], "data": DATA})
    assert "export const DATA: readonly DataBlockDef[]" in web and '"length": 4' in web
    # No data: no DATA in either.
    assert "DATA" not in gen_patch.rust_source(CONTROLS, 1)


def test_memory_blocks_are_not_part_of_patches():
    """S5.2: a `memory` block is the instrument's own memory: not written, and refused in a file."""
    mem = {"id": "bank", "label": "Bank", "length": 3, "min": 0, "max": 9, "default": 2, "memory": True}
    m = pm.PatchModel("test", CONTROLS, None, DATA + [mem])
    d = m.to_dict(m.from_dict(m.to_dict(m.init_patch())))
    assert "bank" not in d["data"] and set(d["data"]) == {b["id"] for b in DATA}
    d["data"]["bank"] = [1, 1, 1]
    with pytest.raises(pm.PatchError, match="unknown data blocks"):
        m.from_dict(d)
    rust = gen_patch.rust_source(CONTROLS, 3, data=DATA + [mem])
    assert 'DataBlock { id: "bank", len: 3, min: 0.0, max: 9.0, default: 2.0, memory: true }' in rust
