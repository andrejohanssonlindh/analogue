"""Click (discontinuity) detector for smooth test signals.

A smooth signal (sines, sums of sines, slowly varying envelopes, noise) is well
predicted from its recent past; a step, gain jump or phase reset is not. The signal
is split into overlapping blocks (8192 samples, hop 4096). In each block a linear
predictor x[n] ~ sum_{i=1..32} a_i x[n-i] + c is fitted by least squares, refitted
once without outlying rows when they are at most 2% of the block (so a click does not
bend the fit), and its prediction
error (residual) taken for the block's central half.

A sample is a click candidate when its residual exceeds all of:
  k x the block's robust residual sigma (median absolute deviation),
  an absolute floor (default -100 dBFS), and
  a relative floor (default -60 dB re the local RMS over +/-20 ms),
the last so that smooth amplitude changes (fades, envelopes) and residue far below the
programme level (masked) are not flagged.
Candidates closer than `merge_s` are one click, reported with its time and level
(peak residual in dBFS; for a step this is the step size).

Scope: click tests must use sources without steep band-limited edges or slope corners.
These are reported as clicks (measured on 1 s at 48 kHz, see D-002):
  band-limited saw or pulse: every edge (one per period);
  band-limited triangle: every slope corner (220 at 110 Hz);
  saw through a 4-pole Butterworth low-pass at 3 kHz: every edge (110 Hz and 440 Hz
  saws); at 1-2 kHz the clean saw is mostly quiet, but a real step makes the edges
  around it reportable (tens of detections for one step), so it is not valid either.
(A long-term, period-ago predictor was tried; it removed most edge detections but gave
echoes and false detections around real clicks and onsets: see DECISIONS.md D-002.)
Recommended source: a sine. Tested clean and with injected clicks, each giving exactly
one detection within 1 ms: f0 82.4-880 Hz at 44.1 and 48 kHz; steps of 1e-3 to 0.1 at
5 positions; a x1.1 gain jump at 8 phases. A saw low-passed at 300 Hz is not valid:
large steps and gain jumps at low f0 bring back edge detections (D-002).

CLI: python tools/measure_clicks.py render.wav  -> JSON list of clicks
"""

from __future__ import annotations

import argparse
import json
import math
import sys

import numpy as np

BLOCK = 8192
ORDER = 32
K_SIGMA = 10.0
FLOOR_DB = -100.0
REL_FLOOR_DB = -60.0
LOCAL_RMS_S = 0.020
MERGE_S = 0.002
MAX_OUTLIER_FRACTION = 0.02


def _block_residual(x: np.ndarray, fit_idx: np.ndarray, out_idx: np.ndarray) -> np.ndarray:
    """Fit the order-ORDER predictor on rows fit_idx; return the residual on out_idx."""

    def design(idx):
        cols = [x[idx - o] for o in range(1, ORDER + 1)]
        cols.append(np.ones(len(idx)))
        return np.stack(cols, axis=1)

    if len(fit_idx) <= 2 * ORDER or not np.any(x[fit_idx]):
        return np.zeros(len(out_idx))
    a, y = design(fit_idx), x[fit_idx]
    coef, *_ = np.linalg.lstsq(a, y, rcond=1e-10)
    r = y - a @ coef
    s = 1.4826 * np.median(np.abs(r - np.median(r)))
    keep = np.abs(r) <= max(5.0 * s, 1e-300)
    # Refit only when the outliers are a few rows (a click), not a large part of the
    # block: dropping, say, every row after a step leaves a model with the wrong DC
    # behaviour and a constant error across the block.
    if 0 < len(keep) - keep.sum() <= MAX_OUTLIER_FRACTION * len(keep):
        coef, *_ = np.linalg.lstsq(a[keep], y[keep], rcond=1e-10)
    return x[out_idx] - design(out_idx) @ coef


def residual(x) -> tuple[np.ndarray, np.ndarray]:
    """Prediction residual and per-sample robust sigma (of the residual's block)."""
    x = np.asarray(x, dtype=np.float64)
    n = len(x)
    res = np.zeros(n)
    sigma = np.zeros(n)
    hop = BLOCK // 2
    starts = list(range(0, max(n - BLOCK, 0) + 1, hop)) or [0]
    for b, lo in enumerate(starts):
        hi = min(lo + BLOCK, n)
        out_lo = 0 if b == 0 else lo + hop // 2
        out_hi = n if b == len(starts) - 1 else lo + hop + hop // 2
        first, out_first = max(lo, ORDER), max(out_lo, ORDER)
        r = np.zeros(out_hi - out_lo)
        r[out_first - out_lo :] = _block_residual(x, np.arange(first, hi), np.arange(out_first, out_hi))
        res[out_lo:out_hi] = r
        sigma[out_lo:out_hi] = 1.4826 * np.median(np.abs(r - np.median(r)))
    return res, sigma


def _local_rms(x: np.ndarray, half: int) -> np.ndarray:
    c = np.concatenate([[0.0], np.cumsum(np.asarray(x, dtype=np.float64) ** 2)])
    idx = np.arange(len(x))
    lo = np.clip(idx - half, 0, len(x))
    hi = np.clip(idx + half + 1, 0, len(x))
    return np.sqrt((c[hi] - c[lo]) / (hi - lo))


def detect(
    x,
    sr: float,
    k: float = K_SIGMA,
    floor_db: float = FLOOR_DB,
    rel_floor_db: float = REL_FLOOR_DB,
    merge_s: float = MERGE_S,
) -> list[dict]:
    """Clicks as dicts {time_s, peak_time_s, level_db, score}, in time order."""
    x = np.asarray(x, dtype=np.float64)
    res, sigma = residual(x)
    threshold = np.maximum.reduce(
        [
            k * sigma,
            np.full(len(x), 10 ** (floor_db / 20)),
            10 ** (rel_floor_db / 20) * _local_rms(x, int(LOCAL_RMS_S * sr)),
        ]
    )
    hits = np.nonzero(np.abs(res) > threshold)[0]
    clicks: list[dict] = []
    gap = max(1, int(merge_s * sr))
    group_start = prev = None
    for i in hits:
        if group_start is None or i - prev > gap:
            if group_start is not None:
                clicks.append(_report(res, sigma, group_start, prev, sr))
            group_start = i
        prev = i
    if group_start is not None:
        clicks.append(_report(res, sigma, group_start, prev, sr))
    return clicks


def _report(res: np.ndarray, sigma: np.ndarray, first: int, last: int, sr: float) -> dict:
    seg = np.abs(res[first : last + 1])
    peak = float(np.max(seg))
    s = float(sigma[first])
    return {
        "time_s": first / sr,
        # Where the largest residual of the merged group is (a group can start well
        # before its loudest sample when weak hits chain within MERGE_S of each other).
        "peak_time_s": (first + int(np.argmax(seg))) / sr,
        "level_db": 20 * math.log10(peak),
        "score": peak / s if s > 0 else math.inf,
    }


def main(argv: list[str] | None = None) -> int:
    import soundfile as sf

    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("wav")
    ap.add_argument("--channel", type=int, default=0)
    ap.add_argument("--k", type=float, default=K_SIGMA)
    ap.add_argument("--floor-db", type=float, default=FLOOR_DB)
    ap.add_argument("--rel-floor-db", type=float, default=REL_FLOOR_DB)
    args = ap.parse_args(argv)
    x, sr = sf.read(args.wav, dtype="float64", always_2d=True)
    print(json.dumps(detect(x[:, args.channel], sr, args.k, args.floor_db, args.rel_floor_db), indent=2))
    return 0


if __name__ == "__main__":
    sys.exit(main())
