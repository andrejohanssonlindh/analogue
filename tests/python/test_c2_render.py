"""C2.8: Colander measured on renders through the render CLI.

- Sub ratios: each sub of each VCO at /1../16 sounds at its VCO's frequency over N
  within 0.1 cent (the VCO at C8, measured in the same way, the VCA held open with EG
  Held). Frequency from the zero crossings of the decimated output, interpolated.
- Envelope range ends (D-112 row 15, spec/colander/controls.json laws): VCA EG attack
  1 ms and 10 s (0 to peak), decay 5 ms and 10 s (peak to 10 %), within 10 %, with
  tools/measure_env.py on the amplitude (Hilbert magnitude) of a near-sine: VCO 1's
  square at C8 under a 5 kHz low-pass. Decay: a note holds the peak (gate hold) and the
  decay follows its note-off (measure_env's release segment). Attack: a note released
  inside the attack, so the decay follows the peak at once (measure_env's attack).
- VCF EG decay at knobs 3 and 6: the pitch of the self-oscillating ladder, which follows
  the cutoff, in octaves above its rest (as Kettle's K2.4a).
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
CONTROLS = {c["id"]: c for c in json.loads((ROOT / "spec" / "colander" / "controls.json").read_text(encoding="utf-8"))["controls"]}
SOURCES = ("vco1_level", "vco1_sub1_level", "vco1_sub2_level", "vco2_level", "vco2_sub1_level", "vco2_sub2_level")


def law(id: str, k: float) -> float:
    v = CONTROLS[id]["value"]
    t = k / 10.0
    return v["at_min"] * (v["at_max"] / v["at_min"]) ** t if v["curve"] == "exp" else v["at_min"] + (v["at_max"] - v["at_min"]) * t


@pytest.fixture(scope="module")
def render_bin():
    subprocess.run(["cargo", "build", "-q", "-p", "render", "--release"], cwd=ROOT, check=True)
    exe = ROOT / "target" / "release" / ("render.exe" if sys.platform == "win32" else "render")
    assert exe.is_file()
    return exe


def render(render_bin, tmp_path, params: dict, events: list, duration: float) -> tuple[np.ndarray, float]:
    """Audio and the engine's latency, s."""
    init = json.loads((ROOT / "spec" / "colander" / "init_patch.json").read_text(encoding="utf-8"))
    init["params"].update({k: 0.0 for k in SOURCES})
    init["params"].update(params)
    p, e, w, m = tmp_path / "p.json", tmp_path / "e.json", tmp_path / "o.wav", tmp_path / "m.json"
    p.write_text(json.dumps(init), encoding="utf-8")
    e.write_text(json.dumps({"duration_s": duration, "events": events}), encoding="utf-8")
    subprocess.run([str(render_bin), "--instrument", "colander", "--patch", str(p), "--events", str(e),
                    "--out", str(w), "--metrics", str(m)], cwd=ROOT, check=True, capture_output=True)
    x, sr = sf.read(w, dtype="float64")
    assert sr == SR
    return x, json.loads(m.read_text(encoding="utf-8"))["latency_s"]


def zc_hz(x: np.ndarray) -> float:
    i = np.nonzero((x[:-1] < 0.0) & (x[1:] >= 0.0))[0]
    c = i + (-x[i] / (x[i + 1] - x[i]))
    return (len(c) - 1) * SR / (c[-1] - c[0])


SAW_HELD = {"vco1_wave": 2.0, "vco2_wave": 2.0, "vco1_freq": 10.0, "vco2_freq": 10.0, "cutoff": 10.0,
            "volume": 10.0, "eg": 2.0, "vca_attack": 0.0}


@pytest.mark.parametrize("vco", [1, 2])
def test_sub_ratios_are_exact_for_every_divisor(render_bin, tmp_path, vco):
    def measure(level: str, **more) -> float:
        x, _ = render(render_bin, tmp_path, {**SAW_HELD, level: 10.0, **more}, [], 1.2)
        return zc_hz(x[int(0.2 * SR):])

    f_vco = measure(f"vco{vco}_level")
    assert abs(1200 * math.log2(f_vco / 4186.009)) < 1.0, f_vco
    worst = 0.0
    for sub in (1, 2):
        for n in range(1, 17):
            f = measure(f"vco{vco}_sub{sub}_level", **{f"vco{vco}_sub{sub}_freq": float(16 - n)})
            cents = 1200 * math.log2(f * n / f_vco)
            worst = max(worst, abs(cents))
            assert abs(cents) < 0.1, (vco, sub, n, f, cents)
    print(f"VCO {vco}: {f_vco:.3f} Hz, worst sub ratio error {worst:.4f} cents")


