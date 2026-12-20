"""P2.6: tests for tools/fuzz.py (case generation, render checks, end-to-end run)."""

import json
import math
import random
import subprocess
import sys
from pathlib import Path

import numpy as np
import pytest

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import fuzz  # noqa: E402
import instruments  # noqa: E402

ROOT = Path(__file__).resolve().parents[2]
SR = 48_000


# ------------------------------------------------------------- generation


def test_cases_are_deterministic_per_seed():
    a = [fuzz.make_case(random.Random(7), i, 1.0) for i in range(20)]
    b = [fuzz.make_case(random.Random(7), i, 1.0) for i in range(20)]
    c = [fuzz.make_case(random.Random(8), i, 1.0) for i in range(20)]
    assert a == b
    assert a != c


def test_generated_events_are_valid():
    rng = random.Random(1)
    for i in range(200):
        case = fuzz.make_case(rng, i, 0.5)
        ev = case["events"]
        assert math.isclose(ev["duration_s"], 0.5)
        assert isinstance(case["patch"], dict)
        for e in ev["events"]:
            assert e["type"] in {"note_on", "note_off", "set", "action"}
            assert 0.0 <= e["t"] <= ev["duration_s"]
            if e["type"] == "action":
                assert e["id"] in fuzz.ACTIONS
            if e["type"] in {"set", "action"}:
                continue
            assert 0 <= e["note"] <= 127
            if e["type"] == "note_on":
                assert 0 <= e["velocity"] <= 127


def test_generator_covers_edge_cases():
    rng = random.Random(3)
    kinds = {fuzz.make_case(rng, i, 1.0)["kind"] for i in range(100)}
    assert {"random", "chord_overflow", "burst", "edges", "empty", "sweep"} <= kinds


def test_patches_validate_and_set_every_control():
    rng = random.Random(5)
    patch_ids = {c["id"] for c in fuzz.patch_model.PATCH_CONTROLS}
    live_ids = {c["id"] for c in fuzz.SETTABLE} - patch_ids
    ends = set()
    for i in range(50):
        case = fuzz.make_case(rng, i, 1.0)
        p = fuzz.patch_model.from_dict(case["patch"])  # P9.2a: validates
        assert p.missing == []
        assert set(p.params) == patch_ids
        sets = {e["id"] for e in case["events"]["events"] if e["type"] == "set" and e["t"] == 0.0}
        assert live_ids <= sets
        for c in fuzz.patch_model.PATCH_CONTROLS:
            v = p.params[c["id"]]
            if not fuzz.patch_model.is_switch(c) and v in (c["panel"]["min"], c["panel"]["max"]):
                ends.add(c["id"])
    assert len(ends) > len(patch_ids) // 2  # extremes are exercised


# ------------------------------------------------------------- checks


def test_check_audio_passes_quiet_signal():
    x = 0.3 * np.sin(2 * np.pi * 220 * np.arange(SR) / SR)
    assert fuzz.check_audio(x, SR) == []


def test_check_audio_flags_nan_inf_peak_and_dc():
    x = np.zeros(SR)
    x[10] = np.nan
    assert any("non-finite" in p for p in fuzz.check_audio(x, SR))
    y = np.zeros(SR)
    y[5] = 10.0
    assert any("peak" in p for p in fuzz.check_audio(y, SR))
    z = np.linspace(0.0, 0.9, SR)  # slow ramp = DC runaway, peak still < limit
    assert any("dc" in p for p in fuzz.check_audio(z, SR))
    # Stuck offset with audio on top: DC.
    t = np.arange(SR) / SR
    w = 0.3 + 0.2 * np.sin(2 * np.pi * 220 * t)
    assert any("dc" in p for p in fuzz.check_audio(w, SR))


