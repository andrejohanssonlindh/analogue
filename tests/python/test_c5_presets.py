"""C5.2, C5.5: Colander's factory bank (presets/colander/index.json,
presets/colander/factory/*.json), written by tools/colander_bank.py.

- 12 programs of our own that validate against spec/colander/controls.json, stored
  canonically, with no protected names.
- The bank covers what C5.2 lists: chords from sub ratios, polyrhythm riffs, a filter-ping
  kick, drones, a PWM pad and just-intonation chords; the sequenced ones use the PLAY demo.
- Rendered by tools/render_presets.py (reports/presets-colander.json, current with the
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

INST = instruments.get("colander")
MODEL = patch_model.PatchModel.load("colander", INST.controls)
INDEX = render_presets.bank(INST)
PROTECTED = ("prophet", "sequential", "moog", "behringer", "dfam", "mother", "subharmonicon", "labyrinth")


def load(e: dict) -> dict:
    return json.loads((INST.presets / e["file"]).read_text(encoding="utf-8"))


def test_bank_size_names_and_validity():
    assert len(INDEX) == 12
    names = [e["name"] for e in INDEX]
    assert len(set(names)) == len(names)
    for e in INDEX:
        d = load(e)
        assert d["name"] == e["name"] and d["format"] == "colander-patch"
        text = (e["name"] + e["notes"]).lower()
        assert not any(w in text for w in PROTECTED), e["name"]
        assert MODEL.dumps(MODEL.from_dict(d)) == (INST.presets / e["file"]).read_text(encoding="utf-8"), e["name"]
        assert e["demo"] in render_presets.DEMOS


def test_the_bank_covers_its_plan():
    by = {e["name"]: (e, load(e)["params"]) for e in INDEX}
    cats = [e["category"] for e in INDEX]
    assert cats.count("drone") >= 2 and "percussion" in cats and "pad" in cats and cats.count("sequence") >= 3
    # Chords from sub ratios: held envelopes, every sub audible.
    _, organ = by["Undertone Organ"]
    assert organ["eg"] == 2 and all(organ[f"vco{v}_sub{s}_level"] > 0 for v in (1, 2) for s in (1, 2))
    # Just intonation: QUANTIZE on 12-JI.
    assert by["Just Fifths"][1]["quantize"] == 3
    # PWM pad: both VCOs on PWM (WAVE middle).
    assert by["PWM Pad"][1]["vco1_wave"] == 1 and by["PWM Pad"][1]["vco2_wave"] == 1
    # Filter-ping kick: high resonance, a low cutoff.
    kick = by["Ping Kick"][1]
    assert kick["resonance"] >= 8 and kick["cutoff"] <= 2
    # Polyrhythm: some sequencer driven by two rhythms at different divisions.
    riff = by["Pentagon Riff"][1]
    assert riff["rhythm1_seq1"] and riff["rhythm2_seq1"] and riff["rhythm1"] != riff["rhythm2"]
    assert sum(e["demo"] == "play" for e in INDEX) >= 8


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
