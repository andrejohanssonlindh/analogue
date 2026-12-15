"""M5: tools/tasks.py, the open-task view of TASKS.md read at the start of a session."""

import re
import subprocess
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import tasks  # noqa: E402

ROOT = Path(__file__).resolve().parents[2]

SAMPLE = """# TASKS

## Phase A — first
- [x] A1 Done thing — passes
- [ ] A2 Next thing (deps: A1) — test green
- [ ] A3 Later thing (deps: A2, H1) — waits
- [!] A4 Stuck thing (deps: A1) — see BLOCKERS

## Phase B — people
- [ ] H1 Listen to it [HUMAN] (deps: A1) — notes in PROGRESS
- [ ] B1 Free thing — no deps
"""


def test_groups_by_state():
    g = tasks.groups(SAMPLE)
    assert [t["id"] for t in g["runnable"]] == ["A2", "B1"]
    assert [t["id"] for t in g["waiting"]] == ["A3"]
    assert g["waiting"][0]["unmet"] == ["A2", "H1"]
    assert [t["id"] for t in g["human"]] == ["H1"]
    assert [t["id"] for t in g["blocked"]] == ["A4"]
    assert (g["done"], g["total"]) == (1, 6)


def test_sections_follow_headings():
    g = tasks.groups(SAMPLE)
    assert g["runnable"][0]["section"] == "Phase A — first"
    assert g["human"][0]["section"] == "Phase B — people"


def test_show_returns_full_lines():
    lines = tasks.show(SAMPLE, ["A3", "nope"])
    assert lines == ["- [ ] A3 Later thing (deps: A2, H1) — waits", "nope: not found"]


def test_report_names_every_open_task():
    text = tasks.report(tasks.groups(SAMPLE))
    for tid in ("A2", "B1", "A3", "H1", "A4"):
        assert re.search(rf"\b{re.escape(tid)}\b", text)
    assert "A1" not in text.split("\n", 1)[1]  # done tasks are counted, not listed


def test_cli_on_the_real_file():
    out = subprocess.run(
        [sys.executable, str(ROOT / "tools" / "tasks.py")],
        capture_output=True, text=True, encoding="utf-8", check=True, cwd=ROOT,
    ).stdout
    text = (ROOT / "TASKS.md").read_text(encoding="utf-8")
    open_ids = re.findall(r"^- \[[ !]\] (\S+)", text, re.M)
    for tid in open_ids:
        assert re.search(rf"\b{re.escape(tid)}\b", out), tid
