"""CU1.3: Curdle measured on renders through the render CLI (D-204, PLAN §5), stereo at
48 kHz, the last 1.5 s of a 4 s held A3 (220 Hz):

- Above the edge (COUPLE at its default) the swarm curdles: its spectrum is a line
  spectrum (spectral flatness at most half the cloud's, COUPLE 0) and the two channels
  move together (L/R correlation above 0.9, the cloud's below 0.85).
- A curdled note is in tune: its fundamental within 10 cents of 220 Hz.
- CLUSTERS 2 splits the swarm into two opposite clumps: the second harmonic carries more
  energy than the first, which drops by at least 12 dB against a single clump.
- The same seed renders the same file; another seed does not.
"""

import json
import subprocess
import sys
from pathlib import Path

import numpy as np
import pytest
import soundfile as sf
from scipy.signal import welch

ROOT = Path(__file__).resolve().parents[2]
SR, NOTE_HZ, SECS, TAIL = 48_000, 220.0, 4.0, 1.5


@pytest.fixture(scope="module")
def render_bin():
    subprocess.run(["cargo", "build", "-q", "-p", "render", "--release"], cwd=ROOT, check=True)
    exe = ROOT / "target" / "release" / ("render.exe" if sys.platform == "win32" else "render")
    assert exe.is_file()
    return exe


def render(render_bin, tmp_path, params: dict, seed: int = 3) -> np.ndarray:
    init = json.loads((ROOT / "spec" / "curdle" / "init_patch.json").read_text(encoding="utf-8"))
    # An open filter and the envelope held: the swarm itself.
    init["params"].update({"cutoff": 10.0, "env_amt": 0.0, "attack": 0.0, "sustain": 10.0, **params})
    name = f"{abs(hash(json.dumps(params, sort_keys=True))) % 10**8}-{seed}"
    p, e, w = tmp_path / f"{name}.p.json", tmp_path / f"{name}.e.json", tmp_path / f"{name}.wav"
    p.write_text(json.dumps(init), encoding="utf-8")
    e.write_text(json.dumps({"duration_s": SECS, "events": [{"t": 0.0, "type": "note_on", "note": 57,
                                                            "velocity": 100}]}), encoding="utf-8")
    subprocess.run([str(render_bin), "--instrument", "curdle", "--patch", str(p), "--events", str(e),
                    "--out", str(w), "--sample-rate", str(SR), "--seed", str(seed)],
                   cwd=ROOT, check=True, capture_output=True)
    x, sr = sf.read(w, dtype="float64")
    assert sr == SR and x.shape == (int(SECS * SR), 2) and np.isfinite(x).all()
    return x[-int(TAIL * SR):]


def flatness(x: np.ndarray) -> float:
    f, p = welch(x.mean(axis=1), SR, nperseg=8192)
    band = (f > 50) & (f < 8000)
    p = p[band] + 1e-20
    return float(np.exp(np.mean(np.log(p))) / np.mean(p))


def harmonic_db(x: np.ndarray, h: int) -> float:
    f, p = welch(x.mean(axis=1), SR, nperseg=16384)
    at = np.abs(f - h * NOTE_HZ) < 6.0
    return float(10 * np.log10(p[at].sum() + 1e-20))


def corr(x: np.ndarray) -> float:
    return float(np.corrcoef(x[:, 0], x[:, 1])[0, 1])


def test_above_the_edge_the_swarm_curdles(render_bin, tmp_path):
    cloud = render(render_bin, tmp_path, {"couple": 0.0})
    curd = render(render_bin, tmp_path, {})
    fc, fl = flatness(cloud), flatness(curd)
    cc, cl = corr(cloud), corr(curd)
    print(f"flatness cloud {fc:.4f} curd {fl:.4f}; L/R corr cloud {cc:.3f} curd {cl:.3f}")
    assert fl <= 0.5 * fc
    assert cl > 0.9 and cc < 0.85


def test_a_curdled_note_is_in_tune(render_bin, tmp_path):
    x = render(render_bin, tmp_path, {}).mean(axis=1)
    n = len(x) * 8
    spec = np.abs(np.fft.rfft(x * np.hanning(len(x)), n))
    f = np.fft.rfftfreq(n, 1 / SR)
    band = (f > 180) & (f < 260)
    peak = f[band][np.argmax(spec[band])]
    cents = 1200 * np.log2(peak / NOTE_HZ)
    print(f"fundamental {peak:.2f} Hz ({cents:+.1f} cents)")
    assert abs(cents) < 10


def test_two_clusters_move_the_energy_to_the_second_harmonic(render_bin, tmp_path):
    one = render(render_bin, tmp_path, {})
    two = render(render_bin, tmp_path, {"clusters": 1.0})
    h1_one, h1, h2 = harmonic_db(one, 1), harmonic_db(two, 1), harmonic_db(two, 2)
    print(f"one clump H1 {h1_one:.1f} dB; two clumps H1 {h1:.1f} dB, H2 {h2:.1f} dB")
    assert h2 > h1 and h1 <= h1_one - 12


def test_seeded(render_bin, tmp_path):
    a = render(render_bin, tmp_path, {}, seed=4)
    b = render(render_bin, tmp_path, {"volume": 7.0}, seed=4)  # the init value: another file name
    c = render(render_bin, tmp_path, {}, seed=5)
    assert np.array_equal(a, b) and not np.array_equal(a, c)
