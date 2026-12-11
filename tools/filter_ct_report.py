"""P5.8 large-signal cross-check of the nonlinear ladder against its continuous-time
model, in place of an ngspice behavioural netlist (ngspice is not installed; D-027).

The continuous model is the one NlLadder4 discretises (D-020, D-023):
    in_1 = x - k F tanh(y_4 / F),  in_i = y_(i-1)
    dy_i/dt = 2 pi fc S t / (1 + a t),  t = tanh((in_i - y_i) / S)
with S, a, F read from crates/dsp/src/filter.rs. It is integrated with scipy's DOP853 at
rtol 1e-10 (what a SPICE transient of a behavioural netlist would compute, without its
timestep control error). Input: an analytic band-limited saw (harmonics < 20 kHz).
The filter (Newton-Raphson, P5.4 example) runs at 2x and 4x on the same saw sampled
exactly. Error energy = sum |Y - Y_ct|^2 / sum |Y_ct|^2 over 20 Hz-16 kHz, Kaiser 14,
0.12 s window after 0.08 s settling, compared at each rate's own samples.

Sweeps: drive 0.5 / 4 x nominal, cutoff 500 / 6000 Hz, RESONANCE 0 / 7
(below self-oscillation, k = 4 knob / 8). Writes reports/filter-ct.json (no metric:
tests/python/test_p5_ct.py checks the drive and rate relations; P5.9 uses the numbers).
"""

from __future__ import annotations

import json
import re
import subprocess
import tempfile
from pathlib import Path

import numpy as np
from scipy.integrate import solve_ivp
from scipy.signal.windows import kaiser

ROOT = Path(__file__).resolve().parents[1]
SRC = (ROOT / "crates" / "dsp" / "src" / "filter.rs").read_text(encoding="utf-8")
F0 = 880.0
DRIVES = [0.5, 4.0]
FCS = [500.0, 6000.0]
KNOBS = [0.0, 7.0]
SETTLE_S, WIN_S = 0.08, 0.12
RATES = {"2x": 96000, "4x": 192000}


def const(name: str) -> float:
    m = re.search(rf"pub const {name}: f32 = (-?[0-9.]+)(?: / ([0-9.]+))?;", SRC)
    assert m, name
    return float(m.group(1)) / (float(m.group(2)) if m.group(2) else 1.0)


S, A, F = const("STAGE_SAT"), const("STAGE_ASYM"), const("FB_SAT")
K_OSC, KNOB_OSC = const("K_SELF_OSC"), const("RES_KNOB_SELF_OSC")
HARM = np.arange(1, int(20000 / F0) + 1)


def saw(t):
    return (2 / np.pi) * np.sum(np.sin(2 * np.pi * F0 * np.multiply.outer(t, HARM)) / HARM, axis=-1)


def ct_response(drive: float, fc: float, k: float, rate: int) -> np.ndarray:
    """Output sampled at `rate` (RATES["4x"]; the 2x samples are every other one)."""
    wc = 2 * np.pi * fc

    def rhs(t, y):
        x = drive * saw(t)
        inp = np.array([x - k * F * np.tanh(y[3] / F), y[0], y[1], y[2]])
        tt = np.tanh((inp - y) / S)
        return wc * S * tt / (1 + A * tt)

    n = int(round((SETTLE_S + WIN_S) * rate)) + 1
    t = np.arange(n) / rate
    sol = solve_ivp(rhs, (0, t[-1]), np.zeros(4), method="DOP853", t_eval=t,
                    rtol=1e-10, atol=1e-12, max_step=0.25 / fc)
    assert sol.success, sol.message
    return sol.y[3]


def spectrum(y: np.ndarray, rate: int) -> np.ndarray:
    a, n = int(round(SETTLE_S * rate)), int(round(WIN_S * rate))
    sp = np.fft.rfft(y[a:a + n] * kaiser(n, 14.0)) / n
    f = np.fft.rfftfreq(n, 1 / rate)
    return sp[(f >= 20) & (f <= 16000)]


def report() -> dict:
    res: dict[str, dict] = {r: {} for r in RATES}
    with tempfile.TemporaryDirectory() as tmp:
        d = Path(tmp)
        lines, refs = [], {}
        for rname, rate in RATES.items():
            n = int(round((SETTLE_S + WIN_S) * rate)) + 1
            x = saw(np.arange(n) / rate)
            assert RATES["4x"] % rate == 0
            for drive in DRIVES:
                for fc in FCS:
                    for knob in KNOBS:
                        k = K_OSC * knob / KNOB_OSC
                        name = f"d{drive:g}_fc{fc:g}_r{knob:g}_{rname}"
                        (drive * x).astype("<f4").tofile(d / f"{name}.in.f32")
                        lines.append(f"{name} {rate} {fc:g} {k:.7f} nr")
                        refs[name] = (drive, fc, k, rate)
        (d / "cases.txt").write_text("\n".join(lines) + "\n", encoding="utf-8")
        subprocess.run(["cargo", "run", "-q", "--release", "-p", "dsp", "--example",
                        "filter_solver", "--", str(d)], cwd=ROOT, check=True,
                       capture_output=True, text=True)
        hi = RATES["4x"]
        cache: dict[tuple, np.ndarray] = {}
        for name, (drive, fc, k, rate) in refs.items():
            key = (drive, fc, k)
            if key not in cache:
                cache[key] = ct_response(drive, fc, k, hi)
            y_ct = cache[key][:: hi // rate]
            ref = spectrum(y_ct, rate)
            y = np.fromfile(d / f"{name}.nr.f32", dtype="<f4").astype(np.float64)
            err = np.sum(np.abs(spectrum(y, rate) - ref) ** 2) / np.sum(np.abs(ref) ** 2)
            rname = name.rsplit("_", 1)[1]
            res[rname][name.rsplit("_", 1)[0]] = round(float(10 * np.log10(max(err, 1e-30))), 2)
    summary = {r: {"worst_db": max(v.values()), "median_db": float(np.median(list(v.values()))),
                   "worst_case": max(v, key=v.get)} for r, v in res.items()}
    out = {"model": {"S": S, "a": A, "F": F}, "summary": summary, "error_energy_db": res}
    (ROOT / "reports" / "filter-ct.json").write_text(json.dumps(out, indent=2) + "\n",
                                                    encoding="utf-8", newline="\n")
    return out


if __name__ == "__main__":
    r = report()
    print(json.dumps(r["summary"], indent=1))
    for rate, v in r["error_energy_db"].items():
        print(rate, v)