TONE = {"vco1_wave": 0.0, "vco1_freq": 10.0, "vco1_level": 5.0, "cutoff": 10.0 * math.log(5000 / 20) / math.log(1000),
        "volume": 10.0, "vcf_eg_amount": 5.0}
NOTE_S = 0.2


def envelope(render_bin, tmp_path, params: dict, hold_s: float, tail_s: float) -> tuple[np.ndarray, float, float]:
    """Amplitude trace, note-on and note-off times at the output."""
    off = NOTE_S + hold_s
    x, lat = render(render_bin, tmp_path, {**TONE, **params},
                    [{"t": NOTE_S, "type": "note_on", "note": 60, "velocity": 100},
                     {"t": off, "type": "note_off", "note": 60}], off + tail_s)
    return np.abs(hilbert(x)), NOTE_S + lat, off + lat


@pytest.mark.parametrize("knob", [0.0, 10.0])
def test_vca_attack_ends(render_bin, tmp_path, knob):
    # A note released inside the attack: the attack runs to the peak, then the decay
    # (0.22 s) follows at once (D-112 row 16). measure_env's "decay" segment is that
    # decay; its gate-off is only the analysis boundary, inside the decay.
    want = law("vca_attack", knob)
    env, on, _ = envelope(render_bin, tmp_path, {"vca_attack": knob, "vca_decay": 5.0}, 0.0005, want + 1.0)
    m = measure_env.measure_segments(env, SR, on, on + want + 0.3)
    got = m["attack"]["time_s"]
    assert got is not None, m["attack"]
    print(f"attack knob {knob}: {got:.5f} s (law {want} s)")
    assert abs(got / want - 1) < 0.10, (knob, got, want)


@pytest.mark.parametrize("knob", [0.0, 10.0])
def test_vca_decay_ends(render_bin, tmp_path, knob):
    want = law("vca_decay", knob)
    env, on, off = envelope(render_bin, tmp_path, {"vca_attack": 0.0, "vca_decay": knob}, 0.1, min(3.0 * want, 12.0) + 0.05)
    m = measure_env.measure_segments(env, SR, on, off)
    got = m["release"]["tau_s"] * math.log(10.0)
    print(f"decay knob {knob}: {got:.5f} s (law {want} s)")
    assert abs(got / want - 1) < 0.10, (knob, got, want)


def octaves_above_rest(x: np.ndarray) -> np.ndarray:
    """Instantaneous pitch in octaves above the pitch of the last 10 %, smoothed over 0.25 ms."""
    a = hilbert(x)
    f = np.diff(np.unwrap(np.angle(a))) * SR / (2 * math.pi)
    k = 12
    f = np.convolve(f, np.ones(k) / k, mode="same")
    rest = np.median(f[-len(f) // 10:])
    return np.log2(np.maximum(f, 1.0) / rest)


@pytest.mark.parametrize("knob", [3.0, 6.0])
def test_vcf_decay(render_bin, tmp_path, knob):
    # The ladder self-oscillating at 1 kHz (kicked by VCO 1 at a low level), +1 octave of
    # VCF EG at the 8 V peak; the note holds both EGs at the peak, then both decay, the
    # VCA's over 10 s (it stays open). The pitch follows the cutoff: its decay is the EG's.
    want = law("vcf_decay", knob)
    params = {"vco1_wave": 2.0, "vco1_freq": 0.0, "vco1_level": 0.05, "resonance": 10.0,
              "cutoff": 10.0 * math.log(1000 / 20) / math.log(1000), "vcf_eg_amount": 5.0 + 5.0 / 8.0,
              "vcf_attack": 0.0, "vcf_decay": knob, "vca_attack": 0.0, "vca_decay": 10.0, "volume": 10.0}
    off = NOTE_S + 0.3
    x, lat = render(render_bin, tmp_path, params,
                    [{"t": NOTE_S, "type": "note_on", "note": 60, "velocity": 100},
                     {"t": off, "type": "note_off", "note": 60}], off + 6.0 * want + 0.2)
    env = octaves_above_rest(x)
    m = measure_env.measure_segments(env, SR, NOTE_S + lat, off + lat)
    got = m["release"]["tau_s"] * math.log(10.0)
    print(f"VCF decay knob {knob}: {got:.4f} s (law {want:.4f} s)")
    assert abs(got / want - 1) < 0.10, (knob, got, want)
