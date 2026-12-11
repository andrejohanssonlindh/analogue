"""Alias report for hard sync (P4.7) and poly-mod FM (P4.8) with the chosen oscillator.

sync:    OSC A hard-synced to OSC B, master f0 = 110, 440, 1760 Hz, slave/master ratio
         1.5 ... 7.9 (non-integer so the master fundamental is present). Alias is measured
         against the master f0 (the synced wave's period). Writes reports/osc-sync.json.
polymod: OSC A frequency-modulated (exponential, as on the hardware) by OSC B saw or
         triangle at 0/25/50/100 % of the amount-10 depth; OSC B at f0 = 110, 440,
         1760 Hz, OSC A's average frequency exactly 2 f0 so the output repeats at f0.
         Threshold applies to depths <= 50 %. Alias is relative to the total harmonic
         power, not to the f0 line (D-016). Writes reports/osc-polymod.json.

Both feed the one threshold osc.sync_polymod.alias_db (saw and pulse only, f0 <= 2 kHz):
reports/metrics/osc_sync_polymod.json holds the worst value over the reports present.

python tools/osc_mod_report.py sync|polymod
"""

from __future__ import annotations

import json
import subprocess
import sys
import tempfile
from pathlib import Path

import numpy as np
import soundfile as sf
from scipy.signal.windows import kaiser

sys.path.insert(0, str(Path(__file__).resolve().parent))
import measure_alias  # noqa: E402

ROOT = Path(__file__).resolve().parents[1]
SYNC_F0S = [110.0, 440.0, 1760.0]
SYNC_RATIOS = [1.5, 2.5, 3.7, 5.3, 7.9]
SYNC_WAVES = ["saw", "pulse50", "tri"]
THRESHOLD_WAVES = ("saw", "pulse50")


def _render(mode: str, tmp: str) -> None:
    subprocess.run(
        ["cargo", "run", "-q", "--release", "-p", "dsp", "--example", "osc_mod", "--", mode, tmp],
        cwd=ROOT, check=True, capture_output=True, text=True,
    )


def sync_report() -> dict:
    alias: dict = {w: {} for w in SYNC_WAVES}
    with tempfile.TemporaryDirectory() as tmp:
        _render("sync", tmp)
        for wave in SYNC_WAVES:
            for f0 in SYNC_F0S:
                for ratio in SYNC_RATIOS:
                    x, sr = sf.read(Path(tmp) / f"{wave}_{f0:g}_{ratio:g}.wav", dtype="float64")
                    alias[wave][f"{f0:g}x{ratio:g}"] = round(measure_alias.alias_db(x, sr, f0), 2)
    worst = max(v for w in THRESHOLD_WAVES for v in alias[w].values())
    result = {"mode": "sync", "alias_db": alias, "worst_saw_pulse_db": worst}
    (ROOT / "reports" / "osc-sync.json").write_text(
        json.dumps(result, indent=2) + "\n", encoding="utf-8", newline="\n")
    write_metric()
    return result


def alias_rel_harmonics_db(x, sr: float, f0: float) -> float:
    """Alias power in 20 Hz-16 kHz (outside +/-guard of every k*f0) relative to the total
    power of the harmonic lines k*f0 in that band (D-016). Used for FM, where the line at
    f0 itself can be weak or absent."""
    n = measure_alias.DEFAULT_N
    seg = np.asarray(x, dtype=np.float64)[-n:]
    power = np.abs(np.fft.rfft(seg * kaiser(n, measure_alias.KAISER_BETA))) ** 2
    df = sr / n
    freqs = np.arange(len(power)) * df
    g = measure_alias.guard_bins()
    near = np.zeros(len(power), dtype=bool)
    k = 1
    while k * f0 < sr / 2:
        c = int(round(k * f0 / df))
        near[max(0, c - g): c + g + 1] = True
        k += 1
    band = (freqs >= measure_alias.BAND_HZ[0]) & (freqs <= measure_alias.BAND_HZ[1])
    harm = float(power[band & near].sum())
    alias = float(power[band & ~near].sum())
    return 10.0 * np.log10(max(alias, harm * 1e-30) / harm)


PM_F0S = [110.0, 440.0, 1760.0]
PM_DEPTHS = [0, 25, 50, 100]
PM_MODS = ["saw", "tri"]


def polymod_report() -> dict:
    alias: dict = {w: {} for w in SYNC_WAVES}
    with tempfile.TemporaryDirectory() as tmp:
        _render("polymod", tmp)
        for wave in SYNC_WAVES:
            for mod in PM_MODS:
                for f0 in PM_F0S:
                    for depth in PM_DEPTHS:
                        x, sr = sf.read(Path(tmp) / f"{wave}_{mod}_{f0:g}_{depth}.wav",
                                        dtype="float64")
                        key = f"{mod}:{f0:g}:{depth}%"
                        alias[wave][key] = round(alias_rel_harmonics_db(x, sr, f0), 2)
    worst = max(v for w in THRESHOLD_WAVES for k, v in alias[w].items()
                if int(k.split(":")[2].rstrip("%")) <= 50)
    result = {"mode": "polymod", "alias_db": alias, "worst_saw_pulse_db": worst,
              "threshold_scope": "depth <= 50 %, f0 <= 2 kHz, saw and pulse carriers: P-MOD FREQ A modulates only OSC A, which has saw and pulse outputs only (SPEC 2.2, S3 2-4); the triangle carrier is a diagnostic (D-016)",
              "reference": "total harmonic power in 20 Hz-16 kHz (D-016)"}
    (ROOT / "reports" / "osc-polymod.json").write_text(
        json.dumps(result, indent=2) + "\n", encoding="utf-8", newline="\n")
    write_metric()
    return result


def write_metric() -> float:
    worst = None
    for name in ("osc-sync.json", "osc-polymod.json"):
        path = ROOT / "reports" / name
        if path.exists():
            v = json.loads(path.read_text(encoding="utf-8"))["worst_saw_pulse_db"]
            worst = v if worst is None else max(worst, v)
    (ROOT / "reports" / "metrics" / "osc_sync_polymod.json").write_text(
        json.dumps({"osc.sync_polymod.alias_db": worst}, indent=2) + "\n",
        encoding="utf-8", newline="\n")
    return worst


def main(argv: list[str]) -> int:
    for mode in argv or ["sync"]:
        r = {"sync": sync_report, "polymod": polymod_report}[mode]()
        print(json.dumps(r, indent=1))
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
