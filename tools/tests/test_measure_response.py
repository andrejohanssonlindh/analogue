"""P2.2: swept-sine (log-chirp) deconvolution recovers known filter responses
within 0.05 dB, and separates harmonic distortion from the linear response."""

import sys
from pathlib import Path

import numpy as np
import pytest
from scipy import signal

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import measure_response as mr  # noqa: E402

SR = 48_000
TOL_DB = 0.05
FREQS = np.geomspace(20.0, 16_000.0, 200)


def measure(system, level=0.5, tail_s=1.0, **kw):
    sweep = mr.make_sweep(SR, level=level)
    x = np.concatenate([sweep.x, np.zeros(int(tail_s * SR))])
    y = system(x)
    return mr.response_db(y, sweep, FREQS, **kw)


def exact_db(sos):
    _, h = signal.sosfreqz(sos, worN=FREQS, fs=SR)
    return 20 * np.log10(np.abs(h))


def assert_close(measured, expected, floor_db=-200.0):
    # Compare where the true response is above the numerical floor.
    mask = expected > floor_db
    assert mask.sum() > 50
    err = np.abs(measured[mask] - expected[mask])
    assert err.max() < TOL_DB, f"max error {err.max():.4f} dB at {FREQS[mask][err.argmax()]:.1f} Hz"


@pytest.mark.parametrize("fc", [100.0, 1_000.0, 10_000.0])
def test_butterworth_lowpass_4th_order(fc):
    sos = signal.butter(4, fc, "low", fs=SR, output="sos")
    assert_close(measure(lambda x: signal.sosfilt(sos, x)), exact_db(sos))


def test_butterworth_highpass():
    sos = signal.butter(2, 200.0, "high", fs=SR, output="sos")
    assert_close(measure(lambda x: signal.sosfilt(sos, x)), exact_db(sos))


def test_high_q_resonance():
    # 2-pole resonator, Q = 30 at 500 Hz: long ringing, sharp peak.
    b, a = signal.iirpeak(500.0, 30.0, fs=SR)
    sos = signal.tf2sos(b, a)
    assert_close(measure(lambda x: signal.sosfilt(sos, x), tail_s=2.0), exact_db(sos))


def test_resonant_4pole_cascade():
    # Four identical one-poles with global negative feedback (k = 3): the shape of
    # the analytic prototype H(s) = 1 / ((1 + s/wc)^4 + k), bilinear-transformed.
    wc = 2 * np.pi * 1_000.0
    num = [wc**4]
    den = np.polyadd(np.poly([-wc] * 4), [3 * wc**4])
    b, a = signal.bilinear(num, den, fs=SR)
    sos = signal.tf2sos(b, a)
    assert_close(measure(lambda x: signal.sosfilt(sos, x), tail_s=2.0), exact_db(sos))


def test_gain_and_delay():
    def system(x):
        return 0.5 * np.concatenate([np.zeros(137), x[:-137]])

    got = measure(system)
    assert np.abs(got - 20 * np.log10(0.5)).max() < TOL_DB


def test_harmonic_distortion_is_separated():
    # y = x + a x^3 driven at amplitude A: linear gain is exactly 1 + (3/4) a A^2;
    # the cubic's 3rd-harmonic image must not leak into the measurement.
    a, level = 0.1, 0.5
    expected = 20 * np.log10(1 + 0.75 * a * level**2)
    got = measure(lambda x: x + a * x**3, level=level)
    assert np.abs(got - expected).max() < TOL_DB


def test_small_signal_tanh_is_flat():
    got = measure(lambda x: np.tanh(x), level=10 ** (-60 / 20))
    assert np.abs(got).max() < TOL_DB


def test_output_shorter_than_sweep_is_rejected():
    sweep = mr.make_sweep(SR)
    with pytest.raises(ValueError, match="shorter"):
        mr.response_db(np.zeros(len(sweep.x) // 2), sweep, FREQS)
