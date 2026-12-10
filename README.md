# Starter kit — how to use

1. Create an empty folder for the project and `git init` it.
2. Copy in `PLAN.md`, `TASKS.md`, `CLAUDE.md`.
3. Copy the `dot-claude` folder in and **rename it to `.claude`**. It contains:
   - `settings.json` — registers the Stop hook
   - `hooks/stop_gate.py` — keeps the run going while runnable tasks remain
   - `agents/verifier.md` — the independent phase-sign-off subagent
4. Windows: if `python3` isn't on your PATH, change the command in `.claude/settings.json` to `python` or `py`.
5. Install beforehand (saves the agent fighting installers): Rust (rustup), Node LTS, Python 3.11+, Git. Optional: ngspice.
6. Start Claude Code in the folder and give it one instruction:
   > Read CLAUDE.md and PLAN.md, then work through TASKS.md until nothing runnable remains.
7. Permissions: an unattended run needs file edits and commands such as cargo, npm, npx, python and git to go through without prompts. Configure that in Claude Code's permission settings before starting, at whatever level you're comfortable with.

Controls during the run:
- Pause: create the file `.claude/state/PAUSE`. The hook then lets Claude stop at its next stopping point. Delete the file to resume.
- Safety cap: the hook stops forcing continuation after 300 continuations (`STOP_GATE_CAP` environment variable changes it).
- Human tasks (`[HUMAN]` in TASKS.md) never block other work. When you've done one, mark it `[x]`.
