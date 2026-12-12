"""K1.1a: Kettle's facts checked against the original's manual (KM, refs/kettle/, 2026-12-12).
What the manual settles is cited and no longer UNVERIFIED; what it does not state stays
UNVERIFIED with the check noted; every jack and the controls it describes cite KM, and
the values Kettle uses match the manual's numbers."""

import json
import re
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
SPEC = (ROOT / "spec" / "kettle" / "SPEC.md").read_text(encoding="utf-8")
DATA = json.loads((ROOT / "spec" / "kettle" / "controls.json").read_text(encoding="utf-8"))
CTL = {c["id"]: c for c in DATA["controls"]}
# The clone's additions: not in the original's manual.
CLONE = {"noise_pink", "clock_scale"}


def unverified_rows() -> list[str]:
    table = SPEC.split("## 5. UNVERIFIED list", 1)[1]
    return [ln.split("|")[1].strip() for ln in table.splitlines() if ln.startswith("| ") and "---" not in ln][1:]


def test_settled_items_left_the_unverified_list():
    rows = unverified_rows()
    assert not any("without a stated normal" in r for r in rows), rows
    assert not any("VCO/VCF attack" in r for r in rows), rows
    assert "The rest are summing CV inputs with nothing normalled" in SPEC
    assert "UNVERIFIED; it is checked in K4.1" not in SPEC


def test_everything_from_the_original_cites_the_manual():
    for c in DATA["controls"]:
        if c["id"] not in CLONE:
            assert "KM" in c["sources"], c["id"]
    for j in DATA["jacks"]:
        assert "KM" in j["sources"], j["id"]


def test_values_match_the_manual_numbers():
    # KM p.18 cutoff 20 Hz-20 kHz; p.23 tempo 0.7-700 Hz; p.19 VCF decay 10 ms-10 s;
    # p.22 pitch knobs about ±5 V (±60 semitones at 1 V/oct) and velocity 0-5 V.
    v = lambda i: (CTL[i]["value"]["at_min"], CTL[i]["value"]["at_max"])  # noqa: E731
    assert v("vcf_cutoff") == (20.0, 20000.0)
    assert v("tempo") == (0.7, 700.0)
    assert v("vcf_decay") == (0.01, 10.0)
    assert v("pitch_1") == (-60.0, 60.0)
    # p.24-29: jack ranges.
    ranges = {j["id"]: j["range"] for j in DATA["jacks"]}
    for jid in ("in_vca_cv", "in_noise_level", "in_fm_amount", "out_vca_eg", "out_vcf_eg", "out_vco_eg"):
        assert ranges[jid] == [0, 8], jid
    for jid in ("in_velocity", "in_trigger", "in_run_stop", "in_adv_clock", "out_trigger", "out_velocity"):
        assert ranges[jid] == [0, 5], jid
    for jid in ("in_vca_decay", "in_vcf_decay", "in_vco_decay", "in_vcf_mod", "in_vco1_cv", "in_vco2_cv",
                "in_tempo", "out_vca", "out_vco1", "out_vco2", "out_pitch"):
        assert ranges[jid] == [-5, 5], jid
    # p.29: the trigger out pulse is about 1 ms; p.20: the VCO and VCF EGs attack in 1 ms.
    jacks_rs = (ROOT / "crates" / "kettle" / "src" / "jacks.rs").read_text(encoding="utf-8")
    lib_rs = (ROOT / "crates" / "kettle" / "src" / "lib.rs").read_text(encoding="utf-8")
    assert re.search(r"TRIGGER_OUT_S: f32 = 0\.001;", jacks_rs)
    assert re.search(r"EG_ATTACK_S: f32 = 0\.001;", lib_rs)


def test_decision_recorded():
    assert "## D-076 " in (ROOT / "DECISIONS.md").read_text(encoding="utf-8")
