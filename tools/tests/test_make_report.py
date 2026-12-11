"""P14.3: REPORT.md is generated from the repository's records and must be current."""
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]


def test_report_is_current():
    r = subprocess.run([sys.executable, str(ROOT / "tools" / "make_report.py"), "--check"], cwd=ROOT,
                       capture_output=True, text=True)
    assert r.returncode == 0, r.stdout + r.stderr


def test_report_has_every_section_and_decision():
    text = (ROOT / "REPORT.md").read_text(encoding="utf-8")
    for h in ("## 1. Summary", "## 2. What was built", "## 3. Metrics against thresholds", "## 4. Decisions",
              "## 5. Open items", "## 6. Known differences from the hardware", "## 7. Reproduce"):
        assert h in text, h
    decisions = (ROOT / "DECISIONS.md").read_text(encoding="utf-8")
    import re
    for did in re.findall(r"^## (D-\d{3}) ", decisions, re.M):
        assert f"| {did} |" in text, did
    for png in re.findall(r"\]\((reports/report/[^)]+\.png)\)", text):
        assert (ROOT / png).is_file(), png
