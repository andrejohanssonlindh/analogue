"""K5.2: Kettle's factory bank (presets/kettle/index.json, presets/kettle/factory/*.json).

- 12 original programs that validate against spec/kettle/controls.json, stored
  canonically (as an export writes them).
- Together they cover kick, snare, toms, hats from noise, a bass line, FM clang and a
  self-oscillating filter melody. Each category is checked for the feature it shows.
- Rendered by tools/render_presets.py (reports/presets-kettle.json, current with the
  files): no non-finite samples, no clipping (peak < 0.9, below the output's soft knee),
  every program within ±3 LU of the bank's median.
- The filter melody plays its step pitches on the self-oscillating filter (via the
  PITCH -> VCF MOD cable).
"""

import hashlib
import json
import subprocess
import sys
import tempfile
from pathlib import Path

import numpy as np
import soundfile as sf

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools"))
import instruments  # noqa: E402
import patch_model  # noqa: E402
import render_presets  # noqa: E402

INST = instruments.get("kettle")
MODEL = patch_model.PatchModel.load("kettle", INST.controls)
INDEX = render_presets.bank(INST)
PROTECTED = ("prophet", "sequential", "moog", "behringer", "dfam")


def load(e: dict) -> dict:
    return json.loads((INST.presets / e["file"]).read_text(encoding="utf-8"))


def steps_sounding(p: dict) -> int:
    return sum(p[f"velocity_{i}"] > 0 for i in range(1, 9))


FEATURES = {
    "kick": lambda p, c: p["vco1_eg_amount"] >= 8.0 and p["vco1_freq"] <= 3.0,  # >= +3 oct sweep, <= ~65 Hz
    "snare": lambda p, c: p["noise_level"] >= 8.0,
    "tom": lambda p, c: p["seq_pitch_mod"] != 1.0 and len({p[f"pitch_{i}"] for i in range(1, 9)}) >= 3,
    "hat": lambda p, c: p["noise_level"] >= 8.0 and p["vcf_hp"] and p["vca_decay"] <= 5.0,  # <= 0.32 s
    "bass": lambda p, c: p["seq_pitch_mod"] != 1.0 and p["vco1_freq"] <= 3.0
    and len({p[f"pitch_{i}"] for i in range(1, 9)}) >= 3,
    "fm": lambda p, c: p["fm_amount"] >= 3.0,
    "melody": lambda p, c: p["vcf_resonance"] == 10.0 and c.get("in_vcf_mod") == "out_pitch",
}
NEED = {"kick": 2, "snare": 2, "tom": 2, "hat": 2, "bass": 2, "fm": 1, "melody": 1}


def test_bank_size_names_and_validity():
    assert len(INDEX) == 12
    names = [e["name"] for e in INDEX]
    assert len(set(names)) == len(names)
    for e in INDEX:
        d = load(e)
        assert d["name"] == e["name"]
        assert not any(w in (e["name"] + e["notes"]).lower() for w in PROTECTED), e["name"]
        assert MODEL.to_dict(MODEL.from_dict(d)) == d, f"{e['name']}: not canonical"
        assert e["demo"] in render_presets.DEMOS


def test_categories_cover_the_plan_and_show_their_feature():
    seen: dict[str, int] = {}
    for e in INDEX:
        d = load(e)
        assert FEATURES[e["category"]](d["params"], d["cables"]), e["name"]
        assert steps_sounding(d["params"]) >= 2, e["name"]
        seen[e["category"]] = seen.get(e["category"], 0) + 1
    assert all(seen.get(k, 0) >= n for k, n in NEED.items()), seen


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


def test_filter_melody_plays_the_step_pitches():
    e = next(e for e in INDEX if e["category"] == "melody")
    p = load(e)["params"]
    tempo = MODEL.by_id["tempo"]["value"]
    step_s = 1.0 / (tempo["at_min"] * (tempo["at_max"] / tempo["at_min"]) ** (p["tempo"] / 10))
    with tempfile.TemporaryDirectory() as t:
        ev, wav = Path(t) / "ev.json", Path(t) / "out.wav"
        ev.write_text(json.dumps(render_presets.DEMOS[e["demo"]]()), encoding="utf-8")
        subprocess.run([str(render_presets.render_exe()), "--instrument", "kettle", "--patch",
                        str(INST.presets / e["file"]), "--events", str(ev), "--out", str(wav),
                        "--sample-rate", "48000", "--seed", "1"], check=True, capture_output=True)
        x, sr = sf.read(wav)
    heard = []
    for i in range(8):
        seg = x[int((i + 0.45) * step_s * sr):int((i + 0.95) * step_s * sr)]
        s = np.abs(np.fft.rfft(seg * np.hanning(len(seg)), 1 << 18))
        heard.append(np.argmax(s) * sr / (1 << 18))
    semis = 12 * np.log2(np.array(heard) / heard[0])
    want = np.array([(p[f"pitch_{i}"] - p["pitch_1"]) * 12 for i in range(1, 9)])
    assert np.max(np.abs(semis - want)) < 0.3, (semis.round(2), want)
