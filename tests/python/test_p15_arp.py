"""P15.5d (verifier P15.5 finding 6): the render CLI plays the arpeggiator from `set`
events. Steps start on the tempo grid, sound for the gate fraction and walk the held notes
in pattern order (D-053)."""

import json
import subprocess
import sys
import tempfile
from pathlib import Path

import numpy as np
import soundfile as sf

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools"))
import render_presets  # noqa: E402

SR = 48_000
STEP = SR * 60 / 120 / 4  # 120 BPM, 1/16: 6000 samples


def _render(sets: dict, notes: list[int], dur: float) -> np.ndarray:
    events = [{"t": 0.0, "type": "set", "id": k, "value": v} for k, v in sets.items()]
    events += [{"t": 0.0, "type": "note_on", "note": n, "velocity": 100} for n in notes]
    events += [{"t": dur - 0.05, "type": "note_off", "note": n} for n in notes]
    with tempfile.TemporaryDirectory() as t:
        ev, wav = Path(t) / "ev.json", Path(t) / "out.wav"
        ev.write_text(json.dumps({"duration_s": dur, "events": events}), encoding="utf-8")
        subprocess.run([str(render_presets.render_exe()), "--patch", str(ROOT / "spec" / "init_patch.json"),
                        "--events", str(ev), "--out", str(wav), "--sample-rate", str(SR),
                        "--seed", "1", "--slop", "0"], check=True, capture_output=True)
        x, sr = sf.read(wav)
    assert sr == SR
    return x if x.ndim == 1 else x[:, 0]


def _envelope(x: np.ndarray, win: int = 480) -> np.ndarray:
    """RMS over the trailing `win` samples (10 ms: smooth over a C4 period)."""
    return np.sqrt(np.convolve(x * x, np.ones(win) / win)[:len(x)])


def _pitch(seg: np.ndarray) -> float:
    s = np.abs(np.fft.rfft(seg * np.hanning(len(seg)), 1 << 17))
    f = np.fft.rfftfreq(1 << 17, 1 / SR)
    lo = np.searchsorted(f, 150.0)
    return float(f[lo + int(np.argmax(s[lo:np.searchsorted(f, 600.0)]))])


def test_render_cli_plays_arp_steps_on_the_grid():
    sets = {"arp_on": 1, "arp_pattern": 0, "arp_tempo": 120, "arp_division": 3, "arp_gate": 50,
            "amp_attack": 0, "amp_decay": 0, "amp_sustain": 10, "amp_release": 0,
            "filter_cutoff": 10}
    x = _render(sets, [67, 60], 1.0)
    env = _envelope(x)
    # Onset: the first sample above 5 % of the peak after at least 10 ms below it.
    loud = np.flatnonzero(np.abs(x) > 0.05 * np.abs(x).max())
    onsets = loud[np.concatenate(([True], np.diff(loud) > 480))]
    onsets = onsets[onsets < len(x) - STEP]
    assert len(onsets) >= 6, onsets
    grid = np.round(onsets / STEP) * STEP
    # Within 2 ms of the step grid (attack and envelope smoothing).
    assert np.max(np.abs(onsets - grid)) < 0.002 * SR, (onsets, grid)
    assert set(np.diff(grid).astype(int)) == {int(STEP)}, "one onset per step"
    # Gate 50 %: silent in the second half of each step.
    for g in grid[:6].astype(int):
        mid, quiet = env[g + int(0.2 * STEP):g + int(0.4 * STEP)], env[g + int(0.75 * STEP):g + int(0.95 * STEP)]
        assert quiet.mean() < 0.1 * mid.mean(), g
    # Up over {C4, G4}: C4, G4, C4, ...
    want = [261.63, 392.0]
    for i, g in enumerate(grid[:6].astype(int)):
        f = _pitch(x[g + 200:g + int(0.45 * STEP)])
        assert abs(12 * np.log2(f / want[(i + int(round(grid[0] / STEP))) % 2])) < 0.5, (i, f)


def test_render_cli_without_arp_plays_the_chord_held():
    sets = {"amp_attack": 0, "amp_decay": 0, "amp_sustain": 10, "amp_release": 0}
    env = _envelope(_render(sets, [67, 60], 0.6), 2400)
    held = env[int(0.05 * SR):int(0.5 * SR)]
    assert held.min() > 0.5 * held.mean(), "no steps with the arp off"
