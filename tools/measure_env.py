"""Envelope segment meter for analog-style (RC) ADSR curves.

Input is an envelope signal (an envelope CV or a VCA gain trace rendered by the engine),
plus the gate-on and gate-off times. Each segment is fitted with an RC exponential:

  attack   v = Vt + (v0 - Vt) exp(-(t - t_on)/tau_a)     v0 = level at gate-on (retrigger
                                                         continues from it), Vt = target
                                                         (may exceed full scale, as the
                                                         CEM3310 attack does)
  decay    v = S + A exp(-(t - t_d)/tau_d)                S = sustain level
  release  v = c + a exp(-(t - t_off)/tau_r)

The attack-to-decay switch (peak) is where the two fitted curves meet, which gives
the attack time to sub-sample precision. Samples near the peak, where noise could put
them on either side of the switch, belong to neither fit: the guard band is every
held sample within GUARD_SIGMA noise sigmas of the maximum (noise sigma estimated from
the sample-to-sample differences), and at least one sample each side. The intersection
is searched outward from the guard band, so noise that moves the raw maximum cannot
put the switch outside the search interval. t60 = time for the release to fall 60 dB
(tau_r * ln 1000).

Curve shape: each segment reports residual_rms (RMS of data minus the fitted RC curve)
and shape_residual (residual_rms / the segment's range). For an RC envelope
residual_rms equals the noise (noise_rms, estimated from first differences) and
shape_residual is that over the range; a decay or release of another shape (a linear
ramp) gives a shape_residual of order 1e-2 regardless of noise. A linear attack is the
RC attack's limit (target and tau going to infinity), so it fits with a small residual;
its shape shows as attack target >> peak (the RC test envelopes in
tools/tests/test_measure_env.py use targets of 1.2-1.5 x peak).

Noise: with white noise added (re full scale 1.0, peak 1.0), the worst relative time
error over the 5 test envelopes x 20 seeds is 0.02% at -100 dB, 0.18% at -80 dB, 0.58%
at -70 dB and 1.8% at -60 dB (fastest attack, 0.2 ms tau); errors scale with the noise
amplitude. Keep envelope measurements at or below -70 dB noise for 1% accuracy.

CLI: python tools/measure_env.py env.wav --gate-on 0.1 --gate-off 2.0
"""

from __future__ import annotations

import argparse
import json
import math
import sys

import numpy as np
from scipy.optimize import brentq, curve_fit

MAX_FIT_POINTS = 50_000
MIN_SEGMENT_SAMPLES = 4
GUARD_SIGMA = 6.0


def _noise_sigma(v: np.ndarray) -> float:
    """White-noise sigma from the robust spread of first differences (a smooth
    envelope's own differences are small and few are large)."""
    d = np.diff(v)
    if len(d) < 8:
        return 0.0
    return float(1.4826 * np.median(np.abs(d - np.median(d))) / math.sqrt(2))


def _shape(v_data: np.ndarray, v_fit: np.ndarray) -> dict:
    """Fit residual RMS, and the same normalised by the segment's range (shape_residual):
    near the noise floor for an RC segment, large for other shapes (linear, S-curve)."""
    rms = float(np.sqrt(np.mean((v_data - v_fit) ** 2)))
    span = float(np.ptp(v_data))
    return {"residual_rms": rms, "shape_residual": rms / span if span > 0 else 0.0}


def _find_switch(f, t_lo: float, t_hi: float, t_min: float, t_max: float) -> float | None:
    """Root of the increasing function f, searched from [t_lo, t_hi] outward to
    [t_min, t_max] by doubling the step on each side until the sign changes."""
    lo, hi = t_lo, t_hi
    step_lo = step_hi = max(t_hi - t_lo, 1e-9)
    for _ in range(200):
        f_lo, f_hi = f(lo), f(hi)
        if f_lo <= 0 <= f_hi:
            if f_lo == 0:
                return lo
            return brentq(f, lo, hi, xtol=1e-12)
        if f_lo > 0:
            if lo <= t_min:
                return None
            lo, step_lo = max(lo - step_lo, t_min), step_lo * 2
        if f_hi < 0:
            if hi >= t_max:
                return None
            hi, step_hi = min(hi + step_hi, t_max), step_hi * 2
    return None


def _subsample(t: np.ndarray, v: np.ndarray) -> tuple[np.ndarray, np.ndarray]:
    if len(t) <= MAX_FIT_POINTS:
        return t, v
    idx = np.linspace(0, len(t) - 1, MAX_FIT_POINTS).astype(int)
    return t[idx], v[idx]


def _tau_guess(t: np.ndarray, v: np.ndarray, asymptote: float) -> float:
    span = v[0] - asymptote
    if span == 0:
        return max(t[-1] - t[0], 1e-6)
    reached = np.nonzero(np.abs(v - asymptote) <= abs(span) * math.exp(-1))[0]
    if len(reached):
        return max(t[reached[0]] - t[0], 1.0 / 48_000)
    return max(t[-1] - t[0], 1e-6)


