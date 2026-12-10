"""P2.3: self-oscillation meter reads pitch within 0.5 cent and amplitude within
0.1 dB on synthetic inputs, including harmonics, noise and decay."""

import sys
from pathlib import Path

import numpy as np
import pytest

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import measure_selfosc as ms  # noqa: E402

SR = 48_000
CENT_TOL = 0.5
rng = np.random.default_rng(1234)


def sine(f, dur=1.0, amp=0.5, phase=0.3, sr=SR):
    t = np.arange(int(dur * sr)) / sr
    return amp * np.sin(2 * np.pi * f * t + phase)


# PLAN §6 self-oscillation range is 50 Hz-10 kHz; include odd values.
FREQS = [50.0, 61.7, 440.0, 1234.5, 5_000.0, 10_000.0]


@pytest.mark.parametrize("f", FREQS)
def test_pure_sine_pitch_and_amplitude(f):
    r = ms.measure(sine(f), SR, target_hz=f)
    assert abs(r["cents"]) < CENT_TOL
    assert 20 * np.log10(r["amplitude"] / 0.5) == pytest.approx(0.0, abs=0.1)


@pytest.mark.parametrize("f", FREQS)
def test_detuned_sine_reports_offset(f):
    true = f * 2 ** (7.3 / 1200)  # +7.3 cents
    r = ms.measure(sine(true), SR, target_hz=f)
    assert r["cents"] == pytest.approx(7.3, abs=CENT_TOL)


@pytest.mark.parametrize("f", [50.0, 440.0, 5_000.0])
def test_saturated_sine_with_harmonics(f):
    # A tanh-saturated sine has strong odd harmonics, like a driven ladder near clipping.
    x = np.tanh(3.0 * sine(f, amp=1.0))
    r = ms.measure(x, SR, target_hz=f)
    assert abs(r["cents"]) < CENT_TOL
    assert r["harmonic_db"] > -40  # harmonics are present and reported


@pytest.mark.parametrize("f", [61.7, 1234.5])
def test_noise_and_decay(f):
    x = sine(f) * np.exp(-np.arange(SR) / SR) + 10 ** (-50 / 20) * rng.standard_normal(SR)
    r = ms.measure(x, SR, target_hz=f)
    assert abs(r["cents"]) < CENT_TOL


def test_settle_skips_startup():
    # A glide in the first 0.2 s must not bias the steady-state pitch.
    t = np.arange(int(1.2 * SR)) / SR
    f_t = np.where(t < 0.2, 300 + 700 * t, 440.0)
    x = 0.5 * np.sin(2 * np.pi * np.cumsum(f_t) / SR)
    r = ms.measure(x, SR, target_hz=440.0, settle_s=0.25)
    assert abs(r["cents"]) < CENT_TOL


def test_no_target_gives_frequency_only():
    r = ms.measure(sine(440.0), SR)
    assert r["freq_hz"] == pytest.approx(440.0, rel=1e-5)
    assert r["cents"] is None


def test_silence_is_not_oscillation():
    with pytest.raises(ValueError, match="no oscillation"):
        ms.measure(np.zeros(SR), SR, target_hz=440.0)


def test_too_short_is_rejected():
    with pytest.raises(ValueError, match="short"):
        ms.measure(sine(50.0, dur=0.05), SR)
