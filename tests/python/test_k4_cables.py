"""K4.1a: cables in Kettle's patch files (format version 2, D-070), in the Python model;
Fivefold's format is unchanged (version 1, no cables)."""

import json
import sys
from pathlib import Path

import pytest

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools"))
import patch_model  # noqa: E402

KETTLE = patch_model.PatchModel.load("kettle", ROOT / "spec" / "kettle" / "controls.json")


def test_versions():
    assert KETTLE.version == 2
    assert patch_model.FIVEFOLD.version == 1
    assert len(KETTLE.jacks_in) == 15 and len(KETTLE.jacks_out) == 9


def test_cables_round_trip_in_jack_order():
    p = KETTLE.init_patch()
    p.cables = {"in_vco1_cv": "out_vco2", "in_trigger": "out_vco1"}
    d = KETTLE.to_dict(p)
    assert list(d["cables"]) == ["in_trigger", "in_vco1_cv"]
    q = KETTLE.from_dict(json.loads(json.dumps(d)))
    assert q.cables == {"in_trigger": "out_vco1", "in_vco1_cv": "out_vco2"}
    assert KETTLE.to_dict(q) == d


def test_a_dummy_plug_round_trips_as_none():
    # S4.3: a plug with no cable.
    p = KETTLE.init_patch()
    p.cables = {"in_vco1_cv": "none", "in_trigger": "out_vco1"}
    d = KETTLE.to_dict(p)
    assert d["cables"] == {"in_trigger": "out_vco1", "in_vco1_cv": "none"}
    assert KETTLE.from_dict(json.loads(json.dumps(d))).cables == d["cables"]


def test_init_patch_file_has_no_cables():
    d = json.loads((ROOT / "spec" / "kettle" / "init_patch.json").read_text(encoding="utf-8"))
    assert d["version"] == 2 and d["cables"] == {}
    assert KETTLE.from_dict(d).cables == {}


def test_version_1_files_load_without_cables():
    d = KETTLE.to_dict(KETTLE.init_patch())
    d["version"] = 1
    del d["cables"]
    assert KETTLE.from_dict(d).cables == {}
    d["cables"] = {}
    with pytest.raises(patch_model.PatchError, match="unknown keys"):
        KETTLE.from_dict(d)


@pytest.mark.parametrize("cables, msg", [
    ({"in_nope": "out_vco1"}, "unknown input jack"),
    ({"in_trigger": "out_nope"}, "unknown output jack"),
    ({"in_trigger": "in_vco1_cv"}, "unknown output jack"),
    (["in_trigger"], "cables must be an object"),
])
def test_bad_cables_are_refused(cables, msg):
    d = KETTLE.to_dict(KETTLE.init_patch())
    d["cables"] = cables
    with pytest.raises(patch_model.PatchError, match=msg):
        KETTLE.from_dict(d)


def test_fivefold_refuses_cables():
    d = patch_model.to_dict(patch_model.init_patch())
    assert "cables" not in d
    d["cables"] = {}
    with pytest.raises(patch_model.PatchError, match="unknown keys"):
        patch_model.from_dict(d)
