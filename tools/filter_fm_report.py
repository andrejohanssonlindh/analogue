"""P5.6 audio-rate cutoff FM: alias and stability of the nonlinear ladder with the filter
CV modulated per sample by a sine through the poly-mod path (crates/dsp/examples/
filter_fm.rs). Modulator about 190 / 770 / 1920 Hz (f0 <= 2 kHz, as the osc.sync_polymod
bound), depth 1, 3, 5.46 (poly-mod amount 5) and 10.93 octaves (amount 10), RESONANCE
0 / 3.6 / 6.4 / 7.6 (0, 45, 80, 95 % of the nominal self-oscillation knob 8, P5.12a;
self-oscillation itself is excluded: its own pitch is not on the input grid), centre
cutoff 1 kHz, saw input. The bound applies at every depth since the cutoff knee (P5.6a,
D-025); the depth <= 50 % summary (the D-024 scope) is kept for comparison.

Alias = power on odd multiples of g/2 (components folded once around fs/2) relative to the
power on multiples of g (correct components), both within 20 Hz-20 kHz. The output is
exactly periodic (2001 samples), so a rectangular DFT over whole periods separates them
with no leakage. Folding around 2fs lands on the grid and is not counted. Writes
reports/filter-fm.json and reports/metrics/filter_fm.json (filter.fm.alias_db: worst in
at any depth, at 4x).
"""

from __future__ import annotations

import json
import subprocess
import tempfile
from pathlib import Path

import numpy as np

ROOT = Path(__file__).resolve().parents[1]
PERIOD = 2001
RATES = {"4x": 192000, "2x": 96000}


def analyse(y: np.ndarray, rate: float) -> float:
    m = len(y) // PERIOD
    spec = np.abs(np.fft.rfft(y[: m * PERIOD].astype(np.float64))) ** 2
    f = np.arange(len(spec)) * rate / (m * PERIOD)
    idx = np.arange(len(spec))
    band = (f >= 20.0) & (f <= 20000.0)
    on = band & (idx % (2 * m) == 0)
    alias = band & (idx % (2 * m) == m)
    return float(10 * np.log10(max(spec[alias].sum(), 1e-30) / spec[on].sum()))


def report() -> dict:
    out = {}
    for name, rate in RATES.items():
        with tempfile.TemporaryDirectory() as tmp:
            run = subprocess.run(["cargo", "run", "-q", "--release", "-p", "dsp", "--example",
                                  "filter_fm", "--", tmp, str(rate)],
                                 cwd=ROOT, check=True, capture_output=True, text=True)
            cases = json.loads(run.stdout)
            for case, c in cases.items():
                y = np.fromfile(Path(tmp) / f"{case}.f32", dtype="<f4")
                c["alias_db"] = round(analyse(y, rate), 2)
        out[name] = cases
    full = max(c["depth_oct"] for c in out["4x"].values())

    def summ(cases: dict, scope: bool) -> dict:
        sel = [c for c in cases.values() if not scope or c["depth_oct"] <= 0.5 * full + 1e-3]
        return {"worst_alias_db": max(c["alias_db"] for c in sel),
                "finite_and_bounded": all(c["finite"] and c["peak"] < 10 for c in sel),
                "worst_iters": max(c["worst_iters"] for c in sel),
                "cap_hit": any(c["worst_iters"] >= c["cap"] for c in sel)}

    summary = {n: {"in_scope": summ(cases, True), "all_depths": summ(cases, False)}
               for n, cases in out.items()}
    r = {"summary": summary, "cases": out}
    (ROOT / "reports" / "filter-fm.json").write_text(json.dumps(r, indent=2) + "\n",
                                                    encoding="utf-8", newline="\n")
    (ROOT / "reports" / "metrics" / "filter_fm.json").write_text(
        json.dumps({"filter.fm.alias_db": summary["4x"]["all_depths"]["worst_alias_db"]},
                   indent=2) + "\n",
        encoding="utf-8", newline="\n")
    return r


if __name__ == "__main__":
    r = report()
    print(json.dumps(r["summary"], indent=1))
    for n, cases in r["cases"].items():
        for k, c in sorted(cases.items(), key=lambda kv: -kv[1]["alias_db"])[:5]:
            print(n, k, c["alias_db"], c["peak"], c["worst_iters"])
