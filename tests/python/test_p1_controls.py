"""P1.7: spec/controls.json validates against spec/controls.schema.json plus semantic rules.

Rules beyond the schema:
- ids unique; every section referenced exists;
- defaults inside the panel range; value curves consistent (exp needs same-sign ends);
- programmable controls carry stored resolution and a unique program-byte slot, and the
  set matches the 24 pots + 22 switches of the rev 3 program format [S2 9-5];
- every source reference exists in spec/sources.md or DECISIONS.md;
- nothing is UNVERIFIED without a DECISIONS entry.
"""

import json
import math
import re
import sys
from pathlib import Path

import jsonschema

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools"))
import controls as ctl  # noqa: E402

CONTROLS = ROOT / "spec" / "controls.json"
SCHEMA = ROOT / "spec" / "controls.schema.json"


def _load():
    return json.loads(CONTROLS.read_text(encoding="utf-8"))


def test_schema_valid():
    schema = json.loads(SCHEMA.read_text(encoding="utf-8"))
    jsonschema.Draft202012Validator.check_schema(schema)
    jsonschema.validate(_load(), schema)


def test_semantic_rules():
    errors = ctl.validate(_load())
    assert not errors, "\n".join(errors)


def test_program_format_matches_rev3():
    data = _load()
    prog = [c for c in data["controls"] if c["programmable"]]
    pots = sorted(c["program"]["byte"] for c in prog if c["kind"] == "knob")
    bits = sorted(c["program"]["byte"] for c in prog if c["kind"] == "switch")
    assert pots == list(range(24))
    assert len(bits) == 22 and len(set(bits)) == 22 and max(bits) <= 23


def test_value_mapping_endpoints():
    data = _load()
    for c in data["controls"]:
        if c["kind"] != "knob":
            continue
        v = c["value"]
        lo, hi = c["panel"]["min"], c["panel"]["max"]
        assert math.isclose(ctl.to_value(c, lo), v["at_min"], rel_tol=1e-9, abs_tol=1e-12), c["id"]
        assert math.isclose(ctl.to_value(c, hi), v["at_max"], rel_tol=1e-9, abs_tol=1e-12), c["id"]
        # monotonic along the dial
        xs = [lo + (hi - lo) * i / 50 for i in range(51)]
        ys = [ctl.to_value(c, x) for x in xs]
        d = [b - a for a, b in zip(ys, ys[1:])]
        assert all(x >= 0 for x in d) or all(x <= 0 for x in d), c["id"]


def test_quantise_matches_d007():
    data = _load()
    cut = next(c for c in data["controls"] if c["id"] == "filter_cutoff")
    assert cut["resolution"]["stored_levels"] == 121
    assert ctl.quantise(cut, 10.0) == 10.0
    assert math.isclose(ctl.quantise(cut, 5.0), 5.0)
    assert math.isclose(ctl.quantise(cut, 5.04), 5.0)  # half step = 0.0417
    freq = next(c for c in data["controls"] if c["id"] == "osc_a_freq")
    vals = {round(ctl.to_value(freq, ctl.quantise(freq, k / 12)), 9) for k in range(121)}
    assert vals == {float(s) for s in range(49)}  # 0..48 semitones, all reachable


def test_validator_catches_errors():
    data = _load()
    bad = json.loads(json.dumps(data))
    bad["controls"][0]["unverified"] = True
    bad["controls"][0].pop("decision", None)
    bad["controls"][1]["id"] = bad["controls"][2]["id"]
    bad["controls"][3]["sources"] = ["S99 1-1"]
    errs = "\n".join(ctl.validate(bad))
    assert "UNVERIFIED" in errs and "duplicate id" in errs and "S99" in errs


def test_every_spec_program_control_present():
    names = {c["label_hw"] for c in _load()["controls"] if c["programmable"]}
    spec = (ROOT / "spec" / "SPEC.md").read_text(encoding="utf-8")
    assert re.search(r"24 pots .*22 switches", spec, re.S)
    assert len(names) == 46