def test_check_audio_passes_a_draining_dc_step_but_not_a_slow_one():
    # D-054: a note-on DC step through the 0.6 Hz output coupling (tau 0.265 s), with
    # audio on top, still large at the end of a 0.25 s render: signal, not stuck DC.
    t = np.arange(SR // 4) / SR
    step = 0.4 * np.exp(-t / 0.265) + 0.05 * np.sin(2 * np.pi * 220 * t)
    assert fuzz.check_audio(step, SR) == []
    # An offset that hardly decays (tau 10 s) is still flagged.
    stuck = 0.4 * np.exp(-t / 10.0) + 0.05 * np.sin(2 * np.pi * 220 * t)
    assert any("dc" in p for p in fuzz.check_audio(stuck, SR))


def test_check_audio_passes_sub_audio_signals():
    # D-040: a 2.3 Hz square at full level (OSC B LO FREQ in the mix) is signal, not DC,
    # whichever part of its cycle the render ends in.
    t = np.arange(SR) / SR
    for f, phase in [(2.3, 0.0), (2.3, 0.3), (5.0, 0.1), (1.0, 0.7)]:
        sq = 0.45 * np.sign(np.sin(2 * np.pi * (f * t + phase))) * np.exp(-((t % (1 / f)) * 3))
        assert fuzz.check_audio(sq, SR) == [], (f, phase)


# ------------------------------------------------------------- end to end


@pytest.fixture(scope="module")
def render_bin():
    # Release: the full voice chain is too slow to fuzz in a debug build.
    subprocess.run(["cargo", "build", "-q", "-p", "render", "--release"], cwd=ROOT, check=True)
    exe = ROOT / "target" / "release" / ("render.exe" if sys.platform == "win32" else "render")
    assert exe.is_file()
    return exe


@pytest.mark.parametrize("instrument", sorted(instruments.ENGINES))
def test_runs_100_cases_against_render_cli(render_bin, tmp_path, instrument):
    summary_path = tmp_path / "summary.json"
    code = fuzz.main(
        [
            "--instrument", instrument,
            "--cases", "100",
            "--seed", "1",
            "--duration-s", "0.25",
            "--render-bin", str(render_bin),
            "--work-dir", str(tmp_path / "work"),
            "--summary", str(summary_path),
        ]
    )
    summary = json.loads(summary_path.read_text())
    assert code == 0, summary["failed"][:3]
    assert summary["cases"] == 100
    assert summary["failures"] == 0


def test_reports_failure_when_render_fails(tmp_path):
    # A "render binary" that always fails must make every case fail.
    bad = tmp_path / "bad_render.py"
    bad.write_text("import sys; sys.exit(3)\n")
    summary_path = tmp_path / "summary.json"
    code = fuzz.main(
        [
            "--cases", "3",
            "--render-bin", sys.executable,
            "--render-prefix-arg", str(bad),
            "--work-dir", str(tmp_path / "work"),
            "--summary", str(summary_path),
        ]
    )
    assert code == 1
    assert json.loads(summary_path.read_text())["failures"] == 3


def test_extreme_cases_push_every_modulation_to_the_limit():
    """P13.1: --extreme cases: all poly-mod and wheel-mod routes on at full amount,
    full mod wheel, self-oscillating resonance, full filter envelope, fast LFO, 10 voices,
    slop 2, and the tuning reference at an end of its range."""
    rng = random.Random(3)
    for i in range(20):
        c = fuzz.make_case(rng, i, 10.0, extreme=True)
        p = c["patch"]["params"]
        for sw in ("pmod_freq_a", "pmod_pw_a", "pmod_filter", "wmod_freq_a", "wmod_freq_b",
                   "wmod_pw_a", "wmod_pw_b", "wmod_filter"):
            assert p[sw] is True, sw
        assert p["pmod_osc_b"] == 10 and p["pmod_filt_env"] == 10
        assert p["filter_resonance"] >= 8 and p["filter_env_amount"] == 10 and p["lfo_freq"] == 10
        live = {e["id"]: e["value"] for e in c["events"]["events"] if e["type"] == "set" and e["t"] == 0}
        assert live["mod_wheel"] == 1 and abs(live["pitch_wheel"]) == 1
        s = c["settings"]
        assert s[s.index("--voices") + 1] == "10" and s[s.index("--slop") + 1] == "2.0"
        assert s[s.index("--a4") + 1] in ("415.0", "466.0")
        assert c["events"]["duration_s"] == 10.0


def test_adding_a_control_does_not_change_the_other_values(monkeypatch):
    # P15.3 lesson: a new control used to shift every random draw after it.
    before = fuzz.make_case(random.Random(3), 4, 1.0)
    extra = {"id": "zz_new", "kind": "knob", "scope": "extended", "panel": {"min": 0, "max": 1}}
    monkeypatch.setattr(fuzz, "SETTABLE", [extra, *fuzz.SETTABLE])
    after = fuzz.make_case(random.Random(3), 4, 1.0)
    assert after["patch"] == before["patch"] and after["settings"] == before["settings"]
    old = {e["id"]: e["value"] for e in before["events"]["events"] if e.get("t") == 0.0 and e["type"] == "set"}
    new = {e["id"]: e["value"] for e in after["events"]["events"] if e.get("t") == 0.0 and e["type"] == "set"}
    assert {k: v for k, v in new.items() if k in old} == old and "zz_new" in new


def test_fuzz_works_for_another_instrument(tmp_path, monkeypatch):
    """K0.2: cases for a second instrument use its controls and patch format, and no
    Fivefold settings."""
    import instruments

    spec = {"sections": [{"id": "m", "label": "M"}], "controls": [
        {"id": "pitch", "label": "Pitch", "section": "m", "kind": "knob", "scope": "patch",
         "programmable": True, "panel": {"min": 0, "max": 10, "default": 5}},
        {"id": "level", "label": "Level", "section": "m", "kind": "knob", "scope": "global",
         "programmable": False, "panel": {"min": 0, "max": 1, "default": 1}},
        {"id": "run", "label": "Run", "section": "m", "kind": "button", "scope": "action"}]}
    (tmp_path / "spec" / "toy").mkdir(parents=True)
    (tmp_path / "spec" / "toy" / "controls.json").write_text(json.dumps(spec), encoding="utf-8")
    monkeypatch.setitem(instruments.INSTRUMENTS, "toy", instruments.layout("toy", "Toy", root=tmp_path))
    try:
        fuzz.use_instrument("toy")
        case = fuzz.make_case(random.Random(5), 0, 1.0)
        assert case["patch"]["format"] == "toy-patch"
        assert set(case["patch"]["params"]) == {"pitch"}
        assert case["settings"] == []
        assert {e["id"] for e in case["events"]["events"] if e["type"] == "set"} <= {"level"}
    finally:
        fuzz.use_instrument("fivefold")
    assert fuzz.make_case(random.Random(5), 0, 1.0)["patch"]["format"] == "fivefold-patch"


def test_check_audio_checks_each_stereo_channel():
    """CU1.4: a stereo render is checked channel by channel."""
    sr = 48000
    x = np.zeros((sr, 2))
    x[100, 1] = np.nan
    assert fuzz.check_audio(x, sr) == ["ch1: non-finite samples: 1"]
    assert fuzz.check_audio(np.zeros((sr, 2)), sr) == []
