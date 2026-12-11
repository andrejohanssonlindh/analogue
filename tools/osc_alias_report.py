"""Oscillator alias report for one band-limiting method (P4.3-P4.6).

Renders every wave (saw, pulse 50 %, pulse 10 %, triangle) at f0 = 110, 440, 1760, 3520
and 7040 Hz with crates/dsp/examples/osc_alias.rs, measures alias power with
tools/measure_alias.py, and writes
  reports/osc-alias-<method>.json   alias dB per wave and f0, worst saw/pulse value per
                                    threshold band (osc.alias.*), pass flags, and the saw
                                    harmonic error at ~10 kHz and ~16 kHz for f0 = 440 Hz
  reports/osc-speed-<method>.json   ns per sample (untracked; varies per run)

python tools/osc_alias_report.py <method> [<method> ...]
"""

from __future__ import annotations

import json
import math
import subprocess
import sys
import tempfile
import tomllib
from pathlib import Path

import numpy as np
import soundfile as sf
from scipy.signal.windows import kaiser

sys.path.insert(0, str(Path(__file__).resolve().parent))
import measure_alias  # noqa: E402

ROOT = Path(__file__).resolve().parents[1]
F0S = [110.0, 440.0, 1760.0, 3520.0, 7040.0]
WAVES = ["saw", "pulse50", "pulse10", "tri"]
BANDS = [  # threshold key, f0 values it covers
    ("saw_pulse_f0_le_1k_db", [110.0, 440.0]),
    ("saw_pulse_f0_le_4k_db", [1760.0, 3520.0]),
    ("saw_pulse_f0_le_8k_db", [7040.0]),
]


def harmonic_error_db(x: np.ndarray, sr: float, f0: float, freqs_hz: list[float]) -> dict:
    """Level of the saw harmonic nearest each frequency relative to the ideal 1/k law,
    normalised at the fundamental, in dB."""
    n = measure_alias.DEFAULT_N
    seg = x[-n:]
    power = np.abs(np.fft.rfft(seg * kaiser(n, measure_alias.KAISER_BETA))) ** 2
    df = sr / n
    g = measure_alias.guard_bins()

    def level(f):
        c = int(round(f / df))
        return float(power[c - g: c + g + 1].sum())

    fund = level(f0)
    out = {}
    for target in freqs_hz:
        k = max(1, round(target / f0))
        ratio = level(k * f0) / fund
        out[f"{k * f0:.0f}"] = 10 * math.log10(ratio) + 20 * math.log10(k)
    return out


def report(method: str) -> dict:
    thresholds = tomllib.loads((ROOT / "tests" / "thresholds.toml").read_text(encoding="utf-8"))
    with tempfile.TemporaryDirectory() as tmp:
        run = subprocess.run(
            ["cargo", "run", "-q", "--release", "-p", "dsp", "--example", "osc_alias", "--",
             method, tmp],
            cwd=ROOT, check=True, capture_output=True, text=True,
        )
        meta = json.loads(run.stdout)
        alias = {}
        droop = {}
        for wave in WAVES:
            alias[wave] = {}
            for f0 in F0S:
                x, sr = sf.read(Path(tmp) / f"{wave}_{f0:g}.wav", dtype="float64")
                alias[wave][f"{f0:g}"] = round(measure_alias.alias_db(x, sr, f0), 2)
                if wave == "saw" and f0 == 440.0:
                    droop = {k: round(v, 3) for k, v in
                             harmonic_error_db(x, sr, f0, [10_000.0, 16_000.0]).items()}
    bands = {}
    for key, f0s in BANDS:
        worst = max(alias[w][f"{f:g}"] for w in ("saw", "pulse50", "pulse10") for f in f0s)
        limit = thresholds["osc"]["alias"][key]["max"]
        bands[f"osc.alias.{key}"] = {"worst_db": worst, "max_db": limit, "pass": worst <= limit}
    result = {
        "method": method,
        "latency_samples": meta["latency"],
        "alias_db": alias,
        "thresholds": bands,
        "all_pass": all(b["pass"] for b in bands.values()),
        "saw_440_harmonic_error_db": droop,
    }
    (ROOT / "reports" / f"osc-alias-{method}.json").write_text(
        json.dumps(result, indent=2) + "\n", encoding="utf-8", newline="\n")
    (ROOT / "reports" / f"osc-speed-{method}.json").write_text(
        json.dumps({"method": method, "ns_per_sample": meta["ns_per_sample"],
                    "ns_per_sample_by_f0": meta["ns_per_sample_by_f0"]}, indent=2) + "\n",
        encoding="utf-8", newline="\n")
    return result


def main(argv: list[str]) -> int:
    for m in argv or ["naive"]:
        r = report(m)
        print(json.dumps({"method": m, "thresholds": r["thresholds"],
                          "saw_440_harmonic_error_db": r["saw_440_harmonic_error_db"]}, indent=1))
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
