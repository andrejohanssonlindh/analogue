"""P3.1: parameter smoothing removes zipper noise. A 440 Hz sine through a gain knob
updated once per 128-sample block (slow sweep, fast twists or an instantaneous jump;
crates/dsp/examples/zipper.rs) must show no clicks with smoothing on (input ramp over
the block plus a 5 ms one-pole, D-003), in smooth and stepped mode, at 44.1, 48 and
96 kHz and 8 sine phases. With smoothing off the same signal must show clicks, proving
the test can see zipper noise."""

import subprocess
import sys
from pathlib import Path

import numpy as np
import pytest
import soundfile as sf

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools"))
import measure_clicks as mc  # noqa: E402


@pytest.fixture(scope="module")
def zipper_bin():
    subprocess.run(
        ["cargo", "build", "-q", "--release", "-p", "dsp", "--example", "zipper"], cwd=ROOT, check=True
    )
    exe = ROOT / "target" / "release" / "examples" / ("zipper.exe" if sys.platform == "win32" else "zipper")
    assert exe.exists(), exe
    return exe


def render(zipper_bin, tmp_path, *flags, **kw):
    out = tmp_path / "z.wav"
    args = [str(zipper_bin), "--out", str(out), *flags]
    for k, v in kw.items():
        args += ["--" + k.replace("_", "-"), str(v)]
    subprocess.run(args, check=True)
    x, sr = sf.read(out, dtype="float64")
    return x, sr


# The jump in the knob path falls at a different point of the 440 Hz cycle for each
# phase; 8 phases cover the worst case (a jump at a sine peak).
PHASES = [2 * np.pi * (k + 0.37) / 8 for k in range(8)]


@pytest.mark.parametrize("gesture", ["twists", "jump"])
@pytest.mark.parametrize("sr", [44_100, 48_000, 96_000])
@pytest.mark.parametrize("levels", [0, 128, 32])
def test_no_zipper_with_smoothing(zipper_bin, tmp_path, levels, sr, gesture):
    flags = ["--jump"] if gesture == "jump" else []
    for phase in PHASES:
        x, rate = render(zipper_bin, tmp_path, *flags, smooth_ms=5, levels=levels, sr=sr, phase=phase)
        assert mc.detect(x, rate) == [], phase


def test_no_zipper_with_short_smoothing(zipper_bin, tmp_path):
    for phase in PHASES:
        x, rate = render(zipper_bin, tmp_path, "--jump", smooth_ms=2, sr=48_000, phase=phase)
        assert mc.detect(x, rate) == [], phase


def test_zipper_visible_without_smoothing(zipper_bin, tmp_path):
    x, rate = render(zipper_bin, tmp_path, smooth_ms=0, ramp=0, sr=48_000)
    assert len(mc.detect(x, rate)) > 10


def test_one_pole_without_input_ramp_is_not_enough(zipper_bin, tmp_path):
    # D-003: a one-pole on block-rate steps leaves slope corners the detector hears
    # at some phases; the input ramp is what removes them.
    found = sum(
        len(mc.detect(*render(zipper_bin, tmp_path, smooth_ms=5, ramp=0, sr=48_000, phase=p))) for p in PHASES
    )
    assert found > 0
