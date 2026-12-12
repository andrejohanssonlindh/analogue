#!/usr/bin/env python3
"""Stop hook: keep Claude Code working while runnable tasks remain in TASKS.md.

Blocks the stop (decision=block) and names the next task when there is an open,
non-HUMAN task whose deps are all done. Allows the stop when:
  - no runnable task remains (only done / blocked / HUMAN / waiting-on-deps), or
  - the file .claude/state/PAUSE exists (manual escape hatch), or
  - the continuation cap is reached (safety limit against endless loops), or
  - the same next task was named in a block less than QUIET_S seconds ago: Claude is
    then waiting on background work (a check run, a subagent) that wakes it when done.
    Blocking every turn while it waits only produced empty turns (Phase 15 review).
"""
import json
import os
import re
import sys
import time
from pathlib import Path

CAP = int(os.environ.get("STOP_GATE_CAP", "300"))
QUIET_S = int(os.environ.get("STOP_GATE_QUIET_S", "900"))

TASK_RE = re.compile(r"^- \[( |x|X|!)\] (\S+) (.*)$")
DEPS_RE = re.compile(r"\(deps:\s*([^)]*)\)")


def parse_tasks(text):
    tasks = []
    for line in text.splitlines():
        m = TASK_RE.match(line.strip())
        if not m:
            continue
        mark, tid, rest = m.groups()
        deps_m = DEPS_RE.search(rest)
        deps = [d.strip() for d in deps_m.group(1).split(",") if d.strip()] if deps_m else []
        title = rest.split(" (deps:")[0].split(" — ")[0].strip()
        tasks.append({
            "id": tid,
            "status": {" ": "open", "x": "done", "X": "done", "!": "blocked"}[mark],
            "deps": deps,
            "human": "[HUMAN]" in rest,
            "title": title,
        })
    return tasks


def runnable(tasks):
    done = {t["id"] for t in tasks if t["status"] == "done"}
    return [t for t in tasks
            if t["status"] == "open" and not t["human"] and all(d in done for d in t["deps"])]


def main():
    try:
        json.load(sys.stdin)  # hook input; content not needed beyond validity
    except Exception:
        pass

    root = Path(os.environ.get("CLAUDE_PROJECT_DIR", os.getcwd()))
    state = root / ".claude" / "state"
    state.mkdir(parents=True, exist_ok=True)
    counter = state / "stop_count"

    if (state / "PAUSE").exists():
        return 0

    tasks_file = root / "TASKS.md"
    if not tasks_file.exists():
        return 0
    tasks = parse_tasks(tasks_file.read_text(encoding="utf-8"))
    ready = runnable(tasks)

    if not ready:
        counter.write_text("0")
        return 0

    count = int(counter.read_text() or 0) if counter.exists() else 0
    if count >= CAP:
        print(json.dumps({"systemMessage": f"stop_gate: continuation cap {CAP} reached; allowing stop."}))
        return 0
    counter.write_text(str(count + 1))

    nxt = ready[0]
    last = state / "last_block"
    try:
        last_id, last_t = last.read_text(encoding="utf-8").split("\t")
        if last_id == nxt["id"] and time.time() - float(last_t) < QUIET_S:
            return 0
    except (OSError, ValueError):
        pass
    last.write_text(f"{nxt['id']}\t{time.time()}", encoding="utf-8")
    others = ", ".join(t["id"] for t in ready[1:6])
    reason = (f"Runnable tasks remain in TASKS.md. Next: {nxt['id']} {nxt['title']}."
              + (f" Also runnable: {others}." if others else "")
              + " Follow CLAUDE.md: test first, run tools/check.py, mark [x], log PROGRESS.md, commit."
              + " If this task is stuck after 3 approaches, log it in BLOCKERS.md and mark [!].")
    print(json.dumps({"decision": "block", "reason": reason}))
    return 0


if __name__ == "__main__":
    sys.exit(main())
