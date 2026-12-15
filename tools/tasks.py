"""The open part of TASKS.md, for the start of a session (M5).

TASKS.md keeps every task ever written (hundreds of done ones). This prints only what is
open, grouped as the stop hook sees it: runnable (open, not HUMAN, every dep done),
waiting on deps (with the deps not yet done), HUMAN, and blocked [!]. Each with its
TASKS.md section. The parser is the stop hook's (.claude/hooks/stop_gate.py), so the two
always agree on what is runnable.

  py -3 tools/tasks.py              open tasks by state
  py -3 tools/tasks.py --show ID…   the full TASKS.md lines of those tasks
"""

from __future__ import annotations

import argparse
import importlib.util
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
TASKS = ROOT / "TASKS.md"

_spec = importlib.util.spec_from_file_location("stop_gate", ROOT / ".claude" / "hooks" / "stop_gate.py")
assert _spec and _spec.loader
stop_gate = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(stop_gate)

LINE_RE = re.compile(r"^- \[[ xX!]\] (\S+) ")


def _sections(text: str) -> dict[str, str]:
    """Task id -> the `## ` heading it sits under."""
    out: dict[str, str] = {}
    section = ""
    for line in text.splitlines():
        if line.startswith("## "):
            section = line[3:].strip()
        elif m := LINE_RE.match(line.strip()):
            out[m.group(1)] = section
    return out


def groups(text: str) -> dict:
    tasks = stop_gate.parse_tasks(text)
    sections = _sections(text)
    done = {t["id"] for t in tasks if t["status"] == "done"}
    g: dict = {"runnable": [], "waiting": [], "human": [], "blocked": []}
    for t in tasks:
        t = dict(t, section=sections.get(t["id"], ""), title=t["title"].replace(" [HUMAN]", "").strip())
        if t["status"] == "blocked":
            g["blocked"].append(t)
        elif t["status"] != "open":
            continue
        elif t["human"]:
            g["human"].append(t)
        elif unmet := [d for d in t["deps"] if d not in done]:
            g["waiting"].append(dict(t, unmet=unmet))
        else:
            g["runnable"].append(t)
    g["done"], g["total"] = len(done), len(tasks)
    return g


def _short(s: str, n: int = 110) -> str:
    return s if len(s) <= n else s[: n - 1] + "…"


def report(g: dict) -> str:
    out = [f"TASKS.md: {g['done']} of {g['total']} done."]

    def block(title: str, items: list, extra=lambda t: "") -> None:
        out.append("")
        out.append(f"{title} ({len(items)}):")
        if not items:
            out.append("  (none)")
        for t in items:
            out.append(f"  {t['id']}  {_short(t['title'])}{extra(t)}")
            out.append(f"      in: {t['section']}")

    block("Runnable", g["runnable"])
    block("Waiting on deps", g["waiting"], lambda t: f"  [waits on {', '.join(t['unmet'])}]")
    block("HUMAN (the user's)", g["human"])
    block("Blocked [!] (see BLOCKERS.md)", g["blocked"])
    out.append("")
    out.append("Full lines: py -3 tools/tasks.py --show <ID> ...")
    return "\n".join(out)


def show(text: str, ids: list[str]) -> list[str]:
    lines = {}
    for line in text.splitlines():
        if m := LINE_RE.match(line.strip()):
            lines.setdefault(m.group(1), line.strip())
    return [lines.get(i, f"{i}: not found") for i in ids]


def main(argv: list[str] | None = None) -> int:
    ap = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    ap.add_argument("--show", nargs="+", metavar="ID", help="print these tasks' full lines")
    args = ap.parse_args(argv)
    if hasattr(sys.stdout, "reconfigure"):
        sys.stdout.reconfigure(encoding="utf-8", errors="replace")
    text = TASKS.read_text(encoding="utf-8")
    print("\n".join(show(text, args.show)) if args.show else report(groups(text)))
    return 0


if __name__ == "__main__":
    sys.exit(main())
