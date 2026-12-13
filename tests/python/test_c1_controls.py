"""C1.1-C1.3: spec/colander/controls.json in the engine form: it validates against the
shared schema and the semantic rules (sources from spec/colander/sources.md, UNVERIFIED
values cite D-111 or D-112), every knob has a value law, every jack a range and unit with
SPEC §3's normals, the stored buttons are stepped parameters, SPEC §5 names an entry for
every row, and the generated files are current."""

import json
import re
import sys
from pathlib import Path

import jsonschema

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools"))
import controls as ctl  # noqa: E402
import gen_patch  # noqa: E402
import instruments  # noqa: E402

CO = ROOT / "spec" / "colander"
DATA = json.loads((CO / "controls.json").read_text(encoding="utf-8"))
BY = {c["id"]: c for c in DATA["controls"]}
JACKS = {j["id"]: j for j in DATA["jacks"]}


def test_schema_and_semantic_rules():
    assert "preview" not in DATA
    jsonschema.validate(DATA, json.loads((ROOT / "spec" / "controls.schema.json").read_text(encoding="utf-8")))
    errors = ctl.validate(DATA, CO / "sources.md", program_slots=False)
    assert not errors, "\n".join(errors)


def test_every_knob_has_a_law_and_the_laws_follow_spec():
    for c in DATA["controls"]:
        if c["kind"] == "knob":
            assert {"unit", "curve", "at_min", "at_max"} <= set(c["value"]), c["id"]
    law = lambda id: tuple(BY[id]["value"][k] for k in ("unit", "curve", "at_min", "at_max"))  # noqa: E731
    assert law("vco1_freq") == ("Hz", "exp", 261.63, 4186.01)
    assert law("cutoff") == ("Hz", "exp", 20, 20000)
    assert law("vcf_attack") == ("s", "exp", 0.001, 10)
    assert law("vca_decay") == ("s", "exp", 0.005, 10)
    assert law("tempo") == ("Hz", "exp", 0.333, 50)
    assert law("vcf_eg_amount") == ("oct", "linear", -8, 8)
    for id in ("vco1_sub1_freq", "vco2_sub2_freq", "rhythm1", "rhythm4"):
        v = BY[id]["value"]
        assert v["choices"][0] == "/16" and v["choices"][-1] == "/1" and BY[id]["panel"]["default"] == 15, id


def test_jacks_have_spec_ranges_and_normals():
    for j in DATA["jacks"]:
        lo, hi = j["range"]
        assert lo < hi and j["unit"] == "V", j["id"]
    assert JACKS["in_vca"]["range"] == [0, 8] and JACKS["out_vcf_eg"]["range"] == [0, 8]
    assert JACKS["out_seq1_clk"]["range"] == [0, 5] and JACKS["in_clock"]["range"] == [0, 10]
    normals = {id for id, j in JACKS.items() if j.get("normal")}
    assert normals == {"in_vco1_pwm", "in_vco2_pwm", "in_vco2", "in_clock"}
    assert {id for id, j in JACKS.items() if j.get("gate")} == {"in_play", "in_reset", "in_trigger", "in_clock"}
    assert sum(j["direction"] == "in" for j in DATA["jacks"]) == 17
    assert sum(j["direction"] == "out" for j in DATA["jacks"]) == 15 and len(DATA["jacks"]) == 32
    # SPEC §3, every jack's range.
    bipolar = {"in_vco1", "in_vco1_sub", "in_vco1_pwm", "in_vco2", "in_vco2_sub", "in_vco2_pwm", "in_cutoff",
               "in_rhythm1", "in_rhythm2", "in_rhythm3", "in_rhythm4", "out_seq1", "out_seq2",
               "out_vca", "out_vco1", "out_vco1_sub1", "out_vco1_sub2", "out_vco2", "out_vco2_sub1", "out_vco2_sub2"}
    want = {**{id: [-5, 5] for id in bipolar}, "in_vca": [0, 8], "out_vca_eg": [0, 8], "out_vcf_eg": [0, 8],
            "in_play": [0, 10], "in_reset": [0, 10], "in_trigger": [0, 10], "in_clock": [0, 10], "out_clock": [0, 10],
            "out_seq1_clk": [0, 5], "out_seq2_clk": [0, 5], "out_trigger": [0, 5], "in_midi": [0, 5]}
    assert {id: j["range"] for id, j in JACKS.items()} == want


def test_stored_buttons_and_transport():
    q = BY["quantize"]
    assert q["button"]["mode"] == "cycle" and q["scope"] == "patch" and q["value"]["choices"] == ["Off", "12-ET", "8-ET", "12-JI", "8-JI"]
    assert q["hold"]["id"] == "seq_out_unquantized"
    o = BY["seq_oct"]
    assert o["button"]["mode"] == "cycle" and o["value"]["choices"] == ["±5", "±2", "±1"] and o["hold"]["id"] == "seq_out_wide"
    eg = BY["eg"]
    assert eg["kind"] == "button" and eg["button"]["mode"] == "tristate" and eg["value"]["choices"] == ["Off", "On", "Held"]
    for id in ("rhythm1_seq1", "rhythm4_seq2", "seq1_assign_osc", "seq2_assign_sub2"):
        assert BY[id]["scope"] == "patch" and BY[id]["programmable"], id
    for id in ("reset", "next", "trigger"):
        assert BY[id]["button"]["mode"] == "momentary" and BY[id]["scope"] == "performance", id
    assert BY["play"]["kind"] == "switch" and not BY["play"]["programmable"]


def test_every_spec_row_names_its_entry():
    spec = (CO / "SPEC.md").read_text(encoding="utf-8").split("## 5.")[1]
    # The row's own entry first; a later entry may refine it (row 16: D-115).
    rows = re.findall(r"(?m)^\| (\d+) \|.*\| (D-\d{3})(?:, D-\d{3})* \|$", spec)
    assert [int(n) for n, _ in rows] == list(range(1, 38))
    for n, dec in rows:
        want = "D-119" if int(n) >= 36 else "D-118" if int(n) >= 32 else "D-112" if 11 <= int(n) <= 29 else "D-111"
        assert dec == want, n
    decisions = (ROOT / "DECISIONS.md").read_text(encoding="utf-8")
    for dec, nums in (("D-111", [*range(1, 11), 30, 31]), ("D-112", range(11, 30)), ("D-118", range(32, 36)), ("D-119", range(36, 38))):
        body = decisions.split(f"\n## {dec} ")[1].split("\n## ")[0]
        for n in nums:
            assert re.search(rf"(?m)^- {n} ", body), f"{dec} row {n}"


def test_generated_files_are_current_and_colander_is_registered():
    inst = instruments.INSTRUMENTS["colander"]
    # C2.7: the engine exists; the control table stays generated.
    assert inst.engine and "colander" in instruments.ENGINES and "colander" not in instruments.PREVIEWS
    for path, text in gen_patch.outputs(inst).items():
        assert path.read_text(encoding="utf-8") == text, path
    rs = (ROOT / "crates" / "colander" / "src" / "params.rs").read_text(encoding="utf-8")
    assert '"quantize"' in rs and "Kind::Button" in rs
