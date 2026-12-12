"""K2.4a: Kettle's envelopes measured on renders with tools/measure_env.py, against the
laws of spec/kettle/controls.json (D-058) and the VCA attack times [KV][KS]: within 10 %.

The traces come from the audio, through the render CLI:
- VCA: the amplitude (Hilbert magnitude) of a near-sine tone (VCO 1 triangle at 5 kHz
  under a 7 kHz low-pass);
- VCO envelope: VCO 1's instantaneous pitch, octaves above its resting pitch, divided by
  the EG amount;
- VCF envelope: the pitch of the self-oscillating low-pass (it follows the cutoff), the
  same way.
A hit at velocity 127 (decay scale 1, D-060), timed at the output: the event time plus
the latency the engine states (render metrics `latency_s`, the 4x decimator). Decay
time = peak to 10 % = tau ln 10.
"""

import json
import math
import subprocess
import sys
from pathlib import Path

import numpy as np
import pytest
import soundfile as sf
from scipy.signal import hilbert

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools"))
import measure_env  # noqa: E402

SR = 48_000
HIT_S = 0.2
CONTROLS = {c["id"]: c for c in json.loads((ROOT / "spec" / "kettle" / "controls.json").read_text(encoding="utf-8"))["controls"]}


def law(id: str, k: float) -> float:
    c, v = CONTROLS[id], CONTROLS[id]["value"]
    t = (k - c["panel"]["min"]) / (c["panel"]["max"] - c["panel"]["min"])
    if v["curve"] == "exp":
        return v["at_min"] * (v["at_max"] / v["at_min"]) ** t
    return v["at_min"] + (v["at_max"] - v["at_min"]) * t


def knob_for(id: str, value: float) -> float:
    """Panel position giving `value` on an exp law."""
    v = CONTROLS[id]["value"]
    return 10.0 * math.log(value / v["at_min"]) / math.log(v["at_max"] / v["at_min"])


@pytest.fixture(scope="module")
def render_bin():
    subprocess.run(["cargo", "build", "-q", "-p", "render", "--release"], cwd=ROOT, check=True)
    exe = ROOT / "target" / "release" / ("render.exe" if sys.platform == "win32" else "render")
    assert exe.is_file()
    return exe


def render(render_bin, tmp_path, params: dict, duration: float) -> tuple[np.ndarray, float]:
    """Audio and the hit time at the output (event time plus the engine's latency)."""
    init = json.loads((ROOT / "spec" / "kettle" / "init_patch.json").read_text(encoding="utf-8"))
    init["params"].update(params)
    p, e, w, m = tmp_path / "p.json", tmp_path / "e.json", tmp_path / "o.wav", tmp_path / "m.json"
    p.write_text(json.dumps(init), encoding="utf-8")
    e.write_text(json.dumps({"duration_s": duration, "events": [
        {"t": 0.0, "type": "set", "id": "volume", "value": 10},
        {"t": HIT_S, "type": "note_on", "note": 60, "velocity": 127}]}), encoding="utf-8")
    subprocess.run([str(render_bin), "--instrument", "kettle", "--patch", str(p), "--events", str(e),
                    "--out", str(w), "--settle-s", "0.3", "--metrics", str(m)], cwd=ROOT, check=True, capture_output=True)
    x, sr = sf.read(w, dtype="float64")
    assert sr == SR
    return x, HIT_S + json.loads(m.read_text(encoding="utf-8"))["latency_s"]


def octaves_above_rest(x: np.ndarray) -> np.ndarray:
    """Instantaneous pitch in octaves above the pitch of the last 10 %, smoothed over 0.25 ms."""
    a = hilbert(x)
    f = np.diff(np.unwrap(np.angle(a))) * SR / (2 * math.pi)
    k = 12
    f = np.convolve(f, np.ones(k) / k, mode="same")
    rest = np.median(f[-len(f) // 10:])
    return np.log2(np.maximum(f, 1.0) / rest)


def decay_time(env: np.ndarray, hit: float, duration: float) -> tuple[float, dict]:
    m = measure_env.measure_segments(env, SR, hit, duration - 0.01)
    return m["decay"]["tau_s"] * math.log(10.0), m


TONE = {"vco1_freq": knob_for("vco1_freq", 5000.0), "vco1_square": False, "vco1_level": 6.0,
        "vco1_eg_amount": 5.0, "vcf_eg_amount": 5.0, "vcf_cutoff": knob_for("vcf_cutoff", 7000.0),
        "vcf_resonance": 0.0, "noise_level": 0.0, "vco2_level": 0.0}


@pytest.mark.parametrize("knob", [0.0, 5.0, 8.0])
def test_vca_decay(render_bin, tmp_path, knob):
    want = law("vca_decay", knob)
    dur = HIT_S + min(6.0 * want, 4.0) + 0.05
    x, hit = render(render_bin, tmp_path, {**TONE, "vca_decay": knob}, dur)
    env = np.abs(hilbert(x))
    got, _ = decay_time(env, hit, dur)
    assert abs(got / want - 1) < 0.10, (knob, got, want)


@pytest.mark.parametrize("slow", [False, True])
def test_vca_attack(render_bin, tmp_path, slow):
    want = 0.1 if slow else 0.001
    dur = HIT_S + 1.5
    x, hit = render(render_bin, tmp_path, {**TONE, "vca_decay": 8.0, "vca_slow_attack": slow}, dur)
    env = np.abs(hilbert(x))
    _, m = decay_time(env, hit, dur)
    got = m["attack"]["time_s"]
    assert got is not None and abs(got / want - 1) < 0.10, (slow, got, want)


@pytest.mark.parametrize("knob", [3.0, 6.0])
def test_vco_decay(render_bin, tmp_path, knob):
    want = law("vco_decay", knob)
    dur = HIT_S + 6.0 * want + 0.2
    # +1 octave of VCO EG on VCO 1 at 1 kHz, the VCA held open.
    params = {**TONE, "vco1_freq": knob_for("vco1_freq", 1000.0), "vcf_cutoff": 10.0,
              "vco1_eg_amount": 5.0 + 5.0 / 5.0, "vco_decay": knob, "vca_decay": 10.0}
    x, hit = render(render_bin, tmp_path, params, dur)
    env = octaves_above_rest(x)
    got, _ = decay_time(env, hit, dur)
    assert abs(got / want - 1) < 0.10, (knob, got, want)


@pytest.mark.parametrize("knob", [3.0, 6.0])
def test_vcf_decay(render_bin, tmp_path, knob):
    want = law("vcf_decay", knob)
    dur = HIT_S + 6.0 * want + 0.2
    # The low-pass self-oscillating at 1 kHz (kicked by a little noise), +1 octave of VCF
    # EG, the VCA held open.
    params = {**TONE, "vco1_level": 0.0, "noise_level": 0.05, "vcf_resonance": 10.0,
              "vcf_cutoff": knob_for("vcf_cutoff", 1000.0), "vcf_eg_amount": 5.0 + 5.0 / 8.0,
              "vcf_decay": knob, "vca_decay": 10.0}
    x, hit = render(render_bin, tmp_path, params, dur)
    env = octaves_above_rest(x)
    got, _ = decay_time(env, hit, dur)
    assert abs(got / want - 1) < 0.10, (knob, got, want)
