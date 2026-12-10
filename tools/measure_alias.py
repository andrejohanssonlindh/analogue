"""Alias meter for periodic signals with a known fundamental f0.

Metric (PLAN §5 P2, §6): total power in 20 Hz-16 kHz that lies outside +/-guard of
every harmonic k*f0 (k*f0 < Nyquist), relative to the power of the fundamental, in dB.

Method: the last N samples (N = 2^17 by default, a power of two) are windowed with a
Kaiser window (beta = 20, sidelobes far below -150 dB) and transformed. Powers are
summed per bin, so the fundamental and an alias tone are measured the same way and
their ratio does not depend on the window. Guard = 1.5 x the window's main-lobe
half-width.

Limitation: when sr/f0 = p/q exactly, aliases fall on a grid of f0/q Hz; with q = 1
(integer period in samples) every alias lands on a harmonic and cannot be seen, so
such f0 is rejected. Choose test frequencies that do not divide the sample rate.

CLI: python tools/measure_alias.py render.wav --f0 440 [--metric-key osc.alias.x]
prints a JSON result; with --metric-key, the output is a metric file fragment.
"""

from __future__ import annotations

import argparse
import json
import math
import sys
from fractions import Fraction

import numpy as np
from scipy.signal.windows import kaiser

KAISER_BETA = 20.0
BAND_HZ = (20.0, 16_000.0)
DEFAULT_N = 2**17
MIN_N = 2**15


def _fft_len(n_available: int, n: int | None) -> int:
    if n is not None:
        if n > n_available:
            raise ValueError(f"signal too short: {n_available} samples < requested {n}")
        return n
    if n_available >= DEFAULT_N:
        return DEFAULT_N
    if n_available < MIN_N:
        raise ValueError(f"signal too short: {n_available} samples, need at least {MIN_N}")
    return 1 << (n_available.bit_length() - 1)


def guard_bins() -> int:
    main_lobe_half_width = math.sqrt(1.0 + (KAISER_BETA / math.pi) ** 2)  # in bins
    return math.ceil(1.5 * main_lobe_half_width)


def measure(x, sr: float, f0: float, n: int | None = None) -> dict:
    x = np.asarray(x, dtype=np.float64)
    if x.ndim != 1:
        raise ValueError("expected a mono signal")
    if not (0 < f0 < sr / 2):
        raise ValueError(f"f0 {f0} outside (0, Nyquist)")
    ratio = Fraction(sr).limit_denominator(10**6) / Fraction(f0).limit_denominator(10**6)
    if ratio.denominator == 1:
        raise ValueError(
            f"sr/f0 = {ratio.numerator} exactly: every alias lands on a harmonic and is "
            "invisible to this meter; choose an f0 that does not divide the sample rate"
        )

    n = _fft_len(len(x), n)
    seg = x[-n:]
    spec = np.fft.rfft(seg * kaiser(n, KAISER_BETA))
    power = np.abs(spec) ** 2
    df = sr / n
    freqs = np.arange(len(power)) * df
    g = guard_bins()

    near_harmonic = np.zeros(len(power), dtype=bool)
    k = 1
    while k * f0 < sr / 2:
        centre = int(round(k * f0 / df))
        near_harmonic[max(0, centre - g) : centre + g + 1] = True
        k += 1

    c0 = int(round(f0 / df))
    fundamental = float(power[max(0, c0 - g) : c0 + g + 1].sum())
    if fundamental <= 0.0:
        raise ValueError("no energy at the fundamental")

    in_band = (freqs >= BAND_HZ[0]) & (freqs <= BAND_HZ[1])
    alias = float(power[in_band & ~near_harmonic].sum())
    tiny = fundamental * 1e-30  # floor so a perfect signal gives -300 dB, not -inf
    return {
        "alias_db": 10.0 * math.log10(max(alias, tiny) / fundamental),
        "f0": f0,
        "sample_rate": sr,
        "n": n,
        "guard_hz": g * df,
        "band_hz": list(BAND_HZ),
    }


def alias_db(x, sr: float, f0: float, n: int | None = None) -> float:
    return measure(x, sr, f0, n)["alias_db"]


def main(argv: list[str] | None = None) -> int:
    import soundfile as sf

    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("wav")
    ap.add_argument("--f0", type=float, required=True)
    ap.add_argument("--channel", type=int, default=0)
    ap.add_argument("--metric-key", help="emit {key: alias_db} instead of the full result")
    args = ap.parse_args(argv)

    x, sr = sf.read(args.wav, dtype="float64", always_2d=True)
    result = measure(x[:, args.channel], sr, args.f0)
    out = {args.metric_key: result["alias_db"]} if args.metric_key else result
    print(json.dumps(out, indent=2))
    return 0


if __name__ == "__main__":
    sys.exit(main())
