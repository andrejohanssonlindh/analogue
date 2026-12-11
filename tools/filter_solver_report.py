"""P5.4 filter solver comparison: Newton-Raphson (P5.2) and linearised (P5.3) against a
reference Newton-Raphson with tight tolerance (1e-7, cap 64), over drive and resonance
sweeps, two ways (D-021):
- solver error: candidate vs the reference at the same rate (2x, 4x and 8x); the
  threshold filter.solver.error_energy_db applies to the worst of these for the chosen
  solver;
- total error: candidate at 2x / 4x vs the reference at 8x (rate effects included; input
  to P5.9).

Inputs are analytic band-limited saws (harmonics below 20 kHz) evaluated at each rate, so
every rate sees the same signal. Outputs are compared in the frequency domain over the
same 0.5 s window (after 0.1 s settling), Kaiser beta 14, bins 20 Hz-16 kHz: error energy
= sum |Y - Y_ref|^2 / sum |Y_ref|^2 in dB. No resampler is involved, so none of its
ripple enters the comparison. The warp correction EQ (linear, solver-independent) is
not applied.

Writes reports/filter-solver.json (deterministic), reports/filter-solver-speed.json
(CPU, gitignored) and reports/metrics/filter_solver.json (the chosen solver's worst
same-rate error).
"""

from __future__ import annotations

import json
import subprocess
import sys
import tempfile
from pathlib import Path

import numpy as np
from scipy.signal.windows import kaiser

ROOT = Path(__file__).resolve().parents[1]
BASE = 48000
F0S = [110.0, 440.0]
AMPS = [0.1, 0.5, 1.0, 2.0, 4.0]
KS = [0.0, 2.0, 3.5, 3.9]
FCS = [300.0, 1500.0, 6000.0]
SETTLE_S, WIN_S = 0.1, 0.5
CANDIDATES = [("nr", 2), ("nr", 4), ("lin", 2), ("lin", 4)]
SAME_RATE = [(s, r) for s in ("nr", "lin") for r in (2, 4, 8)]
CHOSEN = "nr"  # D-021


def saw(f0: float, rate: float, n: int) -> np.ndarray:
    t = np.arange(n) / rate
    x = np.zeros(n)
    k = 1
    while k * f0 < 20000.0:
        x += np.sin(2 * np.pi * k * f0 * t) / k
        k += 1
    return (2 / np.pi) * x


def spectrum(y: np.ndarray, rate: float) -> np.ndarray:
    a = int(round(SETTLE_S * rate))
    n = int(round(WIN_S * rate))
    seg = y[a:a + n] * kaiser(n, 14.0)
    spec = np.fft.rfft(seg) / n
    f = np.fft.rfftfreq(n, 1 / rate)
    return spec[(f >= 20.0) & (f <= 16000.0)]


def report() -> dict:
    n_total = SETTLE_S + WIN_S + 0.01
    results: dict[str, dict] = {f"{s}_{r}x": {} for s, r in CANDIDATES}
    same: dict[str, dict] = {f"{s}_{r}x": {} for s, r in SAME_RATE}
    with tempfile.TemporaryDirectory() as tmp:
        d = Path(tmp)
        lines = []
        for f0 in F0S:
            for os_ in (2, 4, 8):
                rate = BASE * os_
                base = saw(f0, rate, int(n_total * rate)).astype(np.float32)
                for amp in AMPS:
                    for fc in FCS:
                        for k in KS:
                            name = f"{f0:g}_{amp:g}_{fc:g}_{k:g}_{os_}x"
                            (amp * base).astype("<f4").tofile(d / f"{name}.in.f32")
                            solvers = ["ref", "nr", "lin"]
                            for s in solvers:
                                lines.append(f"{name} {rate} {fc:g} {k:g} {s}")
        (d / "cases.txt").write_text("\n".join(lines) + "\n", encoding="utf-8")
        run = subprocess.run(["cargo", "run", "-q", "--release", "-p", "dsp", "--example",
                              "filter_solver", "--", str(d)],
                             cwd=ROOT, check=True, capture_output=True, text=True)
        cpu = json.loads(run.stdout)["ns_per_sample"]
        for f0 in F0S:
            for amp in AMPS:
                for fc in FCS:
                    for k in KS:
                        key = f"{f0:g}_{amp:g}_{fc:g}_{k:g}"
                        ref = spectrum(np.fromfile(d / f"{key}_8x.ref.f32", dtype="<f4")
                                       .astype(np.float64), BASE * 8)
                        e_ref = float(np.sum(np.abs(ref) ** 2))
                        for s, os_ in CANDIDATES:
                            y = np.fromfile(d / f"{key}_{os_}x.{s}.f32", dtype="<f4")
                            sp = spectrum(y.astype(np.float64), BASE * os_)
                            err = float(np.sum(np.abs(sp - ref) ** 2))
                            results[f"{s}_{os_}x"][key] = round(
                                10 * np.log10(max(err, 1e-30) / e_ref), 2)
                        for os_ in (2, 4, 8):
                            rate = BASE * os_
                            load = lambda sv: spectrum(np.fromfile(  # noqa: E731
                                d / f"{key}_{os_}x.{sv}.f32", dtype="<f4").astype(np.float64), rate)
                            r0 = load("ref")
                            e0 = float(np.sum(np.abs(r0) ** 2))
                            for s in ("nr", "lin"):
                                err = float(np.sum(np.abs(load(s) - r0) ** 2))
                                same[f"{s}_{os_}x"][key] = round(
                                    10 * np.log10(max(err, 1e-30) / e0), 2)
    def summ(res):
        return {c: {"worst_db": max(v.values()),
                    "median_db": round(float(np.median(list(v.values()))), 2)}
                for c, v in res.items()}

    summary = {"solver_error_same_rate": summ(same), "total_error_vs_8x_ref": summ(results)}
    r = {"cases": {"f0": F0S, "amp": AMPS, "fc": FCS, "k": KS},
         "summary": summary,
         "error_energy_db": {"same_rate": same, "vs_8x_ref": results}}
    (ROOT / "reports" / "filter-solver.json").write_text(json.dumps(r, indent=2) + "\n",
                                                        encoding="utf-8", newline="\n")
    # CPU timings vary per run and machine: kept out of the committed report.
    (ROOT / "reports" / "filter-solver-speed.json").write_text(
        json.dumps({"ns_per_sample_96k": cpu}, indent=2) + "\n", encoding="utf-8", newline="\n")
    r["ns_per_sample_96k"] = cpu
    if CHOSEN:
        worst = max(summary["solver_error_same_rate"][f"{CHOSEN}_{r}x"]["worst_db"]
                    for r in (2, 4, 8))
        (ROOT / "reports" / "metrics" / "filter_solver.json").write_text(
            json.dumps({"filter.solver.error_energy_db": worst}, indent=2) + "\n",
            encoding="utf-8", newline="\n")
    return r


if __name__ == "__main__":
    r = report()
    print(json.dumps({"cpu": r["ns_per_sample_96k"], "summary": r["summary"]}, indent=1))
    sys.exit(0)
