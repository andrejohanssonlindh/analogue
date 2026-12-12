"""spec/controls.json helpers: semantic validation, knob-to-value mapping, quantisation.

controls.json is the single source of truth for parameters (CLAUDE.md). The UI generator
and the patch model read it; this module holds the rules both rely on.

Knob mapping: a knob control has a panel range (dial units, 0-10 on the hardware) and a
`value` block giving the physical value at the two ends of the dial and the curve between
them:
- linear:  v = at_min + (at_max - at_min) * t
- exp:     v = at_min * (at_max / at_min) ** t          (geometric, ends same sign)
- stepped: v = round(at_min + (at_max - at_min) * t)    (integer steps, e.g. semitones)
with t = (k - panel.min) / (panel.max - panel.min).

Quantisation: `resolution.stored_levels` is the number of codes the hardware stores for the
knob (121 for rev 3 pots, D-007); `null` means continuous (analog pots that the computer
does not read).

Usage: python tools/controls.py [path]  -> prints validation errors, exit 1 if any.
"""

from __future__ import annotations

import json
import math
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
SHEETS = {"SD131", "SD231", "SD232", "SD331", "SD332", "SD333", "SD334", "SD430",
          "SD431", "SD432", "SD433", "SD434", "SD435", "SD531",
          "SD341", "SD342", "SD351", "SD352", "SD354", "SD541"}


def _t(c: dict, k: float) -> float:
    p = c["panel"]
    return (k - p["min"]) / (p["max"] - p["min"])


def to_value(c: dict, k: float) -> float:
    """Physical value of knob `c` at dial position `k` (no quantisation)."""
    v, t = c["value"], _t(c, k)
    a, b = v["at_min"], v["at_max"]
    if v["curve"] == "linear":
        return a + (b - a) * t
    if v["curve"] == "exp":
        return a * (b / a) ** t
    if v["curve"] == "stepped":
        return float(math.floor(a + (b - a) * t + 0.5))
    raise ValueError(f"{c['id']}: unknown curve {v['curve']}")


def quantise(c: dict, k: float) -> float:
    """Dial position snapped to the stored resolution (identity if continuous)."""
    levels = (c.get("resolution") or {}).get("stored_levels")
    if not levels:
        return k
    p = c["panel"]
    code = math.floor(_t(c, k) * (levels - 1) + 0.5)
    code = min(max(code, 0), levels - 1)
    return p["min"] + code * (p["max"] - p["min"]) / (levels - 1)


def _known_refs() -> tuple[set, set]:
    src = (ROOT / "spec" / "sources.md").read_text(encoding="utf-8")
    sources = set(re.findall(r"(?m)^\| (S\d+b?|L\d+|R\d+) \|", src))
    dec = (ROOT / "DECISIONS.md").read_text(encoding="utf-8")
    decisions = set(re.findall(r"(?m)^## (D-\d{3}) ", dec))
    return sources, decisions


def validate(data: dict) -> list[str]:
    sources, decisions = _known_refs()
    errors: list[str] = []
    sections = {s["id"] for s in data.get("sections", [])}
    extended = {s["id"] for s in data.get("sections", []) if s.get("extended")}
    seen: set[str] = set()
    slots: dict[tuple, str] = {}
    for c in data.get("controls", []):
        cid = c.get("id", "?")
        if cid in seen:
            errors.append(f"duplicate id {cid}")
        seen.add(cid)
        if c.get("section") not in sections:
            errors.append(f"{cid}: unknown section {c.get('section')}")
        # Post-original controls (D-053): only in extended sections, never stored.
        if (c.get("scope") == "extended") != (c.get("section") in extended):
            errors.append(f"{cid}: scope extended exactly when its section is extended")
        if c.get("scope") == "extended" and c.get("programmable"):
            errors.append(f"{cid}: extended controls are not programmable")
        for ref in c.get("sources", []):
            key = ref.split()[0]
            ok = (key in sources or key in SHEETS or key in decisions)
            if not ok:
                errors.append(f"{cid}: unknown source {ref}")
        dec = c.get("decision")
        if c.get("unverified") and not dec:
            errors.append(f"{cid}: UNVERIFIED without a DECISIONS entry")
        if dec and dec not in decisions:
            errors.append(f"{cid}: decision {dec} not in DECISIONS.md")
        panel = c.get("panel")
        if panel and not panel["min"] <= panel["default"] <= panel["max"]:
            errors.append(f"{cid}: default {panel['default']} outside panel range")
        v = c.get("value", {})
        if v.get("curve") == "exp" and not (v["at_min"] * v["at_max"] > 0):
            errors.append(f"{cid}: exp curve needs non-zero ends of equal sign")
        if c.get("programmable"):
            if c["kind"] == "knob" and not (c.get("resolution") or {}).get("stored_levels"):
                errors.append(f"{cid}: programmable knob without stored_levels")
            prog = c.get("program")
            if not prog:
                errors.append(f"{cid}: programmable without program slot")
            else:
                key = (c["kind"], prog["byte"])
                if key in slots:
                    errors.append(f"{cid}: program slot {key} also used by {slots[key]}")
                slots[key] = cid
    return errors


def main(argv: list[str]) -> int:
    path = Path(argv[1]) if len(argv) > 1 else ROOT / "spec" / "controls.json"
    errors = validate(json.loads(path.read_text(encoding="utf-8")))
    for e in errors:
        print(e)
    print(f"{len(errors)} error(s)")
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
