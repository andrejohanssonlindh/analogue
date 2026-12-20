"""CU1.6: Curdle's factory bank (presets/curdle/index.json, presets/curdle/factory/*.json),
written by tools/curdle_bank.py.

- 12 programs that validate against spec/curdle/controls.json, stored canonically, under
  our own names (no protected names), each with a demo of tools/render_presets.py.
- The bank shows the instrument's range: a held chord with BOND (just intonation), two or
  more clusters, a melt (HEAT or TWIST past the edge), a crowd of clicks falling into time.
- Rendered (reports/presets-curdle.json, current with the files): stereo, no non-finite
  samples, no clipping (peak < 0.9), every program within ±3 LU of the bank's median.
"""

import hashlib
import json
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools"))
import instruments  # noqa: E402
import patch_model  # noqa: E402
import render_presets  # noqa: E402

INST = instruments.get("curdle")
MODEL = patch_model.PatchModel.load("curdle", INST.controls)
INDEX = render_presets.bank(INST)
PROTECTED = ("prophet", "sequential", "moog", "behringer", "dfam", "roland", "korg", "yamaha", "buchla")


def load(e: dict) -> dict:
    return json.loads((INST.presets / e["file"]).read_text(encoding="utf-8"))


def test_bank_size_names_and_validity():
    assert len(INDEX) == 12
    names = [e["name"] for e in INDEX]
    assert len(set(names)) == len(names)
    for e in INDEX:
        d = load(e)
        assert d["name"] == e["name"] and d["format"] == "curdle-patch"
        text = (e["name"] + e["notes"]).lower()
        assert not any(w in text for w in PROTECTED), e["name"]
        assert MODEL.dumps(MODEL.from_dict(d)) == (INST.presets / e["file"]).read_text(encoding="utf-8"), e["name"]
        assert e["demo"] in render_presets.DEMOS


def test_bank_covers_the_range():
    ps = [load(e)["params"] for e in INDEX]
    assert any(p["bond"] >= 5 for p in ps), "a bonded chord"
    assert any(p["clusters"] >= 1 for p in ps), "two or more clusters"
    assert any(p["heat"] >= 8 or p["twist"] >= 7 for p in ps), "a melt"
    assert any(e["demo"] in ("chord-hold", "chord") for e in INDEX)
    assert any(e["demo"] == "crowd" for e in INDEX)


def test_report_is_current_stereo_no_clipping_loudness_within_3_lu():
    rep = json.loads(INST.preset_report.read_text(encoding="utf-8"))
    by_file = {r["file"]: r for r in rep["presets"]}
    assert set(by_file) == {e["file"] for e in INDEX}
    for e in INDEX:
        r = by_file[e["file"]]
        sha = hashlib.sha256((INST.presets / e["file"]).read_bytes()).hexdigest()[:16]
        assert r["sha256"] == sha, f"{e['name']}: report is stale, run tools/render_presets.py"
        assert r["non_finite"] == 0, r
        assert r["rms"] > 1e-3, r
        assert r["peak"] < 0.9, r
        assert abs(r["lu_from_median"]) <= 3.0, r
