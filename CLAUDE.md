# CLAUDE.md — standing rules for this repo

Project: browser emulation of a Prophet-5 rev3. Full plan in `PLAN.md`; work queue in `TASKS.md`.

## Start of every session (and after any context compaction)
1. Read `TASKS.md`, the last 20 lines of `PROGRESS.md`, `BLOCKERS.md`, and the `DECISIONS.md` index.
2. Read the PLAN.md section for the phase you are about to work in.
3. Pick the first open `[ ]` task whose deps are all `[x]` and that is not tagged `[HUMAN]`.

## Working a task
- Write or extend the test/measurement first, then the implementation.
- Done = the task's acceptance criterion passes AND `py -3 tools/check.py` passes. Then:
  mark `[x]` in TASKS.md, append one line to PROGRESS.md (`YYYY-MM-DD ID result key-metrics`), commit with the task ID in the message.
- Retry budget: 3 substantially different approaches. Then write diagnostics (what was tried, measured numbers, error output) to BLOCKERS.md, mark `[!]`, move to the next runnable task.
- New work discovered mid-task: append a new task with a new ID (e.g. `P5.6a`) and correct deps. Never renumber.

## Hard rules
- Never loosen a threshold in `tests/thresholds.toml`, skip a test, or regenerate a golden file without a DECISIONS.md entry stating measured values, reason and what was tried first.
- Never invent hardware facts. Unknown values are marked `UNVERIFIED` in SPEC.md and resolved by a DECISIONS.md entry with a rationale.
- No allocation, locks, logging or I/O inside `process()` paths. The allocation-guard test must stay green.
- All randomness is seeded. Renders must be reproducible.
- `spec/controls.json` is the single source of truth for parameters; UI and patch model are generated from it.
- No "Prophet", "Sequential" or their logos in product name, UI text or artwork. Panel layout may follow the original; styling is our own.
- Do not commit files from `refs/` (manuals, datasheets) — they are gitignored.

## Human tasks
- For `[HUMAN]` tasks: prepare everything the user needs (audition page, instructions in the task line), then continue with other runnable work. Do not wait.
- Stop only when no runnable non-HUMAN task remains. Then write a short summary at the top of PROGRESS.md: what is done, what is blocked, which HUMAN tasks are waiting.

## Phase ends
- Run the `verifier` subagent on the phase. Mark the sign-off task `[x]` only on PASS. On FAIL, add fix tasks for each finding.

## DECISIONS.md entry format
```
## D-### Title (task ID, date)
Options considered: ...
Evidence: measured numbers / plots in reports/...
Choice and reason: ...
```

## Commands
- Python: use `py -3` (the launcher; plain `py` follows `#!/usr/bin/env python3` shebangs to a broken Store alias). `python`/`python3` are not on PATH; inside an activated venv, `python` works.
- Python env: `py -3 -m venv .venv` then `.venv/Scripts/python -m pip install -r requirements.txt`; analysis code and pytest run with `.venv/Scripts/python`.
- All checks: `py -3 tools/check.py`
- Render: `cargo run -p render --release -- --patch <json> --events <json> --out <wav>` (options: `--sample-rate`, `--voices`, `--seed`, `--slop`, `--settle-s`, `--dump-patch`; patch = versioned format, e.g. spec/init_patch.json; events may also be `set` (any control id) and `retune`)
- Patch model: after editing spec/controls.json run `py -3 tools/gen_patch.py` (writes crates/engine/src/params.rs and spec/init_patch.json; a test fails if they are stale)
- Web dev server: `npm --prefix web run dev`
- WASM build: `cargo build -p wasm --target wasm32-unknown-unknown --profile wasm-release` (SIMD via .cargo/config.toml); report: `.venv/Scripts/python tools/wasm_report.py target/wasm32-unknown-unknown/wasm-release/wasm.wasm`
- Filter audition renders (web/public/audition/filter/): `.venv/Scripts/python tools/filter_audition.py`
- Listening page renders (web/public/audition/presets/, gitignored; check.py and CI run it): `.venv/Scripts/python tools/build_audition.py` (page: web/audition/index.html)
- WASM real-time factor, alone (check.py step web-cpu): `npm --prefix web run test:cpu`
- Web tests: `npm --prefix web run test` (first time: `npm --prefix web ci` and `cd web; npx playwright install chromium webkit`)
(Update this list when commands change.)
