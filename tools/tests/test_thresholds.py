"""P0.7: tests/thresholds.toml exists, parses, and holds the PLAN §6 values.

Changing a value here requires a DECISIONS.md entry (CLAUDE.md hard rules):
this test makes any such change visible in review.
"""

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import check  # noqa: E402

# key -> (bound, value) from PLAN.md §6
EXPECTED = {
    "osc.alias.saw_pulse_f0_le_1k_db": ("max", -90.0),
    "osc.alias.saw_pulse_f0_le_4k_db": ("max", -70.0),
    "osc.alias.saw_pulse_f0_le_8k_db": ("max", -50.0),
    "osc.sync_polymod.alias_db": ("max", -60.0),
    "oversampler.stopband_db": ("min", 100.0),
    "oversampler.passband_ripple_db": ("max", 0.01),
    "filter.linear.max_dev_db": ("max", 0.5),
    "filter.selfosc.pitch_error_cents": ("max", 5.0),
    "filter.solver.error_energy_db": ("max", -60.0),
    "env.segment_time_error_pct": ("max", 5.0),
    "tuning.pitch_error_cents": ("max", 1.0),
    "stability.fuzz_failures": ("max", 0),
    "realtime.allocations_in_process": ("max", 0),
    "parity.max_abs_diff": ("max", 1e-5),
    # Re-based from 40 and 15 by the user's choice (D-043).
    "cpu.native_realtime_factor": ("min", 5.0),
    "cpu.wasm_desktop_realtime_factor": ("min", 3.0),
    "cpu.mobile_quantum_load_pct": ("max", 50.0),
}


def load():
    t = check.load_thresholds()
    assert t is not None, "tests/thresholds.toml missing"
    return t


def test_thresholds_file_parses():
    assert len(load()) >= len(EXPECTED)


def test_plan_section6_values_present():
    t = load()
    for key, (bound, value) in EXPECTED.items():
        assert key in t, f"missing threshold {key}"
        assert t[key].get(bound) == value, f"{key}: {bound} = {t[key].get(bound)}, PLAN §6 says {value}"


def test_every_threshold_documents_its_conditions():
    for key, entry in load().items():
        assert entry.get("note"), f"{key}: add a note stating test conditions"
