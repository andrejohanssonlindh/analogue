# CLAUDE.md — standing rules for this repo

Project: analog instruments in the browser, built from a shared kit.
- **Repo map: `docs/MAP.md`.** What is where, how the layers connect, and where to change what. Start there before adding a feature.
- Instruments: **Fivefold** (a Prophet-5 rev3 emulation; `PLAN.md`, `spec/SPEC.md`), then Kettle, Skillet, Colander and Whisk, and Curdle, a swarm synth of our own (`docs/instruments/<id>/PLAN.md`, `spec/<id>/`).
- The desk (instruments and pedals on one surface; pedals after the user's FXboard, reading copy in `refs/fxboard/`): `docs/desk/PLAN.md`. The old rack is gone (D-181); its parts live in `web/src/desk/`.
- Shared parts and the new-instrument recipe: `docs/kit/README.md`.
- Work queue: `TASKS.md` (its open part: `py -3 tools/tasks.py`).

## Start of a session (and after a context compaction)
1. Run `py -3 tools/tasks.py` (the open tasks only: runnable, waiting, HUMAN, blocked). Read the last 20 lines of `PROGRESS.md`, `BLOCKERS.md` and the `DECISIONS.md` index (or grep it for the task's ID).
2. Read the parts of `docs/MAP.md` the work touches. For work on an instrument, read that instrument's PLAN section for the phase. For kit work, read `docs/kit/README.md`.
3. Pick the first runnable task (open, deps all `[x]`, not `[HUMAN]`); `py -3 tools/tasks.py --show <ID>` prints its full line. Read TASKS.md itself only around that task's section.
4. A new crate, page, pedal, desk module or tool gets its line in `docs/MAP.md` in the same commit; a new kit part gets its line in `docs/kit/README.md`.

## Two kinds of task
- **Model tasks** reproduce a hardware behaviour, such as a filter response, an envelope curve or a tuning error.
  - They need a measurement or test against the SPEC value first.
  - Unknown hardware facts are marked `UNVERIFIED` and settled by a DECISIONS entry. Never invent them.
- **Feature tasks** cover everything else: post-original extras, UI, tooling, kit refactors.
  - They need tests that prove the behaviour, plus one short DECISIONS entry for the design choice when there is a real choice.
  - No SPEC work, no hardware citations.

## Working a task
- Write the test or measurement first, then the implementation.
- While iterating, run only the relevant tests, for example:
  - `cargo test -p <crate>`
  - `.venv/Scripts/python -m pytest <file>`
  - `npm --prefix web run test -- <spec>`
- Run the full `py -3 tools/check.py` (about 4 min) once per commit, not once per task.
  - Related tasks may share one commit and one check run.
  - Commit with the task IDs in the message.
  - Mark them `[x]` and add one PROGRESS line each: `YYYY-MM-DD ID result key-metrics`.
- Size tasks so that one sits on the critical path for about 15–45 minutes of work.
  - Don't split a feature into tasks that can only be tested together.
- Retry budget: 3 substantially different approaches. Then:
  - write the diagnostics to BLOCKERS.md (what was tried, the measured numbers, the error output);
  - mark the task `[!]`;
  - move on.
- New work found mid-task gets a new task ID (e.g. `P5.6a`) with correct deps. Never renumber.

## Hard rules
- Never loosen a threshold in `tests/thresholds.toml`, skip a test or regenerate a golden file without a DECISIONS.md entry. The entry states the measured values, the reason and what was tried first.
  - This rule covers acceptance tests.
  - Test infrastructure is exempt: parallelism, timeouts, moving a test to its own run, seeding of fuzz streams. Note those changes in the commit message.
- Never invent hardware facts. Mark unknown values `UNVERIFIED` in the instrument's SPEC.
- No allocation, locks, logging or I/O inside `process()` paths. The allocation-guard test must stay green.
- All randomness is seeded. Renders must be reproducible.
- Each instrument's `controls.json` is the single source of truth for its parameters. UI and patch model are generated from it.
- Kit code (`crates/kit`, `crates/dsp`, `web/src/kit`) names no instrument. A difference between instruments becomes an option or a variant, never a branch on the instrument id.
- No trademarked product or maker names or logos in product names, UI text or artwork. That means no "Prophet", "Sequential", "Moog", "DFAM", "Behringer" or similar.
  - Panel layout may follow an original.
  - The styling is our own.
- Do not commit files from `refs/` (manuals, datasheets). They are gitignored.

## Human tasks
- For `[HUMAN]` tasks:
  - prepare everything the user needs (audition page, instructions in the task line);
  - then continue with other runnable work. Do not wait.
- Stop only when no runnable non-HUMAN task remains. Then write a short summary at the top of PROGRESS.md:
  - what is done;
  - what is blocked;
  - which HUMAN tasks are waiting.

## Phase ends
- Run the `verifier` subagent once per phase. Give it:
  - the base commit;
  - the mode: hardware or feature.
- It reuses `reports/check-summary.txt` when that matches HEAD.
- Mark the sign-off `[x]` on PASS.
  - Only blocking findings fail a phase.
  - Non-blocking findings become follow-up tasks; they do not trigger a re-run.
- A re-run after fixes checks only the failed items.

## DECISIONS.md entry format
```
## D-### Title (task ID, date)
Options considered: ...
Evidence: measured numbers / plots in reports/...
Choice and reason: ...
```
Feature decisions may be three lines.

## Commands
- Python: use `py -3` (the launcher; plain `py` follows `#!/usr/bin/env python3` shebangs to a broken Store alias). `python`/`python3` are not on PATH; inside an activated venv, `python` works.
- Python env: `py -3 -m venv .venv` then `.venv/Scripts/python -m pip install -r requirements.txt`; analysis code and pytest run with `.venv/Scripts/python`.
- All checks: `py -3 tools/check.py`. pytest runs one process per test file in parallel; `cargo test` uses opt-level 2.
- Render: `cargo run -p render --release -- --patch <json> --events <json> --out <wav>` (options: `--instrument <id>` (default fivefold), `--sample-rate`, `--seed`, `--settle-s`, `--dump-patch`, `--setting name=value` and the shorthands `--voices`, `--slop`, `--quality`, `--stepped`, `--velocity`, `--a4`; patch = versioned format, e.g. spec/init_patch.json; events: `note_on`, `note_off`, `set` (any control id), `action` (button id), `retune` and `midi` (a real-time status byte: 248 clock, 250 start, 251 continue, 252 stop))
- Instruments and their paths: `tools/instruments.py` (gen_patch, build_wasm, fuzz and parity take `--instrument <id>`); `ENGINES` are those with an engine (an instrument whose engine is still being built has `engine=False`: gen_patch only)
- Patch model: after editing an instrument's controls.json run `py -3 tools/gen_patch.py [--instrument <id>]` (for Fivefold: crates/engine/src/params.rs, spec/init_patch.json, web/src/instruments/fivefold/controls.generated.ts; a test fails if they are stale)
- Web dev server: `npm --prefix web run dev` (lander at `/`, Fivefold at `/fivefold/`, Kettle at `/kettle/`, Skillet at `/skillet/`, Colander at `/colander/`, Whisk at `/whisk/`, Curdle at `/curdle/`, the desk at `/desk/`, the manuals at `/manual/`)
- Desk pedals: `PEDALS` in tools/instruments.py (spec/pedals/<id>/controls.json with a `pedal` block and a `bypass` footswitch; crates/pedals/src/<id>/; web/src/pedals/); gen_patch and build_wasm take them like instruments (`--instrument <id>`); each is pedals-wasm built with `--no-default-features --features <id>` into web/public/wasm/pedal-<id>.wasm; no renders or fuzzing (their tests are in crates/pedals)
- Panel-only instruments (no engine yet): `PREVIEWS` in tools/instruments.py; spec/<id>/controls.json in the preview form (spec/preview.schema.json); gen_patch writes only their web table
- WASM build: `py -3 tools/build_wasm.py [--instrument <id>]` (cargo build of each instrument's WASM crate, `--target wasm32-unknown-unknown --profile wasm-release`, SIMD via .cargo/config.toml, copied to web/public/wasm/<id>.wasm); report: `.venv/Scripts/python tools/wasm_report.py target/wasm32-unknown-unknown/wasm-release/wasm.wasm`
- Filter audition renders (web/public/audition/filter/): `.venv/Scripts/python tools/filter_audition.py`
- Factory renders and loudness report: `.venv/Scripts/python tools/render_presets.py [--instrument <id>]` (banks: presets/index.json for Fivefold, presets/kettle/index.json, presets/skillet/index.json (written by `py -3 tools/skillet_bank.py`), presets/colander/index.json (written by `py -3 tools/colander_bank.py`), presets/whisk/index.json (written by `py -3 tools/whisk_bank.py`), presets/curdle/index.json (written by `py -3 tools/curdle_bank.py`); loudness of stereo renders sums both channels; reports/presets.json, reports/presets-<id>.json)
- Listening page renders (web/public/audition/presets/ and web/public/audition/kettle/, gitignored; check.py and CI run it): `.venv/Scripts/python tools/build_audition.py` (pages: web/audition/index.html, web/kettle/listen/index.html, web/skillet/listen/index.html, web/colander/listen/index.html, web/whisk/listen/index.html, web/curdle/listen/index.html)
- WASM real-time factor, alone (check.py step web-cpu): `npm --prefix web run test:cpu`
- Web tests: `npm --prefix web run test` (first time: `npm --prefix web ci` and `cd web; npx playwright install chromium webkit`)
- Open tasks: `py -3 tools/tasks.py` (runnable / waiting on deps / HUMAN / blocked, with sections; same parser as the stop hook); `--show <ID> ...` prints full task lines
(Update this list when commands change.)
