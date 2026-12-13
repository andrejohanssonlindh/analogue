"""S5.4: Skillet's factory bank (presets/skillet/index.json, presets/skillet/factory/*.json),
written by tools/skillet_bank.py.

- 12 programs that validate against spec/skillet/controls.json, stored canonically; nine
  re-create the manual's patch sheets [SM p.65-67] under our own names, three are ours.
- Every program carries an 8-step pattern and no pattern memory (D-113).
- The bank covers bass, percussion, leads, a drone and the HP feedback patch (whose
  self-oscillation waits for S4.4a).
- Rendered by tools/render_presets.py (reports/presets-skillet.json, current with the
  files): no non-finite samples, no clipping (peak < 0.9), every program within ±3 LU of
  the bank's median.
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

INST = instruments.get("skillet")
MODEL = patch_model.PatchModel.load("skillet", INST.controls)
INDEX = render_presets.bank(INST)
PROTECTED = ("prophet", "sequential", "moog", "behringer", "dfam", "mother")
# The manual's sheet names: ours must differ.
SHEETS = ("octave bounce back", "noise transient", "metal snare", "sequencer bass", "resonant high pass filter",
          "8-bit percussion", "80s toms", "short brass", "filter kick")


def load(e: dict) -> dict:
    return json.loads((INST.presets / e["file"]).read_text(encoding="utf-8"))


def test_bank_size_names_and_validity():
    assert len(INDEX) == 12
    names = [e["name"] for e in INDEX]
    assert len(set(names)) == len(names)
    for e in INDEX:
        d = load(e)
        assert d["name"] == e["name"]
        text = (e["name"] + e["notes"]).lower()
        assert not any(w in text for w in PROTECTED), e["name"]
        assert e["name"].lower().replace("'", "") not in SHEETS, e["name"]
        assert MODEL.dumps(MODEL.from_dict(d)) == (INST.presets / e["file"]).read_text(encoding="utf-8"), e["name"]
        assert e["demo"] in render_presets.DEMOS
        assert set(d["data"]) == {"pattern"}, "programs carry the pattern, not the memory"
        pat = d["data"]["pattern"]
        assert pat[0] == 7, f"{e['name']}: 8 steps"
        assert sum(pat[4 + 7 * i + 6] for i in range(8)) == 8, "every step written"
    assert sum(e["notes"].startswith("Sheet:") for e in INDEX) == 9
    assert sum(e["notes"].startswith("Our own:") for e in INDEX) == 3


def test_the_bank_covers_its_plan():
    cats = [e["category"] for e in INDEX]
    assert cats.count("percussion") >= 4 and cats.count("bass") >= 2 and cats.count("lead") >= 2
    hp = next(load(e) for e in INDEX if e["category"] == "filter")
    assert hp["params"]["vcf_highpass"] and hp["cables"] == {"in_ext_audio": "out_vcf"}
    runs = [e for e in INDEX if e["demo"] == "run-stop"]
    assert len(runs) >= 8, "pattern demos"


def test_report_is_current_no_clipping_loudness_within_3_lu():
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
