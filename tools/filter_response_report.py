"""P5.1 linear filter response vs the analog prototype H(s) = 1/((1 + s/wc)^4 + k).

Renders impulse responses with crates/dsp/examples/filter_response.rs and compares
magnitude over 20 Hz-16 kHz, cutoffs 100 Hz-10 kHz, k in {0, 1, 2, 3}, at the 2x and 4x
internal rates. Points where the prototype is more than FLOOR_DB below its DC gain are not
compared (they sit below the -60 dBFS excitation's own range; D-019).
Writes reports/filter-linear.json and reports/metrics/filter_linear.json
(filter.linear.max_dev_db at the 4x internal rate, D-019).
"""

from __future__ import annotations

import json
import subprocess
import sys
import tempfile
from pathlib import Path

import numpy as np

ROOT = Path(__file__).resolve().parents[1]
RATES = [96000.0, 192000.0]
FCS = [100.0, 300.0, 1000.0, 3000.0, 5000.0, 10000.0]
KS = [0.0, 1.0, 2.0, 3.0]
FLOOR_DB = -60.0
F = np.geomspace(20.0, 16000.0, 2000)


def deviation_db(ir: np.ndarray, fs: float, fc: float, k: float) -> float:
    # Zero-padded FFT (bin spacing < 0.2 Hz at 192 kHz), complex response interpolated
    # to the comparison frequencies.
    nfft = 1 << 20
    spec = np.fft.rfft(ir, n=nfft)
    bins = F * nfft / fs
    hd = np.interp(bins, np.arange(len(spec)), spec.real) + 1j * np.interp(
        bins, np.arange(len(spec)), spec.imag)
    s = 1j * F / fc
    ha = 1.0 / ((1.0 + s) ** 4 + k)
    rel = 20 * np.log10(np.abs(ha) * (1.0 + k))
    d = 20 * np.log10(np.abs(hd) / np.abs(ha))
    return float(np.max(np.abs(d[rel >= FLOOR_DB])))


def report() -> dict:
    with tempfile.TemporaryDirectory() as tmp:
        subprocess.run(["cargo", "run", "-q", "--release", "-p", "dsp", "--example",
                        "filter_response", "--", tmp], cwd=ROOT, check=True)
        out = {}
        for fs in RATES:
            key = f"{int(fs / 48000)}x"
            out[key] = {}
            for fc in FCS:
                for k in KS:
                    ir = np.fromfile(Path(tmp) / f"ir_{fs:g}_{fc:g}_{k:g}.f32",
                                     dtype="<f4").astype(np.float64)
                    out[key][f"{fc:g}:{k:g}"] = round(deviation_db(ir, fs, fc, k), 3)
            out[key + "_worst_db"] = max(out[key].values())
    r = {"floor_db": FLOOR_DB, "band_hz": [20, 16000], "max_dev_db": out}
    (ROOT / "reports" / "filter-linear.json").write_text(json.dumps(r, indent=2) + "\n",
                                                        encoding="utf-8", newline="\n")
    (ROOT / "reports" / "metrics" / "filter_linear.json").write_text(
        json.dumps({"filter.linear.max_dev_db": out["4x_worst_db"]}, indent=2) + "\n",
        encoding="utf-8", newline="\n")
    return r


if __name__ == "__main__":
    r = report()
    print(json.dumps({k: v for k, v in r["max_dev_db"].items() if k.endswith("worst_db")}))
    for key in ("2x", "4x"):
        print(key, r["max_dev_db"][key])
    sys.exit(0)
