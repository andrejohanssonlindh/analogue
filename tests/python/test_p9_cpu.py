"""P9.5: the native engine benchmark (crates/engine/examples/engine_bench.rs) meets
cpu.native_realtime_factor (D-043). 5 voices, 4x filter, full modulation, one core;
best of 3 short runs. Machine-dependent: the threshold is for the dev PC. The committed
metric reports/metrics/cpu.json is written by `engine_bench --metrics` (not by this test,
so the tree stays clean)."""

import json
import subprocess
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]


def test_native_realtime_factor():
    lim = tomllib.loads((ROOT / "tests" / "thresholds.toml").read_text(encoding="utf-8"))
    need = lim["cpu"]["native_realtime_factor"]["min"]
    subprocess.run(["cargo", "build", "-q", "--release", "-p", "engine", "--example",
                    "engine_bench"], cwd=ROOT, check=True)
    exe = ROOT / "target" / "release" / "examples" / "engine_bench.exe"
    if not exe.exists():
        exe = exe.with_suffix("")
    out = subprocess.run([str(exe), "--seconds", "2"], capture_output=True, text=True,
                         check=True)
    r = json.loads(out.stdout)
    assert r["voices"] == 5 and r["quality"] == "High"
    assert r["realtime_factor"] >= need, r
    committed = json.loads((ROOT / "reports" / "metrics" / "cpu.json").read_text())
    assert committed["cpu.native_realtime_factor"] >= need
