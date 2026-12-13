"""W2.7: Whisk measured on renders through the render CLI, against the laws of
spec/whisk/controls.json (D-116).

- EG2 decay (peak to 10 %) at the knob ends, 10 ms and 6 s, within 10 %: the amplitude
  (Hilbert magnitude) of the VCO's sine, tools/measure_env.py on the trace from the
  trigger (zero attack: the decay segment), timed at the output (event time plus the
  engine's stated latency).
- EG1 decay at the knob ends, within 10 %: the VCO's instantaneous pitch in octaves
  above its rest, divided by the EG1 depth (EG1 AMT a tenth: 0.8 octave at the peak),
  with EG2 held long.
- VCO FREQUENCY ends, 20 Hz and 5 kHz, within 1 %: zero crossings of the sine.
- VCF CUTOFF ends, 20 Hz and 20 kHz, within 10 %: the peak of low-level noise through
  the filter at full RESONANCE (Q 12), Welch spectrum; the top end rendered at 96 kHz, so
  the decimator's transition band is far above it.
"""

import json
import math
import subprocess
import sys
from pathlib import Path

import numpy as np
import pytest
import soundfile as sf
from scipy.signal import hilbert, welch

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools"))
import measure_env  # noqa: E402

CONTROLS = {c["id"]: c for c in json.loads((ROOT / "spec" / "whisk" / "controls.json").read_text(encoding="utf-8"))["controls"]}
HIT_S = 0.2


def law(id: str, k: float) -> float:
    v = CONTROLS[id]["value"]
    t = k / 10.0
    return v["at_min"] * (v["at_max"] / v["at_min"]) ** t if v["curve"] == "exp" else v["at_min"] + (v["at_max"] - v["at_min"]) * t


def knob_for(id: str, value: float) -> float:
    v = CONTROLS[id]["value"]
    return 10.0 * math.log(value / v["at_min"]) / math.log(v["at_max"] / v["at_min"])


@pytest.fixture(scope="module")
def render_bin():
    subprocess.run(["cargo", "build", "-q", "-p", "render", "--release"], cwd=ROOT, check=True)
    exe = ROOT / "target" / "release" / ("render.exe" if sys.platform == "win32" else "render")
    assert exe.is_file()
    return exe


def render(render_bin, tmp_path, params: dict, duration: float, sr: int = 48_000, hit: bool = True):
    """Audio and the trigger's time at the output, s."""
    init = json.loads((ROOT / "spec" / "whisk" / "init_patch.json").read_text(encoding="utf-8"))
    init["params"].update(params)
    p, e, w, m = tmp_path / "p.json", tmp_path / "e.json", tmp_path / "o.wav", tmp_path / "m.json"
    p.write_text(json.dumps(init), encoding="utf-8")
    ev = [{"t": HIT_S, "type": "set", "id": "trigger", "value": 1},
          {"t": HIT_S + 0.001, "type": "set", "id": "trigger", "value": 0}] if hit else []
    e.write_text(json.dumps({"duration_s": duration, "events": ev}), encoding="utf-8")
    subprocess.run([str(render_bin), "--instrument", "whisk", "--patch", str(p), "--events", str(e),
                    "--out", str(w), "--sample-rate", str(sr), "--metrics", str(m)],
                   cwd=ROOT, check=True, capture_output=True)
    x, got_sr = sf.read(w, dtype="float64")
    assert got_sr == sr
    return x, HIT_S + json.loads(m.read_text(encoding="utf-8"))["latency_s"]


def decay_time(env: np.ndarray, hit: float, duration: float, sr: int = 48_000) -> float:
    """Peak to 10 %. The analysis starts 2 ms before the trigger: with zero attack the
    peak is on the trigger's first sample, and measure_env needs a segment before it."""
    m = measure_env.measure_segments(env, sr, hit - 0.002, duration - 0.01)
    return m["decay"]["tau_s"] * math.log(10.0)


# The VCO's sine alone, the folder clean and the filter open, both paths at BLEND noon.
TONE = {"vco_freq": knob_for("vco_freq", 2000.0), "vco_level": 5.0, "fold": 0.0, "cutoff": 10.0,
        "volume": 10.0, "eg1_decay": 10.0, "eg2_decay": 10.0}


