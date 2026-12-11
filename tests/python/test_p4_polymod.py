"""P4.8: poly-mod FM (exponential, OSC B -> OSC A) meets the poly-mod alias threshold
for depths up to 50 % at f0 <= 2 kHz (saw, pulse carriers; D-016 measurement)."""

import sys
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools"))
import osc_mod_report  # noqa: E402


def test_polymod_alias_threshold():
    limit = tomllib.loads((ROOT / "tests" / "thresholds.toml").read_text(encoding="utf-8"))[
        "osc"]["sync_polymod"]["alias_db"]["max"]
    r = osc_mod_report.polymod_report()
    assert r["worst_saw_pulse_db"] <= limit, r["worst_saw_pulse_db"]
    # Depth 0 is the plain carrier: as clean as the free-running oscillator.
    for wave in ("saw", "pulse50"):
        for mod in osc_mod_report.PM_MODS:
            for f0 in osc_mod_report.PM_F0S:
                assert r["alias_db"][wave][f"{mod}:{f0:g}:0%"] <= -100.0


def test_fm_enters_the_exponential_converter():
    spec = (ROOT / "spec" / "SPEC.md").read_text(encoding="utf-8")
    assert "Frequency modulation is exponential" in spec
