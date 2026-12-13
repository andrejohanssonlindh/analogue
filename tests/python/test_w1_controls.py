"""W1.3: spec/whisk/controls.json in the engine form: it validates against the shared
schema and the semantic rules (sources from spec/whisk/sources.md, UNVERIFIED values cite
D-116 or D-117), every knob has its D-116/D-117 law, every jack a range and unit with
SPEC §3's normals, the panel positions are those of the preview (V1 and later), Whisk
is registered without an engine, and the generated files are current."""

import json
import sys
from pathlib import Path

import jsonschema

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools"))
import controls as ctl  # noqa: E402
import gen_patch  # noqa: E402
import instruments  # noqa: E402

WH = ROOT / "spec" / "whisk"
DATA = json.loads((WH / "controls.json").read_text(encoding="utf-8"))
BY = {c["id"]: c for c in DATA["controls"]}
JACKS = {j["id"]: j for j in DATA["jacks"]}


def test_schema_and_semantic_rules():
    assert "preview" not in DATA
    jsonschema.validate(DATA, json.loads((ROOT / "spec" / "controls.schema.json").read_text(encoding="utf-8")))
    errors = ctl.validate(DATA, WH / "sources.md", program_slots=False)
    assert not errors, "\n".join(errors)


def test_every_knob_has_its_law():
    law = lambda id: tuple(BY[id]["value"][k] for k in ("unit", "curve", "at_min", "at_max"))  # noqa: E731
    for c in DATA["controls"]:
        if c["kind"] == "knob":
            assert {"unit", "curve", "at_min", "at_max"} <= set(c["value"]), c["id"]
            # The sequencer strip's selectors are post-original (W5.2, D-140): no hardware law.
            if c["id"] != "order" and c["section"] != "strip":
                assert c["unverified"] and c["decision"] in ("D-116", "D-117"), c["id"]
    assert law("vco_freq") == ("Hz", "exp", 20, 5000)
    assert law("mod_vco_freq") == ("Hz", "exp", 0.05, 1300)
    assert law("cutoff") == ("Hz", "exp", 20, 20000)
    assert law("resonance") == ("Q", "exp", 0.5, 12)
    assert law("fold") == ("fold gain", "exp", 1, 32)
    assert law("bias") == ("V", "linear", -2.5, 2.5)
    assert law("fm_amt") == ("x carrier", "linear", 0, 5)
    assert law("tempo") == ("steps/s", "exp", 0.5, 40) and BY["tempo"]["decision"] == "D-117"
    for id in ("eg1_decay", "eg2_decay"):
        assert law(id) == ("s", "exp", 0.01, 6)
    for id in ("vco_eg1_amt", "mod_vco_eg1_amt", "fold_eg1_amt", "cutoff_eg1_amt"):
        assert law(id) == ("V/V", "linear", -1, 1) and BY[id]["bipolar"], id
    # Mixer channels: 0 / 1 / 4 at CCW / noon / CW (D-116 row 9).
    for id in ("vco_level", "noise_level", "ring_level", "mod_vco_level"):
        c = BY[id]
        assert [round(ctl.to_value(c, k), 6) for k in (0, 5, 10)] == [0, 1, 4], id
    o = BY["order"]
    assert o["value"]["choices"] == ["VCW→VCF", "Parallel", "VCF→VCW"] and o["panel"]["default"] == 1
    for id in ("trigger", "buffer", "reset", "advance", "bit_flip_1", "length_2"):
        assert BY[id]["button"]["mode"] == "momentary" and BY[id]["scope"] == "performance", id
    assert BY["run"]["kind"] == "switch" and not BY["run"]["programmable"]


def test_jacks_have_spec_ranges_and_normals():
    assert sum(j["direction"] == "in" for j in DATA["jacks"]) == 20
    assert sum(j["direction"] == "out" for j in DATA["jacks"]) == 12
    for j in DATA["jacks"]:
        assert j["unit"] == "V" and all(s.split()[0] in ("WM", "WS", "WR") for s in j["sources"]), j["id"]
    eight = {"in_vcw_vca", "in_vcf_vca", "out_eg1", "out_eg2"}
    ten = {"in_eg2_trig", "in_clock1", "in_bit_flip1", "in_clock2", "in_bit_flip2", "in_trigger", "in_reset"}
    five = {"in_mvco_sync", "out_seq1_trig", "out_seq2_trig", "in_midi", "out_clock"}
    want = {id: [0, 8] if id in eight else [0, 10] if id in ten else [0, 5] if id in five else [-5, 5] for id in JACKS}
    assert {id: j["range"] for id, j in JACKS.items()} == want
    normals = {id for id, j in JACKS.items() if j.get("normal")}
    assert normals == {"in_vcw", "in_fold", "in_vcw_vca", "in_vcf", "in_cutoff", "in_vcf_vca", "in_umix1",
                       "in_eg2_trig", "in_clock1", "in_clock2", "in_trigger"}
    assert JACKS["in_clock2"]["normal"] == "the CLOCK 1 jack" and JACKS["in_midi"]["cable"] is False


def test_panel_positions_are_kept():
    """Positions, sizes, levers, sections and layout as in the preview form."""
    old = json.loads((ROOT / "tests" / "python" / "fixtures" / "whisk_preview_panel.json").read_text(encoding="utf-8"))
    # W5.2 (D-140) added the post-original "strip" section after the original's.
    hw = [s for s in DATA["sections"] if s["id"] != "strip"]
    assert DATA["layout"] == old["layout"] and hw == old["sections"]
    keep = ("at", "size", "lever", "label", "label_hw", "section", "kind", "panel", "scope", "programmable")
    for o in old["controls"]:
        assert {k: o.get(k) for k in keep} == {k: BY[o["id"]].get(k) for k in keep}, o["id"]
    for o in old["jacks"]:
        assert o["pos"] == JACKS[o["id"]]["pos"] and o["label"] == JACKS[o["id"]]["label"], o["id"]


def test_generated_files_are_current_and_whisk_is_registered():
    inst = instruments.INSTRUMENTS["whisk"]
    # W2.6: the engine exists; the control table stays generated.
    assert inst.engine and "whisk" in instruments.ENGINES and "whisk" not in instruments.PREVIEWS
    for path, text in gen_patch.outputs(inst).items():
        assert path.read_text(encoding="utf-8") == text, path
    rs = (ROOT / "crates" / "whisk" / "src" / "params.rs").read_text(encoding="utf-8")
    assert '"fold"' in rs and '"order"' in rs
