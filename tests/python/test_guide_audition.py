"""P5.13a: the listening guide (tools/guide_audition.py). Each pair holds a clean clip and
the same sound with one defect, exaggerated. The defect must be measurably present in its
clip and absent from the clean one, so the page teaches the right thing."""

import sys
from pathlib import Path

import numpy as np

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools"))
import guide_audition as g  # noqa: E402

FS = g.FS


def band_energy(y, lo, hi):
    sp = np.abs(np.fft.rfft(y * np.hanning(len(y)))) ** 2
    f = np.fft.rfftfreq(len(y), 1 / FS)
    return sp[(f >= lo) & (f < hi)].sum() / sp.sum()


def inharmonic_fraction(y, f0):
    """Spectral energy farther than 3 % of f0 from every harmonic of f0."""
    sp = np.abs(np.fft.rfft(y * np.hanning(len(y)))) ** 2
    f = np.fft.rfftfreq(len(y), 1 / FS)
    dist = np.abs(f / f0 - np.round(f / f0))
    return sp[(dist > 0.03) & (f > 20)].sum() / sp.sum()


def test_every_pair_renders():
    pairs = g.render()
    ids = [p["id"] for p in g.PAIRS]
    assert set(pairs) == set(ids) and len(ids) >= 6
    for pid, (clean, bad) in pairs.items():
        assert clean.shape == bad.shape, pid
        assert np.isfinite(clean).all() and np.isfinite(bad).all(), pid
        assert 0.05 < np.abs(clean).max() <= 1.0 and 0.05 < np.abs(bad).max() <= 1.0, pid


def test_aliasing_pair():
    # A held saw at 3.1 kHz: the naive one folds harmonics back to inharmonic tones.
    clean, bad = g.aliasing_pair(held=True)
    assert inharmonic_fraction(clean, g.ALIAS_HELD_HZ) < 1e-4
    assert inharmonic_fraction(bad, g.ALIAS_HELD_HZ) > 1e-3


def test_zipper_pair():
    # Stepped gain changes add broadband clicks above the tone; a smooth fade does not.
    clean, bad = g.render()["zipper"]
    hf = lambda y: band_energy(y, 6000, 20000)
    assert hf(bad) > 3 * hf(clean)


def test_click_pair():
    clean, bad = g.render()["click"]
    d = lambda y: np.abs(np.diff(y)).max()
    assert d(bad) > 4 * d(clean)


def test_dc_thump_pair():
    clean, bad = g.render()["dc_thump"]
    lf = lambda y: band_energy(y, 0, 40)
    assert lf(bad) > 10 * lf(clean)


def test_clipping_pair():
    # Hard clipping adds strong high harmonics; the soft saturation of the clean twin
    # adds far less.
    clean, bad = g.render()["clipping"]
    hf = lambda y: band_energy(y, 4000, 20000)
    assert hf(bad) > 5 * hf(clean)


def test_stepped_glide_pair():
    clean, bad = g.render()["stepped_glide"]
    # The stepped glide jumps: its instantaneous frequency has big jumps, the clean one
    # moves continuously.
    def max_jump(y):
        z = np.flatnonzero((y[:-1] < 0) & (y[1:] >= 0))
        period = np.diff(z)
        return np.abs(np.diff(period)).max() / np.median(period)
    assert max_jump(bad) > 3 * max_jump(clean)


def test_natural_wobbles_are_marked_natural():
    # Beating of detuned oscillators and resonance ringing are how analog synths sound,
    # not defects: the page must say so.
    natural = {p["id"] for p in g.PAIRS if p["natural"]}
    assert natural == {"beating", "ringing"}


def test_ringing_pair_wobbles():
    # Resonance ringing near the note: the level pulses (20 ms RMS varies a lot); with the
    # cutoff far above the note it is steady.
    steady, wobbly = g.render()["ringing"]

    def ripple(y):
        w = int(0.02 * FS)
        r = np.sqrt(np.convolve(y * y, np.ones(w) / w, "valid"))
        return r.std() / r.mean()

    assert ripple(wobbly) > 2 * ripple(steady)
