"""P12.1: the factory bank (presets/index.json, presets/factory/*.json).

- At least 24 original patches; each one validates against spec/controls.json.
- They cover the PLAN §5 P12 list: poly-mod bells, sync leads, resonant basses, pads
  (slop gives their movement), unison leads, noise percussion, LO FREQ Osc B as a
  modulator. Each category is also checked for the feature it is meant to show.
- Every preset has been rendered by the native engine (tools/render_presets.py), with no
  non-finite samples; reports/presets.json records the renders.
"""

import json
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools"))

import patch_model  # noqa: E402

INDEX = json.loads((ROOT / "presets" / "index.json").read_text(encoding="utf-8"))["presets"]

FEATURES = {
    "bell": lambda p: p["pmod_freq_a"] and (p["pmod_osc_b"] > 0 or p["pmod_filt_env"] > 0),
    "sync-lead": lambda p: p["osc_a_sync"],
    "bass": lambda p: p["filter_resonance"] >= 4 and p["osc_a_freq"] <= 2.5,
    "pad": lambda p: p["amp_attack"] >= 4 and p["amp_release"] >= 6,
    "unison-lead": lambda p: p["unison"],
    "percussion": lambda p: p["amp_sustain"] == 0 and p["amp_decay"] <= 6.5  # knob 6.5 = 1 s
    and (p["mix_noise"] > 0 or p["pmod_filt_env"] > 0),
    "lofreq-mod": lambda p: p["osc_b_lo_freq"] and p["pmod_osc_b"] > 0
    and (p["pmod_freq_a"] or p["pmod_pw_a"] or p["pmod_filter"]),
}


def load(entry: dict) -> dict:
    return json.loads((ROOT / "presets" / entry["file"]).read_text(encoding="utf-8"))


def test_bank_size_and_names():
    assert len(INDEX) >= 24
    names = [e["name"] for e in INDEX]
    assert len(set(names)) == len(names)
    for e in INDEX:
        d = load(e)
        assert d["name"] == e["name"]
        low = e["name"].lower()
        assert "prophet" not in low and "sequential" not in low


def test_every_preset_validates():
    for e in INDEX:
        patch_model.from_dict(load(e))


def test_categories_cover_the_plan_and_show_their_feature():
    seen: dict[str, int] = {}
    for e in INDEX:
        cat = e["category"]
        seen[cat] = seen.get(cat, 0) + 1
        if cat in FEATURES:
            assert FEATURES[cat](load(e)["params"]), e["name"]
    for cat in FEATURES:
        assert seen.get(cat, 0) >= 2 if cat != "lofreq-mod" else seen.get(cat, 0) >= 3, (cat, seen)


def test_all_presets_rendered_without_non_finite_samples():
    rep = json.loads((ROOT / "reports" / "presets.json").read_text(encoding="utf-8"))
    by_file = {r["file"]: r for r in rep["presets"]}
    for e in INDEX:
        r = by_file[e["file"]]
        assert r["non_finite"] == 0, r
        assert r["rms"] > 1e-3, r  # it sounds


def test_loudness_meter_matches_bs1770_reference():
    # BS.1770-4: a 0 dBFS 997 Hz sine in one channel reads -3.01 LKFS.
    import numpy as np
    import render_presets

    t = np.arange(5 * 48_000) / 48_000
    assert abs(render_presets.integrated_lufs(np.sin(2 * np.pi * 997 * t)) + 3.01) < 0.01
    assert abs(render_presets.integrated_lufs(0.1 * np.sin(2 * np.pi * 997 * t)) + 23.01) < 0.01


def test_report_is_current_and_levels_are_consistent():
    """P12.2: every preset within ±3 LU of the set's median unless its index entry says
    why not (level_note); no clipping. The report must match the preset files."""
    import hashlib

    rep = json.loads((ROOT / "reports" / "presets.json").read_text(encoding="utf-8"))
    by_file = {r["file"]: r for r in rep["presets"]}
    assert set(by_file) == {e["file"] for e in INDEX}
    exceptions = 0
    for e in INDEX:
        r = by_file[e["file"]]
        sha = hashlib.sha256((ROOT / "presets" / e["file"]).read_bytes()).hexdigest()[:16]
        assert r["sha256"] == sha, f"{e['name']}: report is stale, run tools/render_presets.py"
        assert r["peak"] < 0.9, r
        if "level_note" in e:
            exceptions += 1
        else:
            assert abs(r["lu_from_median"]) <= 3.0, r
    assert exceptions <= 3



def test_factory_files_are_canonical():
    """Stored values are snapped to the stored codes, as an export writes them (P11.3)."""
    for e in INDEX:
        d = load(e)
        assert patch_model.to_dict(patch_model.from_dict(d)) == d, e["name"]


def _heard_pitch_offsets(patch_file: Path, notes: list[int]) -> list[float]:
    """Render `notes` one after another (each on the next voice, slop 1 as the app's
    default) and estimate each note's pitch from its harmonic series, in semitones
    from the key."""
    import subprocess
    import tempfile

    import numpy as np
    import render_presets
    import soundfile as sf

    events = []
    for i, n in enumerate(notes):
        events += [render_presets._on(i * 1.0, n), render_presets._off(i * 1.0 + 0.8, n)]
    with tempfile.TemporaryDirectory() as t:
        ev, wav = Path(t) / "ev.json", Path(t) / "out.wav"
        ev.write_text(json.dumps({"duration_s": len(notes) + 0.1, "events": events}), encoding="utf-8")
        subprocess.run([str(render_presets.render_exe()), "--patch", str(patch_file), "--events", str(ev),
                        "--out", str(wav), "--sample-rate", "48000", "--seed", "1", "--slop", "1"],
                       check=True, capture_output=True)
        x, sr = sf.read(wav)
    x = x if x.ndim == 1 else x[:, 0]
    out = []
    for i, n in enumerate(notes):
        fk = 440.0 * 2 ** ((n - 69) / 12)
        seg = x[int((i + 0.03) * sr):int((i + 0.4) * sr)]
        s = np.abs(np.fft.rfft(seg * np.hanning(len(seg)), 1 << 19))
        f = np.fft.rfftfreq(1 << 19, 1 / sr)
        lg = np.log10(s + s.max() * 1e-4)
        cands = np.arange(fk * 0.35, fk * 2.6, fk * 0.002)
        score = [lg[np.searchsorted(f, h[h < 20_000])].mean() for h in (np.arange(1, 11)[None, :] * cands[:, None])]
        out.append(float(12 * np.log2(cands[int(np.argmax(score))] / fk)))
    return out


def test_audio_rate_fm_presets_play_in_tune():
    """P14.7: every preset with Osc B frequency-modulating Osc A at audio rate sounds at
    the same interval from every key (it was up to 5 semitones off between notes before
    the bells were synced, D-052). Spread over C3 D3 E3 F3 G3 C4 at most 0.5 semitone."""
    checked = 0
    for e in INDEX:
        p = load(e)["params"]
        if p["pmod_freq_a"] and p["pmod_osc_b"] > 0 and not p["osc_b_lo_freq"]:
            offs = _heard_pitch_offsets(ROOT / "presets" / e["file"], [48, 50, 52, 53, 55, 60])
            assert max(offs) - min(offs) <= 0.5, (e["name"], [round(o, 2) for o in offs])
            checked += 1
    assert checked >= 4
