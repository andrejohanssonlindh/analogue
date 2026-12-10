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
the attack time to sub-sample precision. The sample nearest the switch belongs to
neither fit. t60 = time for the release to fall 60 dB (tau_r * ln 1000).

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
    attack_complete = ip < i_off - 2

    att_end = ip if attack_complete else i_off
    if att_end - i_on < MIN_SEGMENT_SAMPLES:
        raise ValueError("attack segment too short to fit")
    vt, tau_a = _fit_attack(t[i_on:att_end], v[i_on:att_end], gate_on_s, v0)

    def attack_curve(tt):
        return vt + (v0 - vt) * math.exp(-(tt - gate_on_s) / tau_a)

    attack = {"start_level": v0, "target": vt, "tau_s": tau_a, "time_s": None, "peak": None}
    decay = None
    if attack_complete and i_off - (ip + 1) >= MIN_SEGMENT_SAMPLES:
        td0 = t[ip + 1]
        s, a, tau_d = _fit_free(t[ip + 1 : i_off], v[ip + 1 : i_off], td0)

        def decay_curve(tt):
            return s + a * math.exp(-(tt - td0) / tau_d)

        lo, hi = t[max(ip - 1, i_on)], t[ip + 1]
        t_switch = brentq(lambda tt: attack_curve(tt) - decay_curve(tt), lo, hi, xtol=1e-12)
        attack["time_s"] = t_switch - gate_on_s
        attack["peak"] = attack_curve(t_switch)
        decay = {"tau_s": tau_d, "sustain": s}

    if len(v) - i_off < MIN_SEGMENT_SAMPLES:
        raise ValueError("release segment too short to fit")
    c, a_r, tau_r = _fit_free(t[i_off:], v[i_off:], gate_off_s)
    release = {
        "start_level": c + a_r,
        "floor": c,
        "tau_s": tau_r,
        "t60_s": tau_r * math.log(1000.0),
    }
    return {"attack": attack, "decay": decay, "release": release}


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
