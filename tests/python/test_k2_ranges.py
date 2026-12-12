"""K2.7: the ends of Kettle's envelope ranges, and the pink noise slope, measured on
renders (verifier K2.5 findings 9 and 10).

Long decays (VCA and VCF 10 s, VCO 6 s) do not finish in a short render, so the decay
time comes from the slope of the log of the envelope over its first seconds, against a
known floor: zero amplitude for the VCA, and for pitch envelopes the pitch of a second
render without the envelope. Decay time = tau ln 10 (D-060), within 10 %.

The 1 ms VCO decay is shorter than a cycle of the usual test tone. It is measured at
192 kHz on a 6 kHz tone under a 10 kHz low-pass, where the instantaneous pitch resolves
tens of microseconds.

Pink noise: Welch PSD of the voice's output with the pink and then the white source, the
same seed, the filter open. The slope of their ratio over 50 Hz-10 kHz is the pink
filter's own slope, whatever the filter and output coupling add.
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
CONTROLS = {c["id"]: c for c in json.loads((ROOT / "spec" / "kettle" / "controls.json").read_text(encoding="utf-8"))["controls"]}
HIT_S = 0.2


def law(id: str, k: float) -> float:
    c, v = CONTROLS[id], CONTROLS[id]["value"]
    t = (k - c["panel"]["min"]) / (c["panel"]["max"] - c["panel"]["min"])
    if v["curve"] == "exp":
        return v["at_min"] * (v["at_max"] / v["at_min"]) ** t
    return v["at_min"] + (v["at_max"] - v["at_min"]) * t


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
    """Audio and the hit time at the output (event time plus the engine's latency)."""
    init = json.loads((ROOT / "spec" / "kettle" / "init_patch.json").read_text(encoding="utf-8"))
    init["params"].update(params)
    p, e, w, m = tmp_path / "p.json", tmp_path / "e.json", tmp_path / "o.wav", tmp_path / "m.json"
    p.write_text(json.dumps(init), encoding="utf-8")
    events = [{"t": 0.0, "type": "set", "id": "volume", "value": 10}]
    if hit:
        events.append({"t": HIT_S, "type": "note_on", "note": 60, "velocity": 127})
    e.write_text(json.dumps({"duration_s": duration, "events": events}), encoding="utf-8")
    subprocess.run([str(render_bin), "--instrument", "kettle", "--patch", str(p), "--events", str(e),
                    "--out", str(w), "--settle-s", "0.3", "--sample-rate", str(sr), "--metrics", str(m)],
                   cwd=ROOT, check=True, capture_output=True)
    x, got_sr = sf.read(w, dtype="float64")
    assert got_sr == sr
    return x, HIT_S + json.loads(m.read_text(encoding="utf-8"))["latency_s"]


def pitch_hz(x: np.ndarray, sr: int, smooth_s: float) -> np.ndarray:
    f = np.diff(np.unwrap(np.angle(hilbert(x)))) * sr / (2 * math.pi)
    k = max(1, int(round(smooth_s * sr)))
    return np.convolve(f, np.ones(k) / k, mode="same")


def tau_from_log_slope(env: np.ndarray, sr: int, t0: float, t1: float) -> float:
    i0, i1 = int(t0 * sr), int(t1 * sr)
    t = np.arange(i0, i1) / sr
    slope = np.polyfit(t, np.log(np.maximum(env[i0:i1], 1e-12)), 1)[0]
    return -1.0 / slope


TONE = {"vco1_freq": knob_for("vco1_freq", 5000.0), "vco1_square": False, "vco1_level": 6.0,
        "vco1_eg_amount": 5.0, "vcf_eg_amount": 5.0, "vcf_cutoff": knob_for("vcf_cutoff", 7000.0),
        "vcf_resonance": 0.0, "noise_level": 0.0, "vco2_level": 0.0}


def test_vca_decay_10_s(render_bin, tmp_path):
    want = law("vca_decay", 10.0)
    x, hit = render(render_bin, tmp_path, {**TONE, "vca_decay": 10.0}, HIT_S + 4.0)
    env = np.abs(hilbert(x))
    got = tau_from_log_slope(env, 48_000, hit + 0.1, hit + 3.8) * math.log(10)
    print(f"decay {got:.5g} s vs {want:.5g} s ({100 * (got / want - 1):+.1f} %)")
    assert abs(got / want - 1) < 0.10, (got, want)


def pitch_decay(render_bin, tmp_path, params: dict, eg: dict, dur: float, smooth_s: float, window, sr=48_000):
    """Decay time of a pitch envelope: octaves above the pitch of the same patch unhit."""
    x, hit = render(render_bin, tmp_path, {**params, **eg}, dur, sr)
    ref, _ = render(render_bin, tmp_path, params, dur, sr)
    f, f0 = pitch_hz(x, sr, smooth_s), pitch_hz(ref, sr, smooth_s)
    rest = np.median(f0[int((HIT_S + 0.05) * sr):-int(0.05 * sr)])
    octaves = np.log2(np.maximum(f, 1.0) / rest)
    return tau_from_log_slope(octaves, sr, hit + window[0], hit + window[1]) * math.log(10)


def test_vco_decay_6_s(render_bin, tmp_path):
    want = law("vco_decay", 10.0)
    params = {**TONE, "vco1_freq": knob_for("vco1_freq", 1000.0), "vcf_cutoff": 10.0,
              "vco_decay": 10.0, "vca_decay": 10.0}
    got = pitch_decay(render_bin, tmp_path, params, {"vco1_eg_amount": 6.0}, HIT_S + 4.0, 0.01, (0.1, 3.8))
    print(f"decay {got:.5g} s vs {want:.5g} s ({100 * (got / want - 1):+.1f} %)")
    assert abs(got / want - 1) < 0.10, (got, want)


def test_vcf_decay_10_s(render_bin, tmp_path):
    want = law("vcf_decay", 10.0)
    params = {**TONE, "vco1_level": 0.0, "noise_level": 0.05, "vcf_resonance": 10.0,
              "vcf_cutoff": knob_for("vcf_cutoff", 1000.0), "vcf_decay": 10.0, "vca_decay": 10.0}
    got = pitch_decay(render_bin, tmp_path, params, {"vcf_eg_amount": 5.0 + 5.0 / 8.0}, HIT_S + 4.0, 0.01,
                      (0.1, 3.8))
    print(f"decay {got:.5g} s vs {want:.5g} s ({100 * (got / want - 1):+.1f} %)")
    assert abs(got / want - 1) < 0.10, (got, want)


def test_vco_decay_1_ms(render_bin, tmp_path):
    want = law("vco_decay", 0.0)
    params = {**TONE, "vco1_freq": knob_for("vco1_freq", 6000.0), "vcf_cutoff": knob_for("vcf_cutoff", 10_000.0),
              "vco_decay": 0.0, "vca_decay": 10.0}
    # Fit from 1.5 ms after the hit (past the 1 ms attack) to the 10 % point.
    got = pitch_decay(render_bin, tmp_path, params, {"vco1_eg_amount": 6.0}, HIT_S + 0.3, 0.00005,
                      (0.0015, 0.0025), sr=192_000)
    print(f"decay {got:.5g} s vs {want:.5g} s ({100 * (got / want - 1):+.1f} %)")
    assert abs(got / want - 1) < 0.10, (got, want)


def test_pink_slope_on_the_output_at_192k(render_bin, tmp_path):
    sr = 192_000
    params = {"vco1_level": 0.0, "noise_level": 5.0, "vcf_cutoff": 10.0, "vcf_resonance": 0.0,
              "vcf_eg_amount": 5.0, "vca_decay": 10.0}
    psd = {}
    for pink in (False, True):
        x, hit = render(render_bin, tmp_path, {**params, "noise_pink": pink}, HIT_S + 2.0, sr)
        seg = x[int((hit + 0.01) * sr):]
        f, p = welch(seg, sr, nperseg=1 << 15)
        psd[pink] = (f, p)
    f = psd[True][0]
    band = (f >= 50) & (f <= 10_000)
    ratio_db = 10 * np.log10(psd[True][1][band] / psd[False][1][band])
    octs = np.log2(f[band])
    # Equal weight per octave: fit on log-spaced bin averages.
    edges = np.linspace(octs[0], octs[-1], 41)
    centres, values = [], []
    for a, b in zip(edges[:-1], edges[1:]):
        sel = (octs >= a) & (octs < b)
        if sel.any():
            centres.append(octs[sel].mean())
            values.append(ratio_db[sel].mean())
    slope, _ = np.polyfit(centres, values, 1)
    ripple = np.max(np.abs(np.array(values) - np.polyval([slope, _], centres)))
    print(f"pink slope {slope:.2f} dB/oct, ripple {ripple:.2f} dB")
    assert abs(slope + 3.0) < 0.5, slope
    assert ripple < 1.5, ripple
