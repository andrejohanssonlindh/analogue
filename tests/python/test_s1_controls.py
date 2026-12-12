"""S1.5: spec/skillet/controls.json against spec/skillet/SPEC.md. Every jack of the §3
table is in controls.json with its direction, a range that is the table's, and the
table's normal; every UNVERIFIED value cites a DECISIONS entry that SPEC §5 names; every
source resolves to spec/skillet/sources.md."""

import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools"))
import controls as ctl  # noqa: E402

SK = ROOT / "spec" / "skillet"
DATA = json.loads((SK / "controls.json").read_text(encoding="utf-8"))
SPEC = (SK / "SPEC.md").read_text(encoding="utf-8")


def norm(s: str) -> str:
    return re.sub(r"[^A-Z0-9]", "", s.upper())


def table3() -> list[tuple[str, str, str, str]]:
    sec = SPEC[SPEC.index("## 3. Patch bay"):SPEC.index("### 3.1")]
    rows = re.findall(r"(?m)^\|\s*([^|]+?)\s*\|\s*(in|out)\s*\|\s*([^|]*?)\s*\|\s*([^|]*?)\s*\|", sec)
    return [(n.strip(), d, r.strip(), f.strip()) for n, d, r, f in rows]


def spec_range(text: str) -> tuple[float, float] | None:
    """The table's range text as volts; None where the manual states none."""
    t = text.replace("−", "-")
    if "not stated" in t:
        return None
    if "p-p" in t:  # 10 V peak to peak, centred
        v = float(re.search(r"([\d.]+) V p-p", t).group(1))
        return -v / 2, v / 2
    lo, hi = [], []
    for a, b in re.findall(r"([-+]?[\d.]+)\.\.([-+]?[\d.]+)", t):
        lo.append(float(a))
        hi.append(float(b))
    for x in re.findall(r"±([\d.]+)", t):
        lo.append(-float(x))
        hi.append(float(x))
    if not lo and ("gate" in t or re.fullmatch(r"\+5 V", t)):
        return 0.0, 5.0
    return (min(lo), max(hi)) if lo else None


def test_every_jack_of_spec_3_is_in_controls_json_with_its_range_and_normal():
    jacks = {(norm(j["label"]), j["direction"]): j for j in DATA["jacks"]}
    rows = table3()
    assert len(rows) == 32 == len(DATA["jacks"])
    for name, d, rng, func in rows:
        key = (norm(name), d)
        assert key in jacks, f"SPEC §3 jack {name} ({d}) not in controls.json"
        j = jacks[key]
        want = spec_range(rng)
        if want is not None:
            assert tuple(j["range"]) == want, f"{name}: {j['range']} vs SPEC {rng}"
        else:
            # The manual gives no range: the value is ours, so it is UNVERIFIED and settled
            # by a decision that SPEC §5 names.
            notes = j.get("notes", "")
            assert "states no range" in notes and "UNVERIFIED" in notes, (name, notes)
            d = re.search(r"D-\d{3}", notes)
            assert d and d.group(0) in SPEC[SPEC.index("## 5."):], (name, notes)
        if func.startswith("normal:"):
            normal = func.split(";")[0].removeprefix("normal:").strip().replace("+5 V nominal", "+5 V")
            assert j.get("normal"), f"{name}: SPEC names a normal ({normal})"
            assert norm(normal.split()[0]) in norm(j["normal"]) or norm(j["normal"]) in norm(normal), (name, normal, j["normal"])
        else:
            assert not j.get("normal"), f"{name}: no normal in SPEC §3"


def test_every_unverified_value_cites_a_decision_that_spec_5_names():
    sec5 = SPEC[SPEC.index("## 5. UNVERIFIED list"):]
    named = set(re.findall(r"D-\d{3}", sec5))
    unverified = [c for c in DATA["controls"] if c.get("unverified")]
    assert unverified
    for c in unverified:
        assert c.get("decision") in named, f"{c['id']}: {c.get('decision')} not in SPEC §5"
    dec = (ROOT / "DECISIONS.md").read_text(encoding="utf-8")
    for d in named:
        assert re.search(rf"(?m)^## {d} ", dec), d


def test_sources_resolve():
    errors = ctl.validate(DATA, SK / "sources.md", program_slots=False)
    assert not errors, "\n".join(errors)
    for j in DATA["jacks"]:
        assert j["sources"] and all(s.split()[0] in ("SM", "SS") for s in j["sources"]), j["id"]
