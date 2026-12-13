"""W1.1/W1.2: Whisk's SPEC §5 rows are settled by DECISIONS entries: rows 1–21 (voice)
by D-116, rows 22–36 (sequencer, clock, MIDI) by D-117; every entry a row names exists
in the DECISIONS index."""

import re
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
SPEC = (ROOT / "spec" / "whisk" / "SPEC.md").read_text(encoding="utf-8")
DECISIONS = (ROOT / "DECISIONS.md").read_text(encoding="utf-8")
ROW = re.compile(r"^\| (\d+) \| .* \| (D-\d{3}(?:, D-\d{3})*) \|$", re.M)


def settled() -> dict[int, list[str]]:
    return {int(m.group(1)): m.group(2).split(", ") for m in ROW.finditer(SPEC)}


def test_voice_rows_are_settled_by_d116():
    rows = settled()
    missing = [n for n in range(1, 22) if "D-116" not in rows.get(n, [])]
    assert not missing, f"SPEC §5 rows not settled by D-116: {missing}"


def test_named_entries_exist():
    for n, entries in settled().items():
        for d in entries:
            assert re.search(rf"^- {d} ", DECISIONS, re.M) and f"## {d} " in DECISIONS, (n, d)


def test_sequencer_rows_are_settled_by_d117():
    rows = settled()
    missing = [n for n in range(22, 37) if "D-117" not in rows.get(n, [])]
    assert not missing, f"SPEC §5 rows not settled by D-117: {missing}"
