"""Frequency response by exponential (log) sine sweep deconvolution (Farina's method).

1. Drive the system with `make_sweep(sr, level=...)` followed by silence long enough
   for the system to decay (the "tail").
2. Pass the recorded output to `response_db(y, sweep, freqs)`.

The output is convolved with the inverse sweep (time-reversed sweep with a
-6 dB/octave envelope). For a linear system this gives its impulse response at the
sweep's length; the k-th harmonic distortion products land L*ln(k) seconds earlier
(L = T / ln(f2/f1)) and are cut off by the analysis window, so a nonlinear system is
measured at the sweep level with only its linear (fundamental) part.

The sweep itself is deconvolved the same way and used as the reference, so the
inverse filter's band-edge ripple and the window cancel: the result is
H(f) = DFT(window(h_system)) / DFT(window(h_reference)).

CLI: python tools/measure_response.py --write-sweep sweep.wav [--level 0.001]
     python tools/measure_response.py response.wav --sweep-level 0.001 --freqs 20,1000,16000
"""

from __future__ import annotations

import argparse
import json
import math
import sys
from dataclasses import dataclass

import numpy as np
from scipy.signal import fftconvolve

DEFAULT_F1 = 5.0  # well below 20 Hz so the band of interest is clear of the sweep's edge
DEFAULT_DURATION_S = 5.0
FADE_IN_S = 0.02
FADE_OUT_S = 0.005


@dataclass(frozen=True)
class Sweep:
    x: np.ndarray
    sr: int
    f1: float
    f2: float
    duration_s: float
    level: float

    @property
    def rate(self) -> float:
        """L = T / ln(f2/f1): seconds per neper of frequency."""
        return self.duration_s / math.log(self.f2 / self.f1)


def make_sweep(
    sr: int,
    level: float = 0.5,
    f1: float = DEFAULT_F1,
    f2: float | None = None,
    duration_s: float = DEFAULT_DURATION_S,
) -> Sweep:
    f2 = 0.95 * sr / 2 if f2 is None else f2
    if not (0 < f1 < f2 < sr / 2):
        raise ValueError("need 0 < f1 < f2 < Nyquist")
    n = int(round(duration_s * sr))
    t = np.arange(n) / sr
    L = duration_s / math.log(f2 / f1)
    x = np.sin(2 * np.pi * f1 * L * (np.exp(t / L) - 1.0))
    fi, fo = int(FADE_IN_S * sr), int(FADE_OUT_S * sr)
    x[:fi] *= 0.5 - 0.5 * np.cos(np.pi * np.arange(fi) / fi)
    x[n - fo :] *= 0.5 + 0.5 * np.cos(np.pi * np.arange(fo) / fo)
    return Sweep(level * x, sr, f1, f2, duration_s, level)


def _inverse(sweep: Sweep) -> np.ndarray:
    t = np.arange(len(sweep.x)) / sweep.sr
    return sweep.x[::-1] * np.exp(-t / sweep.rate)


def _windowed_ir(y: np.ndarray, sweep: Sweep, inv: np.ndarray, pre: int) -> np.ndarray:
    """IR from `pre` samples before the linear peak to the end, with smooth edges.

    A hard cut through the slow band-edge ringing before the peak would leak broadband
    error far above a filter's stopband; a raised-cosine fade-in over the first half of
    the pre-window keeps that leakage negligible.
    """
    h = fftconvolve(y, inv)
    peak = len(sweep.x) - 1
    seg = h[peak - pre :].copy()
    fade = pre // 2
    seg[:fade] *= 0.5 - 0.5 * np.cos(np.pi * np.arange(fade) / fade)
    end = min(len(seg) // 100, int(0.01 * sweep.sr))
    if end > 0:
        seg[len(seg) - end :] *= 0.5 + 0.5 * np.cos(np.pi * np.arange(end) / end)
    return seg


def response_db(y, sweep: Sweep, freqs, pre_s: float | None = None) -> np.ndarray:
    """Magnitude response in dB at `freqs` (Hz) of the system that produced `y`."""
    y = np.asarray(y, dtype=np.float64)
    n = len(sweep.x)
    if len(y) < n:
        raise ValueError(f"output ({len(y)} samples) is shorter than the sweep ({n})")
    freqs = np.asarray(freqs, dtype=np.float64)
    if freqs.min() < sweep.f1 * 2 or freqs.max() > sweep.f2 / 1.2:
        raise ValueError("requested frequencies too close to the sweep's band edges")

    # Start the window before the linear IR but after the 2nd-harmonic IR (L ln 2 earlier).
    if pre_s is None:
        pre_s = min(0.5 * sweep.rate * math.log(2.0), 0.2)
    pre = int(pre_s * sweep.sr)

    inv = _inverse(sweep)
    ref_in = np.zeros(len(y))
    ref_in[:n] = sweep.x
    h_sys = _windowed_ir(y, sweep, inv, pre)
    h_ref = _windowed_ir(ref_in, sweep, inv, pre)

    nfft = 1 << (4 * len(h_sys) - 1).bit_length()
    bins = np.arange(nfft // 2 + 1) * sweep.sr / nfft
    tiny = 1e-300
    mag_sys = 20 * np.log10(np.abs(np.fft.rfft(h_sys, nfft)) + tiny)
    mag_ref = 20 * np.log10(np.abs(np.fft.rfft(h_ref, nfft)) + tiny)
    return np.interp(freqs, bins, mag_sys - mag_ref)


def main(argv: list[str] | None = None) -> int:
    import soundfile as sf

    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("wav", nargs="?", help="recorded system output (sweep + tail)")
    ap.add_argument("--sample-rate", type=int, default=48_000)
    ap.add_argument("--sweep-level", type=float, default=0.5)
    ap.add_argument("--write-sweep", help="write the excitation (plus 1 s silence) to this WAV")
    ap.add_argument("--freqs", default="20,100,1000,10000,16000")
    args = ap.parse_args(argv)

    if args.write_sweep:
        sw = make_sweep(args.sample_rate, level=args.sweep_level)
        x = np.concatenate([sw.x, np.zeros(args.sample_rate)])
        sf.write(args.write_sweep, x, args.sample_rate, subtype="FLOAT")
        return 0
    if not args.wav:
        ap.error("give a WAV to analyse or --write-sweep")
    y, sr = sf.read(args.wav, dtype="float64", always_2d=True)
    sw = make_sweep(sr, level=args.sweep_level)
    freqs = [float(f) for f in args.freqs.split(",")]
    db = response_db(y[:, 0], sw, freqs)
    print(json.dumps({f"{f:g}": round(float(v), 4) for f, v in zip(freqs, db)}, indent=2))
    return 0


if __name__ == "__main__":
    sys.exit(main())
