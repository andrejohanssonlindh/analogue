"""Alias report for hard sync (P4.7) and poly-mod FM (P4.8) with the chosen oscillator.

sync:    OSC A hard-synced to OSC B, master f0 = 110, 440, 1760 Hz, slave/master ratio
         1.5 ... 7.9 (non-integer so the master fundamental is present). Alias is measured
         against the master f0 (the synced wave's period). Writes reports/osc-sync.json.
polymod: written by P4.8 (reports/osc-polymod.json).

Both feed the one threshold osc.sync_polymod.alias_db (saw and pulse only, f0 <= 2 kHz):
reports/metrics/osc_sync_polymod.json holds the worst value over the reports present.

python tools/osc_mod_report.py sync
"""

from __future__ import annotations

import json
import subprocess
import sys
import tempfile
from pathlib import Path

import soundfile as sf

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
        r = {"sync": sync_report}[mode]()
        print(json.dumps(r, indent=1))
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
