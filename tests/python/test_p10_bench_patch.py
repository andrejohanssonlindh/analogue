"""P10.5: the browser CPU benchmark uses the native benchmark's patch and notes, so
cpu.native_realtime_factor and cpu.wasm_desktop_realtime_factor measure the same work."""

import re
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]


def test_bench_patch_matches_native():
    rs = (ROOT / "crates/engine/examples/engine_bench.rs").read_text(encoding="utf-8")
    ts = (ROOT / "web/src/instruments/fivefold/dev/bench-patch.ts").read_text(encoding="utf-8")
    native = [(k, float(v)) for k, v in re.findall(r'\("([a-z0-9_]+)", ([0-9.]+)\)', rs)]
    web = [(k, float(v)) for k, v in re.findall(r'\["([a-z0-9_]+)", ([0-9.]+)\]', ts)]
    assert len(native) >= 20 and native == web
    notes_rs = re.search(r"for k in \[([0-9u, ]+)\]", rs).group(1)
    notes_ts = re.search(r"BENCH_NOTES = \[([0-9, ]+)\]", ts).group(1)
    assert [int(n.strip().removesuffix("u8")) for n in notes_rs.split(",")][:5] == [int(n) for n in notes_ts.split(",")]
