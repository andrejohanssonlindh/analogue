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
            assert e["type"] in {"note_on", "note_off", "set", "retune"}
            assert 0.0 <= e["t"] <= ev["duration_s"]
            if e["type"] in {"set", "retune"}:
                continue
            assert 0 <= e["note"] <= 127
            if e["type"] == "note_on":
                assert 0 <= e["velocity"] <= 127


def test_generator_covers_edge_cases():
    rng = random.Random(3)
    kinds = {fuzz.make_case(rng, i, 1.0)["kind"] for i in range(100)}
    assert {"random", "chord_overflow", "burst", "edges", "empty", "sweep"} <= kinds


def test_patches_set_every_control_within_range():
    rng = random.Random(5)
    ids = {c["id"] for c in fuzz.CONTROLS if c["kind"] != "button"}
    ends = set()
    for i in range(50):
        params = fuzz.make_case(rng, i, 1.0)["patch"]["params"]
        assert set(params) == ids
        for c in fuzz.SETTABLE:
            v = params[c["id"]]
            if c["kind"] in ("switch", "pedal"):
                assert isinstance(v, bool)
            else:
                assert c["panel"]["min"] <= v <= c["panel"]["max"]
                if v in (c["panel"]["min"], c["panel"]["max"]):
                    ends.add(c["id"])
    assert len(ends) > len(ids) // 2  # extremes are exercised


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


# ------------------------------------------------------------- end to end


@pytest.fixture(scope="module")
def render_bin():
    # Release: the full voice chain is too slow to fuzz in a debug build.
    subprocess.run(["cargo", "build", "-q", "-p", "render", "--release"], cwd=ROOT, check=True)
    exe = ROOT / "target" / "release" / ("render.exe" if sys.platform == "win32" else "render")
    assert exe.is_file()
    return exe


def test_runs_100_cases_against_render_cli(render_bin, tmp_path):
    summary_path = tmp_path / "summary.json"
    code = fuzz.main(
        [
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
