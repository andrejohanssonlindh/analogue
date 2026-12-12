"""K1.2: spec/kettle/controls.json validates against the shared schema and the semantic
rules (sources from spec/kettle/sources.md, no hardware program slots), names every
control and jack of PLAN §2, and generates a patch model."""

import json
import math
import sys
from pathlib import Path

import jsonschema

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools"))
import controls as ctl  # noqa: E402
import gen_patch  # noqa: E402
import instruments  # noqa: E402

KETTLE = ROOT / "spec" / "kettle"
DATA = json.loads((KETTLE / "controls.json").read_text(encoding="utf-8"))

JACKS_IN = ["Trigger", "VCA CV", "Velocity", "VCA Decay", "Ext Audio", "VCF Decay", "Noise Level",
            "VCO Decay", "VCF Mod", "VCO 1 CV", "1→2 FM Amt", "VCO 2 CV", "Tempo", "Run/Stop", "Adv/Clock"]
JACKS_OUT = ["VCA", "VCA EG", "VCF EG", "VCO EG", "VCO 1", "VCO 2", "Trigger", "Velocity", "Pitch"]


def test_schema_and_semantic_rules():
    jsonschema.validate(DATA, json.loads((ROOT / "spec" / "controls.schema.json").read_text(encoding="utf-8")))
    errors = ctl.validate(DATA, KETTLE / "sources.md", program_slots=False)
    assert not errors, "\n".join(errors)


def test_validator_still_catches_errors():
    bad = json.loads(json.dumps(DATA))
    bad["controls"][0]["sources"] = ["KX"]
    bad["jacks"][1]["id"] = bad["jacks"][0]["id"]
    seq = next(c for c in bad["controls"] if c["id"] == "seq_pitch_mod")
    seq["value"]["choices"] = seq["value"]["choices"][:2]
    errs = "\n".join(ctl.validate(bad, KETTLE / "sources.md", program_slots=False))
    assert "unknown source KX" in errs and "duplicate jack" in errs
    assert "seq_pitch_mod: choices need a stepped curve with one name per step" in errs


def test_panel_matches_plan():
    ids = {c["id"] for c in DATA["controls"]}
    for i in range(1, 9):
        assert {f"pitch_{i}", f"velocity_{i}"} <= ids
    for need in ("vco_decay", "seq_pitch_mod", "vco1_freq", "vco2_freq", "vco1_eg_amount", "vco2_eg_amount",
                 "vco1_square", "vco2_square", "fm_amount", "hard_sync", "vco1_level", "vco2_level",
                 "noise_level", "noise_pink", "vcf_cutoff", "vcf_resonance", "vcf_hp", "vcf_noise_mod",
                 "vcf_decay", "vcf_eg_amount", "vca_slow_attack", "vca_decay", "volume", "tempo", "run",
                 "trigger", "advance", "clock_scale"):
        assert need in ids, need
    by = {c["id"]: c for c in DATA["controls"]}
    # Stated facts (sources KV, KT): cutoff, VCF decay and tempo ranges.
    assert (by["vcf_cutoff"]["value"]["at_min"], by["vcf_cutoff"]["value"]["at_max"]) == (20.0, 20000.0)
    assert (by["vcf_decay"]["value"]["at_min"], by["vcf_decay"]["value"]["at_max"]) == (0.01, 10.0)
    assert (by["tempo"]["value"]["at_min"], by["tempo"]["value"]["at_max"]) == (0.7, 700.0)
    # Provisional values are marked and point at D-058.
    for c in DATA["controls"]:
        if c["unverified"]:
            assert c["decision"] == "D-058", c["id"]


def test_jacks_match_plan():
    ins = [j["label"] for j in DATA["jacks"] if j["direction"] == "in"]
    outs = [j["label"] for j in DATA["jacks"] if j["direction"] == "out"]
    assert ins == JACKS_IN and outs == JACKS_OUT


# Ranges [KV] (checked by hand against the source, K1.3) and stated normals [KV][KS].
JACK_RANGES = {
    "in_trigger": (0, 5), "in_vca_cv": (0, 8), "in_velocity": (0, 5), "in_vca_decay": (-5, 5),
    "in_ext_audio": (-5, 5), "in_vcf_decay": (-5, 5), "in_noise_level": (0, 8), "in_vco_decay": (-5, 5),
    "in_vcf_mod": (-5, 5), "in_vco1_cv": (-5, 5), "in_fm_amount": (0, 8), "in_vco2_cv": (-5, 5),
    "in_tempo": (-5, 5), "in_run_stop": (0, 5), "in_adv_clock": (0, 5),
    "out_vca": (-5, 5), "out_vca_eg": (0, 8), "out_vcf_eg": (0, 8), "out_vco_eg": (0, 8),
    "out_vco1": (-5, 5), "out_vco2": (-5, 5), "out_trigger": (0, 5), "out_velocity": (0, 5), "out_pitch": (-5, 5),
}
NORMALLED = {"in_trigger", "in_velocity", "in_ext_audio", "in_vcf_mod"}


def test_jack_ranges_and_normals_match_the_sources():
    assert {j["id"]: tuple(j["range"]) for j in DATA["jacks"]} == JACK_RANGES
    assert {j["id"] for j in DATA["jacks"] if "normal" in j} == NORMALLED


def test_value_curves_hit_their_ends():
    for c in DATA["controls"]:
        if c["kind"] != "knob":
            continue
        lo, hi = c["panel"]["min"], c["panel"]["max"]
        assert math.isclose(ctl.to_value(c, lo), c["value"]["at_min"], abs_tol=1e-12), c["id"]
        assert math.isclose(ctl.to_value(c, hi), c["value"]["at_max"], rel_tol=1e-9), c["id"]
    by = {c["id"]: c for c in DATA["controls"]}
    assert math.isclose(ctl.to_value(by["vco1_freq"], 5), 261.6, rel_tol=1e-3)  # C4 at noon (D-058)
    assert ctl.to_value(by["vco1_eg_amount"], 5) == 0.0  # bipolar, noon = 0


def test_patch_model_generates():
    inst = instruments.layout("kettle", "Kettle")
    out = gen_patch.outputs(inst)
    init = json.loads(out[inst.init_patch])
    assert init["format"] == "kettle-patch"
    assert len(init["params"]) == sum(c["scope"] == "patch" for c in DATA["controls"])
    assert '"trigger" => SetResult::Trigger,' in out[inst.params_rs]
