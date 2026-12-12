"""P10.6: native and WASM renders of the same patch, events, seed and settings agree
within parity.max_abs_diff (tests/thresholds.toml), per instrument (parity_report.CASES).
Fivefold: 48 kHz/4x with live `set` events, 44.1 kHz/2x/8 voices/slop 2 with a program
load, 96 kHz unison/glide with named settings (stepped, A4 432 Hz). Kettle: the sequencer
with transport events and cables from the patch file (v2), and MIDI clock at 96 kHz. The
WASM module runs in Node (V8) through tools/node/wasm_render.mjs. The committed metric
reports/metrics/parity.json is written by `tools/parity_report.py --write`."""

import json
import sys
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools"))

import parity_report  # noqa: E402
import pytest  # noqa: E402


@pytest.mark.parametrize("instrument", sorted(parity_report.CASES))
def test_native_wasm_parity(instrument):
    lim = tomllib.loads((ROOT / "tests" / "thresholds.toml").read_text(encoding="utf-8"))
    need = lim["parity"]["max_abs_diff"]["max"]
    r = parity_report.report(instrument)
    for c in r["cases"]:
        assert c["rms"] > 0.01, c  # the case actually sounds
        assert c["max_abs_diff"] <= need, c
    committed = json.loads((ROOT / "reports" / "metrics" / "parity.json").read_text())
    assert committed["parity.max_abs_diff"] <= need
