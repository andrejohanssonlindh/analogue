"""P2.1: the alias meter fails a naive saw, passes an additive band-limited saw,
and reads a known injected alias tone at the right level."""

import sys
from pathlib import Path

import numpy as np
import pytest

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import check  # noqa: E402
import measure_alias  # noqa: E402

SR = 48_000
N = 2**17  # 2.73 s at 48 kHz


def thresholds():
    t = check.load_thresholds()
    return {
        1000: t["osc.alias.saw_pulse_f0_le_1k_db"]["max"],
        4000: t["osc.alias.saw_pulse_f0_le_4k_db"]["max"],
        8000: t["osc.alias.saw_pulse_f0_le_8k_db"]["max"],
    }


def threshold_for(f0):
    return next(v for k, v in sorted(thresholds().items()) if f0 <= k)


def naive_saw(f0, n=N, sr=SR):
    phase = (np.arange(n) * f0 / sr) % 1.0
    return 2.0 * phase - 1.0


def additive_saw(f0, n=N, sr=SR):
    t = np.arange(n) / sr
    x = np.zeros(n)
    k = 1
    while k * f0 < sr / 2:
        x += ((-1) ** (k + 1)) * np.sin(2 * np.pi * k * f0 * t) / k
        k += 1
    return (2 / np.pi) * x


# PLAN §5 P4 report frequencies (f0 <= 8 kHz).
F0S = [110.0, 440.0, 1760.0, 3520.0, 7040.0]


@pytest.mark.parametrize("f0", F0S)
def test_naive_saw_fails_threshold(f0):
    db = measure_alias.alias_db(naive_saw(f0), SR, f0)
    assert db > threshold_for(f0), f"naive saw at {f0} Hz measured {db:.1f} dB"


@pytest.mark.parametrize("f0", F0S)
def test_additive_saw_passes_threshold(f0):
    db = measure_alias.alias_db(additive_saw(f0), SR, f0)
    assert db <= threshold_for(f0), f"additive saw at {f0} Hz measured {db:.1f} dB"
    assert db < -120, "measurement floor should be far below the thresholds"


@pytest.mark.parametrize("level_db", [-40.0, -80.0, -100.0])
def test_injected_tone_reads_its_level(level_db):
    f0 = 440.0
    x = additive_saw(f0)
    fund_amp = 2 / np.pi
    alias_freq = 5_123.4  # between harmonics 11 (4840) and 12 (5280)
    x = x + fund_amp * 10 ** (level_db / 20) * np.sin(2 * np.pi * alias_freq * np.arange(N) / SR)
    db = measure_alias.alias_db(x, SR, f0)
    assert db == pytest.approx(level_db, abs=0.2)


def test_tone_outside_band_is_ignored():
    f0 = 440.0
    x = additive_saw(f0) + 0.01 * np.sin(2 * np.pi * 18_000.0 * np.arange(N) / SR)
    assert measure_alias.alias_db(x, SR, f0) < -120


def test_naive_saw_level_is_plausible():
    # Order-of-magnitude sanity: a naive saw at 1760 Hz aliases far above -60 dB.
    assert measure_alias.alias_db(naive_saw(1760.0), SR, 1760.0) > -60


def test_integer_period_is_rejected():
    # 48000 / 1000 = 48 samples exactly: aliases land on harmonics and are invisible.
    with pytest.raises(ValueError, match="alias"):
        measure_alias.alias_db(naive_saw(1000.0), SR, 1000.0)


def test_short_signal_is_rejected():
    with pytest.raises(ValueError, match="short"):
        measure_alias.alias_db(np.zeros(1000), SR, 440.0)


def test_silence_is_rejected():
    with pytest.raises(ValueError, match="fundamental"):
        measure_alias.alias_db(np.zeros(N), SR, 440.0)