@pytest.mark.parametrize("knob", [0.0, 10.0])
def test_eg2_decay_ends(render_bin, tmp_path, knob):
    want = law("eg2_decay", knob)
    dur = HIT_S + min(6.0 * want, 4.0) + 0.05
    x, hit = render(render_bin, tmp_path, {**TONE, "eg2_decay": knob}, dur)
    got = decay_time(np.abs(hilbert(x)), hit, dur)
    print(f"EG2 knob {knob}: {got:.4f} s (law {want} s)")
    assert abs(got / want - 1) < 0.10, (knob, got, want)


def inst_freq(x: np.ndarray, sr: int = 48_000) -> np.ndarray:
    """Instantaneous frequency, Hz, smoothed over 0.25 ms."""
    f = np.diff(np.unwrap(np.angle(hilbert(x)))) * sr / (2 * math.pi)
    k = 12
    return np.convolve(f, np.ones(k) / k, mode="same")


def octaves_above_rest(x: np.ndarray, rest: float, sr: int = 48_000) -> np.ndarray:
    """Instantaneous pitch in octaves above `rest` Hz."""
    return np.log2(np.maximum(inst_freq(x, sr), 1.0) / rest)


@pytest.mark.parametrize("knob", [0.0, 10.0])
def test_eg1_decay_ends(render_bin, tmp_path, knob):
    want = law("eg1_decay", knob)
    depth = law("vco_eg1_amt", 5.5) * 8.0  # octaves at the 8 V peak
    dur = HIT_S + min(6.0 * want, 4.0) + 0.3
    patch = {**TONE, "eg1_decay": knob, "vco_eg1_amt": 5.5}
    x, hit = render(render_bin, tmp_path, patch, dur)
    # The rest pitch from the same hit with EG1 AMT at noon, no EG1 (W2.8a): a slow EG1 is still
    # above rest at the end of the render.
    still, t0 = render(render_bin, tmp_path, {**patch, "vco_eg1_amt": 5.0}, HIT_S + 0.3)
    f = inst_freq(still)[int((t0 + 0.05) * 48_000):]
    rest = float(np.median(f))
    env = np.concatenate([[0.0], octaves_above_rest(x, rest)]) / depth
    got = decay_time(env, hit, dur)
    # The peak 0.5..1.5 ms after the hit: the estimator overshoots on the jump itself.
    i = int(hit * 48_000)
    peak = float(np.median(env[i + 24:i + 72])) * depth
    print(f"EG1 knob {knob}: {got:.4f} s (law {want} s), rest {rest:.1f} Hz, peak {peak:.3f} oct")
    assert abs(got / want - 1) < 0.10, (knob, got, want)
    if knob == 10.0:
        # The slow decay's peak is the depth the patch sets (a fast one has fallen by 1 ms).
        assert abs(peak / depth - 1) < 0.02, (peak, depth)


def zc_hz(x: np.ndarray, sr: int = 48_000) -> float:
    i = np.nonzero((x[:-1] < 0.0) & (x[1:] >= 0.0))[0]
    c = i + (-x[i] / (x[i + 1] - x[i]))
    return (len(c) - 1) * sr / (c[-1] - c[0])


@pytest.mark.parametrize("knob", [0.0, 10.0])
def test_vco_frequency_ends(render_bin, tmp_path, knob):
    want = law("vco_freq", knob)
    x, hit = render(render_bin, tmp_path, {**TONE, "vco_freq": knob}, HIT_S + 1.5)
    got = zc_hz(x[int((hit + 0.1) * 48_000):])
    print(f"VCO knob {knob}: {got:.3f} Hz (law {want} Hz)")
    assert abs(got / want - 1) < 0.01, (knob, got, want)


@pytest.mark.parametrize("knob,sr", [(0.0, 48_000), (10.0, 96_000)])
def test_cutoff_ends(render_bin, tmp_path, knob, sr):
    want = law("cutoff", knob)
    params = {"vco_level": 0.0, "noise_level": 1.0, "fold": 0.0, "cutoff": knob, "resonance": 10.0,
              "filter_mode": 0.0, "blend": 10.0, "volume": 10.0, "eg2_decay": 10.0}
    x, hit = render(render_bin, tmp_path, params, HIT_S + 4.0, sr=sr)
    seg = x[int((hit + 0.05) * sr):int((hit + 3.0) * sr)]
    f, p = welch(seg, fs=sr, nperseg=1 << 16)
    band = (f > 10.0) & (f < 0.45 * sr)
    got = float(f[band][np.argmax(p[band])])
    print(f"cutoff knob {knob}: peak at {got:.1f} Hz (law {want} Hz)")
    assert abs(got / want - 1) < 0.10, (knob, got, want)
