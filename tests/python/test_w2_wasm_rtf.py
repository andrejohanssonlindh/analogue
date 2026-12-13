"""W2.6: Whisk's WASM module (thru-zero FM, noise, folder and filter at 4x) renders at least 10x
real time in Node (V8), with a note-on every 125 ms at 48 kHz (tools/node/wasm_rtf.mjs;
best of three runs). Runs alone after the parallel suite (check.py LATE). The module is
built by check.py's wasm-build step (tools/build_wasm.py)."""

import json
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools"))
import instruments  # noqa: E402

MIN_RTF = 10.0


def test_whisk_wasm_real_time_factor():
    inst = instruments.get("whisk")
    assert inst.wasm_out.exists(), "run py -3 tools/build_wasm.py first"
    out = subprocess.run(["node", str(ROOT / "tools" / "node" / "wasm_rtf.mjs"), str(inst.wasm_out)],
                         cwd=ROOT, check=True, capture_output=True, text=True).stdout
    r = json.loads(out)
    assert r["rtf"] >= MIN_RTF, r
