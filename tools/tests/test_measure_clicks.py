"""P2.5: click detector finds injected discontinuities and reports none on clean
(smooth, sine-like) signals. Steep band-limited waveforms are out of scope (D-002)."""

import sys
from pathlib import Path

import numpy as np
import pytest

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import measure_clicks as mc  # noqa: E402

SR = 48_000
T = np.arange(SR) / SR  # 1 s
TIME_TOL_S = 0.001


def sine(f, amp=0.5, phase=0.0):
    return amp * np.sin(2 * np.pi * f * T + phase)


def bl_saw(f, amp=0.5):
    x = np.zeros_like(T)
    k = 1
    while k * f < SR / 2:
        x += ((-1) ** (k + 1)) * np.sin(2 * np.pi * k * f * T) / k
        k += 1
    return amp * (2 / np.pi) * x


def raised_cosine_gate(x, on_s=0.1, off_s=0.8, ramp_s=0.005):
    g = np.zeros_like(x)
    n_on, n_off, r = int(on_s * SR), int(off_s * SR), int(ramp_s * SR)
    ramp = 0.5 - 0.5 * np.cos(np.pi * np.arange(r) / r)
    g[n_on : n_on + r] = ramp
    g[n_on + r : n_off] = 1.0
    g[n_off : n_off + r] = ramp[::-1]
    return x * g


CLEAN = {
    "sine_50": sine(50.0),
    "sine_440": sine(440.0),
    "sine_10k": sine(10_000.0),
    "chord": sine(220.0, 0.2) + sine(277.2, 0.2) + sine(329.6, 0.2),
    "gated_sine": raised_cosine_gate(sine(440.0)),
    "sine_plus_noise": sine(440.0) + 1e-3 * np.random.default_rng(3).standard_normal(SR),
    "silence": np.zeros(SR),
}


@pytest.mark.parametrize("name", list(CLEAN))
def test_no_false_positives_on_clean_signals(name):
    assert mc.detect(CLEAN[name], SR) == []


def assert_found(x, at_s):
    clicks = mc.detect(x, SR)
    assert len(clicks) == 1, clicks
    assert abs(clicks[0]["time_s"] - at_s) < TIME_TOL_S


@pytest.mark.parametrize("size", [1e-3, 1e-2, 0.2])
@pytest.mark.parametrize("base", ["sine_440", "sine_10k", "chord"])
def test_detects_injected_step(base, size):
    x = CLEAN[base].copy()
    at = 0.4321
    x[int(at * SR) :] += size
    assert_found(x, at)


def test_detects_step_above_noise():
    x = CLEAN["sine_plus_noise"].copy()
    x[int(0.6 * SR) :] += 0.03  # 30x the noise sigma
    assert_found(x, 0.6)


def test_detects_gain_jump():
    # Gain switched 0.5 -> 0.6 at a sine peak (e.g. a zipper step in a VCA).
    at = (0.25 + 100) / 440.0  # a positive peak of the 440 Hz sine
    x = CLEAN["sine_440"] * np.where(T < at, 1.0, 1.2)
    assert_found(x, at)


def test_detects_phase_reset():
    # Oscillator phase reset mid-cycle (0.3 cycle in) without band-limiting.
    at = 0.3 + 0.3 / 440.0
    x = np.where(T < at, sine(440.0), sine(440.0, phase=-2 * np.pi * 440.0 * at))
    assert_found(x, at)


def test_two_clicks_are_reported_separately():
    x = CLEAN["sine_440"].copy()
    x[int(0.2 * SR) :] += 0.01
    x[int(0.7 * SR) :] -= 0.01
    times = [c["time_s"] for c in mc.detect(x, SR)]
    assert len(times) == 2
    assert abs(times[0] - 0.2) < TIME_TOL_S and abs(times[1] - 0.7) < TIME_TOL_S


def test_click_report_has_level():
    x = CLEAN["sine_440"].copy()
    x[int(0.5 * SR) :] += 0.01
    (c,) = mc.detect(x, SR)
    assert -45 < c["level_db"] < -35  # a 0.01 step is -40 dBFS


def test_abrupt_sine_onset_after_silence_is_a_click():
    # A sine switched on hard at a non-zero phase: a real click, and a sine is fully
    # predictable short-term, so it must be reported without needing period history.
    at = 0.3 + 0.25 / 440.0  # at a positive peak
    x = np.where(T < at, 0.0, sine(440.0))
    clicks = mc.detect(x, SR)
    assert len(clicks) == 1
    assert abs(clicks[0]["time_s"] - at) < TIME_TOL_S


def test_band_limited_saw_edges_are_out_of_scope():
    # Documented limitation (D-002): a band-limited saw's reset edge cannot be told
    # from a step by a short-term predictor, so each period reports a "click".
    # Click tests must use smooth (sine-like) sources.
    clicks = mc.detect(bl_saw(110.0), SR)
    assert len(clicks) > 50
    periods = np.diff([c["time_s"] for c in clicks])
    assert np.median(periods) == pytest.approx(1 / 110.0, rel=0.05)


def bl_triangle(f, amp=0.5):
    x = np.zeros_like(T)
    k = 1
    while k * f < 0.95 * SR / 2:
        x += (-1) ** ((k - 1) // 2) / k**2 * np.sin(2 * np.pi * k * f * T)
        k += 2
    return amp * 8 / np.pi**2 * x


def lowpassed_saw(f, cutoff_hz):
    from scipy.signal import butter, lfilter

    b, a = butter(4, cutoff_hz, fs=SR)
    return lfilter(b, a, bl_saw(f))


def test_triangle_corners_are_out_of_scope():
    # Verifier P2 finding 3 (D-002): a band-limited triangle's slope corners are
    # reported, two per period at 110 Hz.
    assert len(mc.detect(bl_triangle(110.0), SR)) == 220


@pytest.mark.parametrize("f0", [110.0, 440.0])
def test_lowpassed_saw_scope_boundary(f0):
    # D-002: a saw through a 4-pole low-pass at 2 kHz or below is a valid click-test
    # source; at 3 kHz and above its edges are reported, one per period.
    assert mc.detect(lowpassed_saw(f0, 2000.0), SR) == []
    assert len(mc.detect(lowpassed_saw(f0, 3000.0), SR)) == int(f0)
