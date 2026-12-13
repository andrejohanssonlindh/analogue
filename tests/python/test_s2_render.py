"""S2.7: Skillet measured on renders through the render CLI, against the laws of
spec/skillet/controls.json: within 10 %.

- EG: the amplitude (Hilbert magnitude) of a 16 kHz tone (the VCO at its ceiling, the
  low-pass open), high-passed at 8 kHz first: a short tone burst leaves a small
  low-frequency tail at the output's AC coupling, which the envelope must not see.
  Attack = gate (plus the engine's stated latency) to the peak, in AD mode; decay = time
  from −10 dB to −30 dB below the peak, as a time to −40 dB (row 16).
- Glide: the pitch of a 50 % pulse under a 5 kHz low-pass, from zero-crossing periods,
  while the KB CV glides one octave (note 96 to 108): the time constant is the time
  between the remaining distance falling below 1/e and 1/e². Glide's 1 ms end (knob just
  above 0) is shorter than four periods of any tone the VCO makes, so the low end is
  measured at knob 1 (2.2 ms); the module itself is measured at 1 ms (S2.5).
- LP self-oscillation (full resonance, kicked by a 3.8 Hz saw): its pitch against the
  cutoff over six octaves.
"""

import json
import math
import subprocess
import sys
from pathlib import Path

import numpy as np
import pytest
import soundfile as sf
from scipy.signal import butter, hilbert, sosfiltfilt

ROOT = Path(__file__).resolve().parents[2]
SR = 48_000
HIT_S = 0.2
CONTROLS = {c["id"]: c for c in json.loads((ROOT / "spec" / "skillet" / "controls.json").read_text(encoding="utf-8"))["controls"]}
TONE = {"vco_frequency": 10.0, "vcf_cutoff": 10.0, "vcf_resonance": 0.0, "vcf_mod_amount": 0.0, "volume": 10.0, "mix": 0.0}


def law(id: str, k: float) -> float:
    c, v = CONTROLS[id], CONTROLS[id]["value"]
    t = (k - c["panel"]["min"]) / (c["panel"]["max"] - c["panel"]["min"])
    if v["curve"] == "exp":
        return v["at_min"] * (v["at_max"] / v["at_min"]) ** t
    return v["at_min"] + (v["at_max"] - v["at_min"]) * t


def cutoff_knob(hz: float) -> float:
    v = CONTROLS["vcf_cutoff"]["value"]
    return 10.0 * math.log(hz / v["at_min"]) / math.log(v["at_max"] / v["at_min"])


@pytest.fixture(scope="module")
def render_bin():
    subprocess.run(["cargo", "build", "-q", "-p", "render", "--release"], cwd=ROOT, check=True)
    exe = ROOT / "target" / "release" / ("render.exe" if sys.platform == "win32" else "render")
    assert exe.is_file()
    return exe


def render(render_bin, tmp_path, params: dict, events: list, duration: float) -> tuple[np.ndarray, float]:
    """Audio and the engine's latency, seconds."""
    init = json.loads((ROOT / "spec" / "skillet" / "init_patch.json").read_text(encoding="utf-8"))
    init["params"].update(params)
    p, e, w, m = tmp_path / "p.json", tmp_path / "e.json", tmp_path / "o.wav", tmp_path / "m.json"
    p.write_text(json.dumps(init), encoding="utf-8")
    e.write_text(json.dumps({"duration_s": duration, "events": events}), encoding="utf-8")
    subprocess.run([str(render_bin), "--instrument", "skillet", "--patch", str(p), "--events", str(e),
                    "--out", str(w), "--settle-s", "0.3", "--metrics", str(m)], cwd=ROOT, check=True, capture_output=True)
    x, sr = sf.read(w, dtype="float64")
    assert sr == SR
    return x, json.loads(m.read_text(encoding="utf-8"))["latency_s"]


def eg_envelope(render_bin, tmp_path, attack: float, decay: float, duration: float) -> tuple[np.ndarray, float]:
    ev = [{"t": HIT_S, "type": "note_on", "note": 120, "velocity": 100}]
    x, lat = render(render_bin, tmp_path, {**TONE, "eg_attack": attack, "eg_decay": decay, "eg_sustain": False}, ev, duration)
    hp = butter(4, 8000, "highpass", fs=SR, output="sos")
    return np.abs(hilbert(sosfiltfilt(hp, x))), HIT_S + lat


