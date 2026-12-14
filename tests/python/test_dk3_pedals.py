"""DK3.1: every desk pedal's spec/pedals/<id>/controls.json validates against the shared
schema and the semantic rules (sources from spec/pedals/sources.md), has a name plate
(tagline, enclosure colour), at most one footswitch (`bypass`, a stored switch, engaged by
default; TAPE has none, DK4.3), knobs with value laws, no jacks (pedals patch audio on the desk), and its
generated files are current."""

import json
import sys
from pathlib import Path

import jsonschema
import pytest

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools"))
import controls as ctl  # noqa: E402
import gen_patch  # noqa: E402
import instruments  # noqa: E402

SCHEMA = json.loads((ROOT / "spec" / "controls.schema.json").read_text(encoding="utf-8"))
SOURCES = ROOT / "spec" / "pedals" / "sources.md"


def test_the_test_pedal_is_listed():
    assert "thru" in instruments.PEDALS
    assert not set(instruments.PEDALS) & set(instruments.INSTRUMENTS)
    p = instruments.PEDALS["thru"]
    assert p.wasm_crate == "pedals-wasm" and p.wasm_out.name == "pedal-thru.wasm"
    assert instruments.get("thru") is p


@pytest.mark.parametrize("pid", sorted(instruments.PEDALS))
def test_controls_lint(pid):
    p = instruments.PEDALS[pid]
    data = json.loads(p.controls.read_text(encoding="utf-8"))
    jsonschema.validate(data, SCHEMA)
    errors = ctl.validate(data, SOURCES, program_slots=False)
    assert not errors, "\n".join(errors)
    assert data["pedal"]["tagline"] and data["pedal"]["color"].startswith("#")
    feet = [c for c in data["controls"] if "footswitch" in c]
    assert [c["id"] for c in feet] == ([] if pid in ("tape", "reel") else ["bypass"])
    for b in feet:
        assert b["kind"] == "switch" and b["scope"] == "patch" and b["programmable"] and b["default_on"] is False
    for c in data["controls"]:
        assert c["scope"] in ("patch", "action"), c["id"]
        if c["kind"] == "knob":
            assert {"unit", "curve", "at_min", "at_max"} <= set(c["value"]), c["id"]
    assert not data.get("jacks"), "pedals patch audio on the desk, not CV jacks"


@pytest.mark.parametrize("pid", sorted(instruments.PEDALS))
def test_generated_files_are_current(pid):
    p = instruments.PEDALS[pid]
    for path, text in gen_patch.outputs(p).items():
        assert path.read_text(encoding="utf-8") == text, f"{path} is stale: run py -3 tools/gen_patch.py"
    ts = p.controls_ts.read_text(encoding="utf-8")
    assert "export const PEDAL: PedalDef" in ts
    assert ('"footswitch"' in ts) == (pid not in ("tape", "reel")), "every pedal but the recorders has its bypass footswitch"
