# analogue

Analog instruments and effect pedals in the browser, built from a shared kit: Rust DSP
compiled to WASM, played through an AudioWorklet, with panels generated from each
instrument's `controls.json`.

- Instruments: Fivefold (5-voice polysynth), Kettle, Skillet, Colander, Whisk.
- The desk: instruments and 12 pedals on one surface, with CV and audio cables, a transport,
  scenes and a sample library.

Where to look:
- `docs/MAP.md`: the repo map (what is where, how it connects, where to change what).
- `CLAUDE.md`: the rules and commands for working here.
- `docs/kit/README.md`: the shared kit and the new-instrument recipe.
- `TASKS.md` (open part: `py -3 tools/tasks.py`), `PROGRESS.md`, `DECISIONS.md`, `BLOCKERS.md`.

Run it: `npm --prefix web ci`, `py -3 tools/build_wasm.py`, `npm --prefix web run dev`, then
open http://localhost:5173/ (the desk is at `/desk/`). All checks: `py -3 tools/check.py`.

## Unattended runs

The repo started from a starter kit (`fivefold-starter-kit.zip`) that drives Claude Code
through `TASKS.md` unattended:
- `.claude/hooks/stop_gate.py` (registered in `.claude/settings.json`) keeps the run going
  while a runnable task remains.
- `.claude/agents/verifier.md` is the independent phase sign-off.
- Pause: create `.claude/state/PAUSE`; delete it to resume.
- Safety cap: 300 continuations (`STOP_GATE_CAP`).
- `[HUMAN]` tasks never block other work; mark them `[x]` when done.