def _fit_free(t: np.ndarray, v: np.ndarray, t0: float) -> tuple[float, float, float]:
    """Fit v = c + a exp(-(t - t0)/tau); returns (c, a, tau)."""
    ts, vs = _subsample(t, v)
    # Asymptote guess: extrapolate from the last third (works whether or not it has settled).
    c0 = vs[-1]
    tau0 = _tau_guess(ts, vs, c0)
    a0 = (vs[0] - c0) * math.exp((ts[0] - t0) / tau0)

    def model(tt, c, a, tau):
        return c + a * np.exp(-(tt - t0) / tau)

    (c, a, tau), _ = curve_fit(
        model, ts, vs, p0=(c0, a0, tau0), bounds=([-np.inf, -np.inf, 1e-7], [np.inf, np.inf, np.inf]),
        xtol=1e-14, ftol=1e-14, gtol=1e-14, max_nfev=20_000,
    )
    return float(c), float(a), float(tau)


def _fit_attack(t: np.ndarray, v: np.ndarray, t_on: float, v0: float) -> tuple[float, float]:
    """Fit v = Vt + (v0 - Vt) exp(-(t - t_on)/tau) with v0 fixed; returns (Vt, tau)."""
    ts, vs = _subsample(t, v)
    vmax = float(vs.max())
    rise = max(vmax - v0, 1e-12)
    vt0 = vmax + 0.5 * rise
    tau0 = max((ts[-1] - t_on) / 2, 1e-6)

    def model(tt, vt, tau):
        return vt + (v0 - vt) * np.exp(-(tt - t_on) / tau)

    (vt, tau), _ = curve_fit(
        model, ts, vs, p0=(vt0, tau0), bounds=([vmax, 1e-7], [np.inf, np.inf]),
        xtol=1e-14, ftol=1e-14, gtol=1e-14, max_nfev=20_000,
    )
    return float(vt), float(tau)


def measure_segments(v, sr: float, gate_on_s: float, gate_off_s: float) -> dict:
    v = np.asarray(v, dtype=np.float64)
    duration = len(v) / sr
    if not (0 <= gate_on_s < gate_off_s < duration):
        raise ValueError(f"need 0 <= gate_on < gate_off < signal duration {duration:.3f} s")
    t = np.arange(len(v)) / sr
    i_on = int(math.ceil(gate_on_s * sr))
    i_off = int(math.ceil(gate_off_s * sr))
    v0 = float(v[i_on - 1]) if i_on > 0 else float(v[0])

    held = v[i_on:i_off]
    ip = i_on + int(np.argmax(held))
    thr = float(v[ip]) - GUARD_SIGMA * _noise_sigma(held)
    near = np.nonzero(held >= thr)[0] + i_on
    g_lo = min(int(near[0]), ip - 1)  # first sample of the guard band
    g_hi = max(int(near[-1]), ip + 1)  # last sample of the guard band
    attack_complete = g_hi + MIN_SEGMENT_SAMPLES < i_off

    att_end = g_lo if attack_complete else i_off
    if att_end - i_on < MIN_SEGMENT_SAMPLES:
        raise ValueError("attack segment too short to fit")
    vt, tau_a = _fit_attack(t[i_on:att_end], v[i_on:att_end], gate_on_s, v0)

    def attack_curve(tt):
        return vt + (v0 - vt) * math.exp(-(tt - gate_on_s) / tau_a)

    attack = {"start_level": v0, "target": vt, "tau_s": tau_a, "time_s": None, "peak": None}
    ta = t[i_on:att_end]
    attack.update(_shape(v[i_on:att_end], vt + (v0 - vt) * np.exp(-(ta - gate_on_s) / tau_a)))
    decay = None
    if attack_complete:
        td0 = t[g_hi + 1]
        s, a, tau_d = _fit_free(t[g_hi + 1 : i_off], v[g_hi + 1 : i_off], td0)

        def decay_curve(tt):
            # Clamp the exponent: extrapolating far back before td0 must not overflow.
            return s + a * math.exp(min(-(tt - td0) / tau_d, 700.0))

        t_switch = _find_switch(
            lambda tt: attack_curve(tt) - decay_curve(tt), t[g_lo], t[g_hi], gate_on_s, t[i_off - 1]
        )
        if t_switch is not None:
            attack["time_s"] = t_switch - gate_on_s
            attack["peak"] = attack_curve(t_switch)
        decay = {"tau_s": tau_d, "sustain": s}
        td = t[g_hi + 1 : i_off]
        decay.update(_shape(v[g_hi + 1 : i_off], s + a * np.exp(-(td - td0) / tau_d)))

    if len(v) - i_off < MIN_SEGMENT_SAMPLES:
        raise ValueError("release segment too short to fit")
    c, a_r, tau_r = _fit_free(t[i_off:], v[i_off:], gate_off_s)
    release = {
        "start_level": c + a_r,
        "floor": c,
        "tau_s": tau_r,
        "t60_s": tau_r * math.log(1000.0),
    }
    tr = t[i_off:]
    release.update(_shape(v[i_off:], c + a_r * np.exp(-(tr - gate_off_s) / tau_r)))
    return {"attack": attack, "decay": decay, "release": release, "noise_rms": _noise_sigma(v)}


def main(argv: list[str] | None = None) -> int:
    import soundfile as sf

    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("wav")
    ap.add_argument("--gate-on", type=float, required=True)
    ap.add_argument("--gate-off", type=float, required=True)
    ap.add_argument("--channel", type=int, default=0)
    args = ap.parse_args(argv)
    x, sr = sf.read(args.wav, dtype="float64", always_2d=True)
    print(json.dumps(measure_segments(x[:, args.channel], sr, args.gate_on, args.gate_off), indent=2))
    return 0


if __name__ == "__main__":
    sys.exit(main())
