"""Pitch and amplitude of a (near-)sinusoidal oscillation, e.g. filter self-oscillation.

Method:
1. Coarse frequency from the peak of a Hann-windowed, zero-padded FFT (parabolic
   interpolation on log magnitude).
2. Complex demodulation at that frequency, then a Kaiser FIR low-pass (cutoff 0.25 f,
   about 16 periods long) that removes the negative-frequency image and all harmonics.
3. Frequency = coarse frequency + slope of the unwrapped demodulated phase (weighted
   least squares, weight = envelope). Repeated once at the refined frequency.

Amplitude is the fundamental's peak amplitude (2 x RMS of the demodulated envelope);
`harmonic_db` is the power of everything else relative to the fundamental.

CLI: python tools/measure_selfosc.py render.wav [--target-hz 440] [--settle-s 0.5]
"""

from __future__ import annotations

import argparse
import json
import math
import sys

import numpy as np
from scipy.signal import fftconvolve, firwin

MIN_RMS = 1e-6  # about -120 dBFS: below this there is no oscillation to measure
FILTER_PERIODS = 16
MIN_CYCLES = 20  # usable cycles after the filter's edges are discarded


def _coarse_freq(x: np.ndarray, sr: float) -> float:
    nfft = 1 << (4 * len(x) - 1).bit_length()
    mag = np.abs(np.fft.rfft(x * np.hanning(len(x)), nfft))
    df = sr / nfft
    lo = max(1, int(20.0 / df))
    k = lo + int(np.argmax(mag[lo:-1]))
    a, b, c = np.log(mag[k - 1 : k + 2] + 1e-300)
    denom = a - 2 * b + c
    offset = 0.5 * (a - c) / denom if denom != 0 else 0.0
    return (k + offset) * df


def _demod_refine(x: np.ndarray, sr: float, f: float) -> tuple[float, np.ndarray]:
    period = sr / f
    ntaps = int(FILTER_PERIODS * period) | 1
    if len(x) < ntaps + MIN_CYCLES * period:
        raise ValueError(
            f"signal too short: {len(x)} samples, need {int(ntaps + MIN_CYCLES * period)} at {f:.1f} Hz"
        )
    n = np.arange(len(x))
    z = x * np.exp(-2j * np.pi * f * n / sr)
    h = firwin(ntaps, 0.25 * f, window=("kaiser", 12.0), fs=sr)
    zf = fftconvolve(z, h, mode="valid")  # drops ntaps-1 edge samples
    t = (np.arange(len(zf)) + (ntaps - 1) / 2) / sr
    env = np.abs(zf)
    phase = np.unwrap(np.angle(zf))
    slope, _ = np.polyfit(t, phase, 1, w=env)
    return f + slope / (2 * np.pi), env


def measure(x, sr: float, target_hz: float | None = None, settle_s: float = 0.0) -> dict:
    x = np.asarray(x, dtype=np.float64)[int(settle_s * sr) :]
    x = x - x.mean()
    rms = float(np.sqrt(np.mean(x**2))) if len(x) else 0.0
    if rms < MIN_RMS:
        raise ValueError(f"no oscillation: RMS {rms:.2e} below {MIN_RMS:.0e}")
    if len(x) < 0.1 * sr:
        raise ValueError(f"signal too short: {len(x)} samples")

    f = _coarse_freq(x, sr)
    for _ in range(2):
        f, env = _demod_refine(x, sr, f)

    amplitude = 2.0 * float(np.sqrt(np.mean(env**2)))
    fund_power = amplitude**2 / 2
    rest = max(rms**2 - fund_power, fund_power * 1e-30)
    return {
        "freq_hz": f,
        "target_hz": target_hz,
        "cents": 1200.0 * math.log2(f / target_hz) if target_hz else None,
        "amplitude": amplitude,
        "rms": rms,
        "harmonic_db": 10.0 * math.log10(rest / fund_power),
    }


def main(argv: list[str] | None = None) -> int:
    import soundfile as sf

    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("wav")
    ap.add_argument("--target-hz", type=float)
    ap.add_argument("--settle-s", type=float, default=0.0)
    ap.add_argument("--channel", type=int, default=0)
    args = ap.parse_args(argv)
    x, sr = sf.read(args.wav, dtype="float64", always_2d=True)
    print(json.dumps(measure(x[:, args.channel], sr, args.target_hz, args.settle_s), indent=2))
    return 0


if __name__ == "__main__":
    sys.exit(main())
