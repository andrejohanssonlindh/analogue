"""MAN.1: the user manuals in docs/manuals/.

- every manual exists and docs/manuals/README.md links it;
- each instrument manual has its four standard sections;
- no manual contains a protected product or maker name;
- every bold ALL-CAPS term in an instrument manual is a panel label of that instrument
  (a control label/legend, lever label, hold label, section label or jack label/legend in
  its controls.json), or is in the short ALLOWED set below.
"""

import json
import re
from pathlib import Path

import pytest

ROOT = Path(__file__).resolve().parents[2]
MANUALS = ROOT / "docs" / "manuals"
INSTRUMENTS = {
    "fivefold": ROOT / "spec" / "controls.json",
    "kettle": ROOT / "spec" / "kettle" / "controls.json",
    "skillet": ROOT / "spec" / "skillet" / "controls.json",
    "colander": ROOT / "spec" / "colander" / "controls.json",
    "whisk": ROOT / "spec" / "whisk" / "controls.json",
    "curdle": ROOT / "spec" / "curdle" / "controls.json",
}
ALL = [*INSTRUMENTS, "recipe"]
PROTECTED = (
    "prophet", "sequential", "moog", "behringer", "dfam", "mother-32", "subharmonicon",
    "labyrinth", "elektron", "digitakt", "octatrack", "syntakt", "rytm", "electron",
)
BOLD_CAPS = re.compile(r"\*\*([A-Z0-9][A-Z0-9 &/+.\-]*[A-Z0-9])\*\*")

# Bold caps that are not panel labels (keyboard keys, protocol names, transport words).
ALLOWED = {
    "MIDI",  # the protocol
    "IN", "OUT",  # direction of a connection, not a jack label
    "PLAY", "STOP", "REC",  # transport words as the desk and computer keyboard name them
}


def norm(s: str) -> str:
    return re.sub(r"\s+", " ", s.strip().upper())


def labels(path: Path) -> set[str]:
    d = json.loads(path.read_text(encoding="utf-8"))
    out: set[str] = set()

    def walk(o, key=None):
        if isinstance(o, dict):
            for k, v in o.items():
                if k in ("label", "legend") and isinstance(v, str):
                    out.add(norm(v))
                elif k == "labels" and isinstance(v, list):
                    out.update(norm(x) for x in v if isinstance(x, str))
                else:
                    walk(v, k)
        elif isinstance(o, list):
            for v in o:
                walk(v, key)

    for part in ("sections", "controls", "jacks"):
        walk(d.get(part, []))
    return out


def test_manuals_exist_and_are_indexed():
    readme = (MANUALS / "README.md").read_text(encoding="utf-8")
    for i in ALL:
        assert (MANUALS / f"{i}.md").is_file(), i
        assert f"{i}.md" in readme, f"README.md does not link {i}.md"


@pytest.mark.parametrize("inst", list(INSTRUMENTS))
def test_standard_sections(inst):
    text = (MANUALS / f"{inst}.md").read_text(encoding="utf-8")
    heads = [h.lower() for h in re.findall(r"^## (.+)$", text, re.M)]
    for want in ("what it is", "quick start", "on the desk", "troubleshooting"):
        assert any(want in h for h in heads), f"{inst}: no '## ... {want} ...' heading"


def test_no_protected_names():
    for p in sorted(MANUALS.glob("*.md")):
        text = p.read_text(encoding="utf-8")
        for name in PROTECTED:
            m = re.search(rf"(?<![\w-]){re.escape(name)}(?![\w-])", text, re.I)
            assert not m, f"{p.name}: protected name {name!r}"


@pytest.mark.parametrize("inst", list(INSTRUMENTS))
def test_bold_caps_are_panel_labels(inst):
    known = labels(INSTRUMENTS[inst])
    text = (MANUALS / f"{inst}.md").read_text(encoding="utf-8")
    bad = sorted({norm(t) for t in BOLD_CAPS.findall(text)} - known - ALLOWED)
    assert not bad, f"{inst}: bold caps that are no panel label: {bad}"
