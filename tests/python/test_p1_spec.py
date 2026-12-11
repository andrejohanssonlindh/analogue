"""P1.2-P1.6: SPEC.md structure and citation lint.

Acceptance for the SPEC tasks is "section complete, every claim cites a source or a
DECISIONS entry". This test checks it mechanically:
- the required sections exist;
- every bullet and table row in the hardware sections carries a citation: a source ID
  from spec/sources.md ([S2 2-8], [SD431], [S3 2-5], [S5 p3], ...) or a DECISIONS entry
  ([D-005]);
- every source ID and every D-### cited actually exists;
- every UNVERIFIED marker names the DECISIONS entry that resolves it.
"""

import re
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
SPEC = ROOT / "spec" / "SPEC.md"
SOURCES = ROOT / "spec" / "sources.md"
DECISIONS = ROOT / "DECISIONS.md"

REQUIRED = {
    "P1.2": "## 2. Voice signal flow and CV routing",
    "P1.3": "## 3. Oscillators",
    "P1.4": "## 4. Filter",
    "P1.5": "## 5. Envelopes, VCAs, mixer, noise and output",
    "P1.6": "## 6. Digital side",
}

# Schematic sheet numbers are sub-references of S1/S2 (section 3 of the manual).
SHEETS = {"SD131", "SD231", "SD232", "SD331", "SD332", "SD333", "SD334", "SD430",
          "SD431", "SD432", "SD433", "SD434", "SD435", "SD531",
          "SD341", "SD342", "SD351", "SD352", "SD354", "SD541"}
CITE = re.compile(r"\[((?:S\d+b?|L\d+|R\d+|SD\d{3}|D-\d{3})[^\]]*)\]")


def _sections(text):
    parts = re.split(r"(?m)^(## .+)$", text)
    return {parts[i].strip(): parts[i + 1] for i in range(1, len(parts) - 1, 2)}


def _claim_lines(body):
    """Bullets (joined with their indented continuation lines) and table body rows."""
    items, cur = [], None
    for line in body.splitlines():
        s = line.strip()
        if s.startswith(("- ", "* ")):
            cur = [s]
            items.append(cur)
        elif s.startswith("|"):
            cur = None
            if not re.match(r"^\|[\s|:-]+\|$", s):
                items.append([s])
        elif cur is not None and line.startswith("  ") and s:
            cur.append(s)
        else:
            cur = None
    return [" ".join(i) for i in items]


def _source_ids():
    return set(re.findall(r"(?m)^\| (S\d+b?|L\d+|R\d+) \|", SOURCES.read_text(encoding="utf-8")))


def _decision_ids():
    return set(re.findall(r"(?m)^## (D-\d{3}) ", DECISIONS.read_text(encoding="utf-8")))


def test_required_sections_exist():
    secs = _sections(SPEC.read_text(encoding="utf-8"))
    missing = [f"{task}: {head}" for task, head in REQUIRED.items() if head not in secs]
    assert not missing, missing


def test_every_claim_line_cites_a_source():
    secs = _sections(SPEC.read_text(encoding="utf-8"))
    bad = []
    for head in REQUIRED.values():
        body = secs.get(head, "")
        claims = list(_claim_lines(body))
        assert len(claims) >= 8, f"{head}: only {len(claims)} claim lines"
        first_row = True
        for line in claims:
            if line.startswith("|") and first_row:  # table header row
                first_row = False
                continue
            if not CITE.search(line):
                bad.append(f"{head[:20]}: {line[:90]}")
    assert not bad, "uncited lines:\n" + "\n".join(bad)


def test_cited_ids_exist():
    text = SPEC.read_text(encoding="utf-8")
    sources, decisions = _source_ids(), _decision_ids()
    unknown = set()
    for inner in CITE.findall(text):
        for ref in re.split(r"[;,]\s*", inner):
            key = ref.split()[0]
            if key.startswith("D-"):
                if key not in decisions:
                    unknown.add(key)
            elif key.startswith("SD"):
                if key not in SHEETS:
                    unknown.add(key)
            elif re.match(r"^(S\d+b?|L\d+|R\d+)$", key) and key not in sources:
                unknown.add(key)
    assert not unknown, sorted(unknown)


def test_unverified_items_name_a_decision():
    secs = _sections(SPEC.read_text(encoding="utf-8"))
    bad = []
    for head, body in secs.items():
        for item in _claim_lines(body):
            if "UNVERIFIED" in item and not re.search(r"\[[^\]]*D-\d{3}", item):
                bad.append(item[:100])
    assert not bad, bad
