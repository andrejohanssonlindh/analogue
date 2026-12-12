"""J8: a jack that takes no cable (`"cable": false`, the original's MIDI IN) is not part of
patches: the patch model refuses a cable to it; gen_patch passes the flag to the web table."""
import json
import sys
from pathlib import Path

import pytest

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools"))
import gen_patch  # noqa: E402
import patch_model as pm  # noqa: E402

CONTROLS = [{"id": "level", "label": "Level", "section": "s", "kind": "knob", "scope": "patch",
             "panel": {"min": 0, "max": 10, "default": 5}}]
JACKS = [{"id": "out_a", "label": "A", "direction": "out"},
         {"id": "in_b", "label": "B", "direction": "in"},
         {"id": "in_midi", "label": "MIDI", "direction": "in", "cable": False}]


def test_patch_model_leaves_it_out():
    m = pm.PatchModel("toy", CONTROLS, JACKS)
    assert m.jacks_in == ["in_b"]
    d = m.to_dict(m.init_patch())
    assert m.from_dict({**d, "cables": {"in_b": "out_a"}}).cables == {"in_b": "out_a"}
    with pytest.raises(pm.PatchError, match="unknown input jack"):
        m.from_dict({**d, "cables": {"in_midi": "out_a"}})


def test_web_table_has_the_flag_and_previews_use_it():
    ts = gen_patch.ts_source({"controls": CONTROLS, "sections": [{"id": "s", "label": "S"}], "jacks": JACKS})
    jacks = json.loads(ts.split("export const JACKS: readonly JackDef[] = ", 1)[1].split(";\n", 1)[0])
    assert [j.get("cable") for j in jacks] == [None, None, False]
    for inst in ("colander", "whisk"):
        data = json.loads((ROOT / "spec" / inst / "controls.json").read_text(encoding="utf-8"))
        assert [j["id"] for j in data["jacks"] if j.get("cable") is False] == ["in_midi"]
