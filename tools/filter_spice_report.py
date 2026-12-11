"""P5.8a: the D-027 cross-check with a real SPICE transient.

The continuous-time ladder model of filter_ct_report.py (D-020, D-023) as a behavioural
ngspice netlist: four integrator nodes (C = 1 uF to ground) charged by B-source
currents 1e-6 * 2 pi fc S t / (1 + a t), t = tanh((in_i - y_i) / S), with the feedback
in_1 = x - k F tanh(y_4 / F). The input is the same analytic band-limited 880 Hz saw,
written as a sum of sines in a B voltage source. The transient uses the trapezoidal rule
with tight tolerances and a step cap of a quarter of the 4x sample period, and the
result is linearised to 192 kHz.

Two comparisons per case (drive 0.5 / 4, cutoff 500 / 6000 Hz, RESONANCE 0 / 7), with
error energy over 20 Hz-16 kHz on the filter_ct_report window:
- ngspice vs the DOP853 integration (rtol 1e-10): checks that the reference is a
  faithful solution of the equations, with an independent integrator;
- the Newton filter at 4x vs ngspice: should repeat D-027's numbers.

ngspice: .tools/ngspice/Spice64/bin/ngspice_con.exe (ngspice 47, gitignored), or
NGSPICE env var. Writes reports/filter-spice.json; tests/python/test_p5_spice.py checks
the committed report (it does not need ngspice).
"""

from __future__ import annotations

import json
import os
import subprocess
import sys
import tempfile
from pathlib import Path

import numpy as np

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "tools"))
import filter_ct_report as ct  # noqa: E402

NGSPICE = Path(os.environ.get(
    "NGSPICE", ROOT / ".tools" / "ngspice" / "Spice64" / "bin" / "ngspice_con.exe"))
RATE = ct.RATES["4x"]
C_F = 1e-6


def ngspice_version() -> str:
    out = subprocess.run([str(NGSPICE), "-v"], capture_output=True, text=True, check=True)
    line = next(l for l in out.stdout.splitlines() if "ngspice-" in l)
    return line.strip("* ").strip()


def netlist(drive: float, fc: float, k: float, out: Path) -> str:
    saw = " + ".join(f"sin({2 * np.pi * ct.F0 * h:.12g}*time)/{h}" for h in ct.HARM)
    gain = C_F * 2 * np.pi * fc * ct.S

    def cur(inp: str, y: str) -> str:
        t = f"tanh(({inp} - v({y}))/{ct.S!r})"
        return f"{gain!r}*{t}/(1 + {ct.A!r}*{t})"

    in1 = f"(v(x) - {k!r}*{ct.F!r}*tanh(v(y4)/{ct.F!r}))"
    tstop = ct.SETTLE_S + ct.WIN_S
    step = 1.0 / RATE
    lines = [
        "* P5.8a behavioural ladder (filter_spice_report.py)",
        f"Bx x 0 V = {drive!r}*{2 / np.pi!r}*({saw})",
    ]
    for i, inp in enumerate([in1, "v(y1)", "v(y2)", "v(y3)"], start=1):
        lines += [f"C{i} y{i} 0 {C_F!r}", f"B{i} 0 y{i} I = {cur(inp, f'y{i}')}"]
    lines += [
        ".ic v(y1)=0 v(y2)=0 v(y3)=0 v(y4)=0",
        ".options reltol=1e-7 abstol=1e-15 vntol=1e-12 method=trap",
        f".tran {step!r} {tstop!r} 0 {step / 4!r} uic",
        ".control",
        "set wr_singlescale",
        "run",
        "linearize v(y4)",
        f"wrdata {out.as_posix()} v(y4)",
        "quit",
        ".endc",
        ".end",
    ]
    return "\n".join(lines) + "\n"


