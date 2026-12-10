"""P3.6: dsp::fastmath error table. Runs crates/dsp/examples/fastmath_errors.rs
(dense grids against f64 references, plus timing against libm), writes the error
table to reports/fastmath.json (timings to the untracked reports/fastmath-speed.json),
and checks each function's documented maximum error."""

import json
import subprocess
from pathlib import Path

import pytest

ROOT = Path(__file__).resolve().parents[2]

# Documented bounds (crates/dsp/src/fastmath.rs): (key, error kind, bound).
BOUNDS = [
    ("exp2", "max_rel_err", 3e-7),
    ("exp", "max_rel_err", 5e-6),
    ("tanh", "max_abs_err", 1e-6),
    ("tanh_small", "max_rel_err", 1e-6),
    ("tan", "max_rel_err", 2e-6),
]


@pytest.fixture(scope="module")
def table():
    out = subprocess.run(
        ["cargo", "run", "-q", "--release", "-p", "dsp", "--example", "fastmath_errors"],
        cwd=ROOT, check=True, capture_output=True, text=True,
    ).stdout
    data = json.loads(out)
    # Errors are deterministic and committed; timings vary per run and go to an
    # untracked file so check.py leaves the tree clean.
    def split(row, timing):
        return {f: v for f, v in row.items() if f.endswith("_ns") == timing}

    errors = {k: split(row, False) for k, row in data.items()}
    speed = {k: split(row, True) for k, row in data.items()}
    for name, obj in (("fastmath.json", errors), ("fastmath-speed.json", speed)):
        (ROOT / "reports" / name).write_text(json.dumps(obj, indent=2) + "\n", encoding="utf-8", newline="\n")
    return data


@pytest.mark.parametrize("key,kind,bound", BOUNDS)
def test_documented_error_bound(table, key, kind, bound):
    assert table[key][kind] <= bound, table[key]
