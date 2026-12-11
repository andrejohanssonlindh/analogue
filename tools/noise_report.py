"""P7.2 noise spectra vs the schematic filters (SD430 audio noise, SD354 wheel-mod noise).

Runs crates/dsp/examples/noise_spectrum (60 s per source, 48 kHz), takes a Welch PSD
(Hann, 65536 points) and averages it in third-octave bands from 2 Hz to 20 kHz. Each
band is compared with the exact response of the one-pole the model implements (the
bilinear transform of the RC filter, corner prewarped), scaled to unit-RMS white input:
error = measured − expected, dB. Writes reports/noise-spectrum.json (no metric; the
test is tests/python/test_p7_noise.py).

Usage: .venv/Scripts/python tools/noise_report.py
"""

from __future__ import annotations

import json
import math
import subprocess
import sys
import tempfile
from pathlib import Path

import numpy as np
from scipy import signal

ROOT = Path(__file__).resolve().parent.parent
FS = 48_000
AUDIO_HP_HZ = 1 / (2 * math.pi * 210e3 * 0.1e-6)
WHEEL_LP_HZ = 1 / (2 * math.pi * 100e3 * 0.01e-6)
WHEEL_GAIN = 100 / 47


def one_pole(fc: float, f: np.ndarray, kind: str) -> np.ndarray:
    """|H|^2 of the TPT one-pole (bilinear, prewarped) at frequencies f."""
    g = math.tan(math.pi * fc / FS)
    b_lp = [g, g]
    a = [1 + g, g - 1]
    b = b_lp if kind == "lp" else [1, -1]
    _, h = signal.freqz(b, a, worN=f, fs=FS)
    return np.abs(h) ** 2


def bands() -> list[float]:
    out, c = [], 2.0
    while c <= 20_000:
        out.append(c)
        c *= 2 ** (1 / 3)
    return out


def analyse(y: np.ndarray, expected) -> dict:
    f, p = signal.welch(y.astype(np.float64), FS, window="hann", nperseg=65536)
    # White unit-RMS input has one-sided PSD 2/FS.
    rows = []
    for c in bands():
        lo, hi = c * 2 ** (-1 / 6), c * 2 ** (1 / 6)
        m = (f >= lo) & (f < hi)
        if m.sum() == 0:
            continue
        meas = 10 * np.log10(p[m].mean())
        exp = 10 * np.log10((2 / FS * expected(f[m])).mean())
        rows.append({"centre_hz": round(c, 2), "bins": int(m.sum()), "measured_db": round(float(meas), 3),
                     "expected_db": round(float(exp), 3), "error_db": round(float(meas - exp), 3)})
    return {"rows": rows, "mean": float(np.mean(y)), "rms": float(np.sqrt(np.mean(y.astype(np.float64) ** 2)))}


def report() -> dict:
    with tempfile.TemporaryDirectory() as tmp:
        subprocess.run(["cargo", "run", "-q", "--release", "-p", "dsp", "--example", "noise_spectrum", "--", tmp],
                       cwd=ROOT, check=True)
        audio = np.fromfile(Path(tmp) / "audio.f32", "<f4")
        wheel = np.fromfile(Path(tmp) / "wheel.f32", "<f4")
    return {
        "task": "P7.2",
        "audio": {"hp_hz": round(AUDIO_HP_HZ, 3), **analyse(audio, lambda f: one_pole(AUDIO_HP_HZ, f, "hp"))},
        "wheel": {"lp_hz": round(WHEEL_LP_HZ, 2),
                  **analyse(wheel, lambda f: WHEEL_GAIN ** 2 * one_pole(WHEEL_LP_HZ, f, "lp"))},
    }


def main() -> int:
    r = report()
    (ROOT / "reports" / "noise-spectrum.json").write_text(json.dumps(r, indent=2) + "\n", encoding="utf-8",
                                                          newline="\n")
    for k in ("audio", "wheel"):
        e = [x["error_db"] for x in r[k]["rows"]]
        print(k, "worst band error %.2f dB" % max(abs(v) for v in e), "mean %.4f rms %.3f" % (r[k]["mean"], r[k]["rms"]))
    return 0


if __name__ == "__main__":
    sys.exit(main())
