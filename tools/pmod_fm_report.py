"""P8.3 audio-rate cutoff FM through the poly-mod path (crates/dsp/examples/pmod_fm.rs):
OSC B triangle and saw at about 190 / 770 / 1920 Hz, PMOD OSC B amount 5 and 10, RESONANCE
0 and 95 % of the nominal self-oscillation knob, centre cutoff 1 kHz, saw input, at 4x.
Alias measured as in tools/filter_fm_report.py (odd multiples of g/2 vs multiples of g).
Writes reports/pmod-fm.json. The bound is filter.fm.alias_db (tests/python/test_p8_pmod.py).
"""

from __future__ import annotations

import json
import subprocess
import sys
import tempfile
from pathlib import Path

import numpy as np

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "tools"))
from filter_fm_report import analyse  # noqa: E402

RATE = 192000


def report() -> dict:
    with tempfile.TemporaryDirectory() as tmp:
        run = subprocess.run(["cargo", "run", "-q", "--release", "-p", "dsp", "--example", "pmod_fm", "--", tmp,
                              str(RATE)], cwd=ROOT, check=True, capture_output=True, text=True)
        cases = json.loads(run.stdout)
        for case, c in cases.items():
            y = np.fromfile(Path(tmp) / f"{case}.f32", dtype="<f4")
            c["alias_db"] = round(analyse(y, RATE), 2)
    r = {"task": "P8.3", "rate": RATE,
         "worst_alias_db": max(c["alias_db"] for c in cases.values()),
         "finite_and_bounded": all(c["finite"] and c["peak"] < 10 for c in cases.values()),
         "cases": cases}
    (ROOT / "reports" / "pmod-fm.json").write_text(json.dumps(r, indent=2) + "\n", encoding="utf-8", newline="\n")
    return r


if __name__ == "__main__":
    r = report()
    print("worst", r["worst_alias_db"], "bounded", r["finite_and_bounded"])
    for k, c in sorted(r["cases"].items(), key=lambda kv: -kv[1]["alias_db"])[:8]:
        print(k, c["alias_db"], c["peak"])
