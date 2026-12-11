"""P5.5a passband distortion character: 2nd vs 3rd harmonic of a 220 Hz sine through the
nonlinear ladder at 4x, cutoff 1 and 2 kHz, drive 0.5-8x nominal, RESONANCE 0 (the
datasheet pass-band condition) and 5 (reported; the symmetric resonance OTA dominates
there) (D-023). Writes reports/filter-thd.json.
"""

from __future__ import annotations

import json
import subprocess
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]


def report() -> dict:
    out = subprocess.run(["cargo", "run", "-q", "--release", "-p", "dsp", "--example",
                          "filter_thd", "--", "192000"],
                         cwd=ROOT, check=True, capture_output=True, text=True).stdout
    r = json.loads(out)
    res0 = [row for row in r["rows"] if row["knob"] == 0]
    r["min_h2_minus_h3_db_res0"] = round(min(x["h2_db"] - x["h3_db"] for x in res0), 2)
    (ROOT / "reports" / "filter-thd.json").write_text(
        json.dumps(r, indent=2) + "\n", encoding="utf-8", newline="\n")
    return r


if __name__ == "__main__":
    print(report()["min_h2_minus_h3_db_res0"])
