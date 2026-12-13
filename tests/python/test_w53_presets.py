"""W5.3: Whisk's factory bank (presets/whisk/index.json, presets/whisk/factory/*.json),
written by tools/whisk_bank.py.

- 12 programs that validate against spec/whisk/controls.json, stored canonically, under
  our own names (no protected names): the manual's patch ideas (pp.48–53) with their
  sequencer states, the percussion kit among them, and a slow evolving drone.
- Each program carries its sequencer state: the bits the sheet draws, the QTZ mode its
  notes name.
- Playable (D-144): in the melodic categories, a sequence that plays a VCO's pitch spans
  CV RANGE ≤ 4 (~2.5 octaves, not the full 10), and the decays are long enough to be heard
  as notes; the renders' pitches stay mostly within a few octaves.
- Rendered by tools/render_presets.py (reports/presets-whisk.json, current with the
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

INST = instruments.get("whisk")
MODEL = patch_model.PatchModel.load("whisk", INST.controls)
INDEX = render_presets.bank(INST)
PROTECTED = ("prophet", "sequential", "moog", "behringer", "dfam", "mother", "subharmonicon", "labyrinth")
# crates/whisk: the sequencer block's layout (D-134) and the power-on QTZ mode (Major).
STEPS, QTZ_AT, DEFAULT_QTZ = 8, 37, 2


def load(e: dict) -> dict:
    return json.loads((INST.presets / e["file"]).read_text(encoding="utf-8"))


def bits(block: list[float], row: int) -> list[int]:
    return [i + 1 for i in range(STEPS) if block[row * STEPS + i] == 1]


def test_bank_size_names_and_validity():
    assert len(INDEX) == 12
    names = [e["name"] for e in INDEX]
    assert len(set(names)) == len(names)
    for e in INDEX:
        d = load(e)
        assert d["name"] == e["name"] and d["format"] == "whisk-patch"
        text = (e["name"] + e["notes"]).lower()
        assert not any(w in text for w in PROTECTED), e["name"]
        assert MODEL.dumps(MODEL.from_dict(d)) == (INST.presets / e["file"]).read_text(encoding="utf-8"), e["name"]
        assert e["demo"] in render_presets.DEMOS


def test_every_program_has_a_sequencer_state():
    cats = [e["category"] for e in INDEX]
    assert "percussion" in cats and "drone" in cats
    for e in INDEX:
        seq = load(e)["data"]["sequencer"]
        assert len(seq) == 41
        # Every row starts with bits (D-144): a demo does not wait for CORRUPT to write them.
        assert bits(seq, 0) and bits(seq, 1), e["name"]
        assert all(abs(v) <= 5 for v in seq[2 * STEPS:4 * STEPS]), e["name"]
    by = {e["name"]: load(e) for e in INDEX}
    # The first sheet: SEQ1 bits 3, 4, 5, 7 and SEQ2 bits 2, 3, 4, 5, 7, Minor 7th (#13).
    first = by[INDEX[0]["name"]]["data"]["sequencer"]
    assert bits(first, 0) == [3, 4, 5, 7] and bits(first, 1) == [2, 3, 4, 5, 7]
    assert first[QTZ_AT] + DEFAULT_QTZ == 12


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


def test_melodic_programs_are_playable():
    # D-144: the user's first listening heard 30 Hz thumps and 3 kHz chirps where the
    # sheets mean melodies (CV RANGE near full, decays near 2).
    for e in INDEX:
        if e["category"] not in ("sequence", "drone"):
            continue
        p = load(e)["params"]
        for n, amt in ((1, "vco_seq1_amt"), (2, "mod_vco_seq2_amt")):
            if p[amt] >= 5:
                assert p[f"seq{n}_cv_range"] <= 4.0, (e["name"], n)
        assert p["eg1_decay"] >= 3.5 and p["eg2_decay"] >= 4.5, e["name"]