@pytest.mark.parametrize("knob", [0.0, 10.0])
def test_eg_attack_ends(render_bin, tmp_path, knob):
    want = law("eg_attack", knob)
    env, t0 = eg_envelope(render_bin, tmp_path, knob, 0.0, HIT_S + want + 0.1)
    got = np.argmax(env) / SR - t0
    assert abs(got / want - 1) < 0.10, (knob, got, want)


@pytest.mark.parametrize("knob", [0.0, 10.0])
def test_eg_decay_ends(render_bin, tmp_path, knob):
    want = law("eg_decay", knob)
    env, _ = eg_envelope(render_bin, tmp_path, 0.0, knob, HIT_S + 1.3 * want + 0.1)
    i = int(np.argmax(env))
    db = 20 * np.log10(np.maximum(env[i:], 1e-12) / env[i])
    a, b = np.argmax(db < -10), np.argmax(db < -30)
    got = (b - a) / SR * 2.0  # −10 to −30 dB is half of 0 to −40 dB on an exponential
    assert abs(got / want - 1) < 0.10, (knob, got, want)


def crossings(x: np.ndarray) -> np.ndarray:
    i = np.nonzero((x[:-1] < 0) & (x[1:] >= 0))[0]
    return i + (-x[i]) / (x[i + 1] - x[i])


@pytest.mark.parametrize("knob", [1.0, 5.0, 10.0])
def test_glide_time_constant(render_bin, tmp_path, knob):
    want = law("glide", knob)
    t_glide = 0.3
    ev = [{"t": 0.0, "type": "note_on", "note": 96, "velocity": 100},
          {"t": t_glide - 0.01, "type": "set", "id": "glide", "value": knob},
          {"t": t_glide, "type": "note_on", "note": 108, "velocity": 100}]
    params = {**TONE, "vco_frequency": 5.0, "vco_pulse": True, "vcf_cutoff": cutoff_knob(5000.0),
              "glide": 0.0, "vca_on": True}
    x, lat = render(render_bin, tmp_path, params, ev, t_glide + 4.0 * want + 0.05)
    c = crossings(sosfiltfilt(butter(4, 1000, "highpass", fs=SR, output="sos"), x)) / SR
    f, t = 1 / np.diff(c), (c[1:] + c[:-1]) / 2
    t0 = t_glide + lat
    start = np.median(f[(t > 0.1) & (t < t_glide - 0.02)])
    rem = 1 - np.log2(f / start)  # remaining distance to the octave above, 1 → 0
    after = t > t0

    def first_below(level: float) -> float:
        j = int(np.argmax(after & (rem < level)))
        # interpolate between the period before and this one
        return t[j - 1] + (t[j] - t[j - 1]) * (rem[j - 1] - level) / (rem[j - 1] - rem[j])

    got = first_below(math.exp(-2)) - first_below(math.exp(-1))
    assert abs(got / want - 1) < 0.10, (knob, got, want)


@pytest.mark.parametrize("hz", [125.0, 500.0, 2000.0, 8000.0])
def test_lp_self_oscillation_follows_the_cutoff(render_bin, tmp_path, hz):
    ev = [{"t": 0.0, "type": "note_on", "note": 0, "velocity": 100}]
    params = {**TONE, "vco_frequency": 0.0, "vcf_cutoff": cutoff_knob(hz), "vcf_resonance": 10.0, "vca_on": True}
    x, _ = render(render_bin, tmp_path, params, ev, 1.0)
    y = sosfiltfilt(butter(2, hz / 4, "highpass", fs=SR, output="sos"), x[SR // 2:])
    c = crossings(y)
    got = (len(c) - 1) * SR / (c[-1] - c[0])
    # Within 3 % of the cutoff (the measured ratio runs 0.976 at 125 Hz to 0.992 at 8 kHz).
    assert abs(got / hz - 1) < 0.03, (hz, got)