def spice_response(drive: float, fc: float, k: float, d: Path) -> np.ndarray:
    name = f"d{drive:g}_fc{fc:g}_k{k:.4f}"
    out = d / f"{name}.txt"
    cir = d / f"{name}.cir"
    cir.write_text(netlist(drive, fc, k, out), encoding="utf-8")
    r = subprocess.run([str(NGSPICE), "-b", str(cir)], capture_output=True, text=True)
    if r.returncode != 0 or not out.exists():
        raise RuntimeError(f"ngspice failed on {name}:\n{r.stdout[-2000:]}\n{r.stderr[-2000:]}")
    data = np.loadtxt(out)
    t, y = data[:, 0], data[:, 1]
    n = int(round((ct.SETTLE_S + ct.WIN_S) * RATE)) + 1
    grid = np.arange(n) / RATE
    assert abs(t[0]) < 1e-12 and t[-1] >= grid[-1] - 1e-9, (t[0], t[-1])
    return np.interp(grid, t, y)


def nr_response(cases: list[tuple[float, float, float]], d: Path) -> dict:
    n = int(round((ct.SETTLE_S + ct.WIN_S) * RATE)) + 1
    x = ct.saw(np.arange(n) / RATE)
    lines = []
    for drive, fc, k in cases:
        name = f"d{drive:g}_fc{fc:g}_k{k:.4f}"
        (drive * x).astype("<f4").tofile(d / f"{name}.in.f32")
        lines.append(f"{name} {RATE} {fc:g} {k:.7f} nr")
    (d / "cases.txt").write_text("\n".join(lines) + "\n", encoding="utf-8")
    subprocess.run(["cargo", "run", "-q", "--release", "-p", "dsp", "--example",
                    "filter_solver", "--", str(d)], cwd=ROOT, check=True,
                   capture_output=True, text=True)
    return {c: np.fromfile(d / f"d{c[0]:g}_fc{c[1]:g}_k{c[2]:.4f}.nr.f32",
                           dtype="<f4").astype(np.float64) for c in cases}


def err_db(y: np.ndarray, ref: np.ndarray) -> float:
    a, b = ct.spectrum(y, RATE), ct.spectrum(ref, RATE)
    e = np.sum(np.abs(a - b) ** 2) / np.sum(np.abs(b) ** 2)
    return round(float(10 * np.log10(max(e, 1e-30))), 2)


def report() -> dict:
    cases = [(drive, fc, ct.K_OSC * knob / ct.KNOB_OSC)
             for drive in ct.DRIVES for fc in ct.FCS for knob in ct.KNOBS]
    knob_of = {c: knob for c, knob in zip(cases, [kn for _ in ct.DRIVES for _ in ct.FCS
                                                  for kn in ct.KNOBS])}
    spice_vs_ct, nr_vs_spice, nr_vs_ct = {}, {}, {}
    with tempfile.TemporaryDirectory() as tmp:
        d = Path(tmp)
        nr = nr_response(cases, d)
        for c in cases:
            drive, fc, k = c
            key = f"d{drive:g}_fc{fc:g}_r{knob_of[c]:g}"
            y_sp = spice_response(drive, fc, k, d)
            y_ct = ct.ct_response(drive, fc, k, RATE)
            spice_vs_ct[key] = err_db(y_sp, y_ct)
            nr_vs_spice[key] = err_db(nr[c], y_sp)
            nr_vs_ct[key] = err_db(nr[c], y_ct)
    summ = lambda v: {"worst_db": max(v.values()), "median_db": float(np.median(list(v.values())))}
    out = {
        "ngspice": ngspice_version(),
        "model": {"S": ct.S, "a": ct.A, "F": ct.F},
        "summary": {"spice_vs_ct": summ(spice_vs_ct), "nr4x_vs_spice": summ(nr_vs_spice),
                    "nr4x_vs_ct": summ(nr_vs_ct)},
        "error_energy_db": {"spice_vs_ct": spice_vs_ct, "nr4x_vs_spice": nr_vs_spice,
                            "nr4x_vs_ct": nr_vs_ct},
    }
    (ROOT / "reports" / "filter-spice.json").write_text(json.dumps(out, indent=2) + "\n",
                                                       encoding="utf-8", newline="\n")
    return out


if __name__ == "__main__":
    r = report()
    print(json.dumps(r["summary"], indent=1))
    for kind, v in r["error_energy_db"].items():
        print(kind, v)
