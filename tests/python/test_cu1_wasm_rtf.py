"""CU1.4: Curdle's WASM module (four voices of 32 coupled oscillators, stereo) renders at
least 8x real time in Node (V8), with a note-on every 125 ms at 48 kHz
(tools/node/wasm_rtf.mjs; best of three runs). Runs alone after the parallel suite
(check.py LATE). The module is built by check.py's wasm-build step (tools/build_wasm.py)."""

import json
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools"))
import instruments  # noqa: E402

MIN_RTF = 8.0


def test_curdle_wasm_real_time_factor():
    inst = instruments.get("curdle")
    assert inst.wasm_out.exists(), "run py -3 tools/build_wasm.py first"
    out = subprocess.run(["node", str(ROOT / "tools" / "node" / "wasm_rtf.mjs"), str(inst.wasm_out)],
                         cwd=ROOT, check=True, capture_output=True, text=True).stdout
    r = json.loads(out)
    assert r["rtf"] >= MIN_RTF, r
