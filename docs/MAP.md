# Repo map

Where everything is and how it connects. Read this before adding a feature; it points to
the deeper documents instead of repeating them. Keep it current: a new crate, page,
pedal, desk module or tool gets its line here in the same commit (CLAUDE.md).

## 1. What the project is

Analog instruments and effect pedals in the browser: Rust DSP compiled to WASM, run in
an AudioWorklet, with panels generated from each instrument's `controls.json`.

| Thing | What it is | Plan | Spec | Page |
|---|---|---|---|---|
| Fivefold | 5-voice polysynth (rev3 model) | `PLAN.md` | `spec/SPEC.md`, `spec/controls.json` | `/fivefold/` |
| Kettle | mono percussion voice, 8-step sequencer, patch bay | `docs/instruments/kettle/PLAN.md` | `spec/kettle/` | `/kettle/` |
| Skillet | mono semi-modular, 32-step sequencer, patch bay | `docs/instruments/skillet/PLAN.md` | `spec/skillet/` | `/skillet/` |
| Colander | 2 VCOs + subharmonics, 2×4-step seqs, rhythm dividers | `docs/instruments/colander/PLAN.md` | `spec/colander/` | `/colander/` |
| Whisk | TZFM sine VCO, wavefolder, SVF, 8-bit generative seqs | `docs/instruments/whisk/PLAN.md` | `spec/whisk/` | `/whisk/` |
| Curdle | swarm synth: 4 voices of 32 coupled phase oscillators that lock into tone (post-original, D-204) | `docs/instruments/curdle/PLAN.md` | `spec/curdle/` | `/curdle/` |
| The desk | pan/zoom surface: instruments + pedals, CV and audio cables, transport, scenes, samples | `docs/desk/PLAN.md` | — (feature work) | `/desk/` |
| Pedals (12) | THRU (test), SIEVE, BITCRUSH, CHORUS, REVERB, DELAY, FRAY, TAPE, REEL, TANGLE, SPOOL, CRUMB | `docs/desk/PLAN.md` DK3–DK9 | `spec/pedals/<id>/controls.json`, `spec/pedals/sources.md` | on the desk |

Model vs feature work, hard rules, commands: `CLAUDE.md`. The kit's parts in detail and
the new-instrument recipe: `docs/kit/README.md`. Why things are the way they are:
`DECISIONS.md` (index at the top, `D-###`; grep the index for a task ID or a word).

## 2. How the layers connect

```
spec/<id>/controls.json ──tools/gen_patch.py──► crates/<id>/src/params.rs
   (single source of truth)                  ├► spec/<id>/init_patch.json
                                             └► web/src/instruments/<id>/controls.generated.ts
                                                (pedals: web/src/pedals/<id>/controls.generated.ts)

crates/dsp (blocks) + crates/kit (Instrument trait, seq/clock/patchbay parts)
        └► crates/<id> (engine: impl kit::Instrument)
              ├► crates/render (native CLI: patch + events → WAV + metrics) ─► tools/*.py, tests/python
              └► crates/<id>-wasm (kit::export_wasm!) ──tools/build_wasm.py──► web/public/wasm/<id>.wasm

web/public/wasm/*.wasm ─► web/src/kit/worklet/processor.ts (AudioWorklet, ABI 11)
                          ◄─ web/src/kit/audio/synth.ts (one engine) / host.ts (many: the desk)
web/src/kit/ui/* (panel, patch bay, programs…) ◄─ web/src/instruments/<id>/main.ts ◄─ web/<id>/index.html
web/src/desk/main.ts ─ uses ─► web/src/desk/instruments/<id>.ts (each instrument as a desk item)
                             ► web/src/pedals/index.ts (PEDALS: defs + custom faces)
                             ► web/src/kit/audio/host.ts (EngineHost: all engines in one worklet)
```

The ABI number lives in two places that must agree: `ABI_VERSION` in
`crates/kit/src/instrument_wasm.rs` and `ABI` in `web/src/kit/worklet/processor.ts`.

## 3. Rust (`crates/`)

| Crate | Contents |
|---|---|
| `dsp` | no_std DSP blocks (oscillators, filters, envelopes, VCAs, noise, oversampling, fast math). Table in `docs/kit/README.md` §1. |
| `kit` | instrument-neutral parts: `Instrument` trait, `export_wasm!`, voice alloc, arp, stepseq, midiclock, transport, patchbay, gate, law, quantize, clockdiv, probe. Table in `docs/kit/README.md` §1. |
| `engine` + `wasm` | Fivefold (older paths: `engine`, not `fivefold`). `voice.rs`, `settings.rs`, `tests.rs`. |
| `kettle`, `skillet`, `colander`, `whisk` (+ `-wasm`) | one engine crate per instrument; common files: `params.rs` (generated), `jacks.rs` (patch bay), `map.rs` (panel → volts), `engine.rs`; sequencers in `seq.rs`/`pattern.rs`. |
| `curdle` (+ `-wasm`) | the swarm synth (D-204): `swarm.rs` (32 Kuramoto–Sakaguchi oscillators, mean fields, n:m bonds, von Mises pulses), `engine.rs` (voices, bonds between voices, filter, stereo out), `map.rs`, `indicators.rs` (order, level, every oscillator's phase for the dish); `examples/` probes. |
| `pedals` | every pedal as `src/<id>/mod.rs` implementing `pedals::Pedal`; `Engine<P>` wraps one as a kit `Instrument` (stereo in/out, bypass). Tests in `src/<id>/tests.rs` where present. |
| `pedals-wasm` | one pedal per build, chosen by cargo feature (`--no-default-features --features <id>`) → `pedal-<id>.wasm`. |
| `probe-wasm` | the kit's audio test engine for host tests → `probe.wasm`. |
| `render` | native render CLI (`INSTRUMENTS` in `main.rs`; `patch.rs` reads patch files). |
| `alloc-guard` | test allocator that fails on allocation inside `process()`. |

## 4. Web (`web/`)

| Path | Contents |
|---|---|
| `web/src/kit/` | instrument-neutral host and UI: `audio/` (runtime, synth, host, graph, transport, output, lineup, measure), `worklet/processor.ts`, `ui/` (panel, patchbay, leds, programs, settings, samples, format), `input/` (keyboard, MIDI in/out, notes), `programs/` (patch format, stores, memory), `samples/` (IndexedDB library, WAV), `seq/` (sequencers that run in the desk host: model, step engine, event queue and destination table, worklet core, page client; D-182; the step-order clock that drives another engine's own sequencer, `timer.ts` and `timer-core.ts`, D-197; the song arranger SUPPER plays, `song.ts` and `song-core.ts`, D-202; MIDI out to outside devices, `devices.ts` and `devices-send.ts`, D-189), `audition/`. Table in `docs/kit/README.md` §1. |
| `web/src/instruments/<id>/` | each instrument page: `instrument.ts` (def), `settings.ts`, `main.ts`, `app.css`, `lights.ts` (step LEDs), `listen.ts` (listening page), `controls.generated.ts`. Fivefold also has `audition/`, `dev/`; Skillet `stepgrid.ts`; Curdle `dish.ts` and `dish.css` (the swarms drawn live from the indicators; on its page and, behind a header button, its desk item). |
| `web/src/desk/` | the desk: `main.ts` (surface, Add menu, items, saved state, MIDI routing; the big one), `view.ts` (pan/zoom), `instruments/<id>.ts` (each instrument as a desk item, a `SlotModule`), `modules.ts` (the instruments the Add menu offers), `slot.ts` (the item interface and bay hooks; an item's optional `extra` view, shown by a header button and kept in the saved item, CU1.11), `hook.ts` (the common item hook, DK14.1: what any item can do, its sound, programs, controls as host destinations, notes in and a sound compiled for the host; scenes, sounds over a reload and the sequencers' item lists go through it, never an item's class), `items.ts` (Output, Input, Probe, pedal items), `cables.ts` (CV cables between items), `audio.ts` (audio cables), `themes.ts` (item themes), `scenes.ts`, `tempo.ts` (transport bar), `settings.ts`, `listen.ts` (pedal listening page), `todo.ts` (temporary HUMAN check list), `slots.css` (item frames, compact controls, cables, keyboard) then `desk.css` (the surface and placement), `dev/` (`host-harness.ts` for `web/dev/host.html`, `bench.ts`), `recipe/` (RECIPE, the step sequencer item: `state.ts` its saved state and the compile to a kit/seq program, `face.ts` the grid and editor, `recipe.css`; the sequencer itself runs in the host, `web/src/kit/seq`), `ferment/` (FERMENT, the algorithmic sequencer item: `ferment.ts` its controls, saved state, compile to a kit/seq generator program and face; `ferment.css`), `timer/` (TIMER, the step-order clock item, DK13.2: `timer.ts` its face, saved state and compile to a kit/seq timer program; the instruments it can drive are those whose hook has `steps`; `timer.css`), `supper/` (SUPPER, the song arranger item, DK14.4: `supper.ts` its saved song (sections with their changes, entries), the compile through the item hooks to a kit/seq song program plus the page's part of each section, and its face; `supper.css`; one a desk, slot after the devices; a section may load a stored scene, which the desk loads with SUPPER kept (`loadSceneKeepingSupper` in main.ts, `ScenesView.loadNamed`); songs as `song.supper.json` files), `device/` (the MIDI DEVICE item, outside gear on a Web MIDI port: `device.ts` its name, port, channel and CC knobs, saved state, aim ids; `device.css`; DK12.2). A saved item without `x`/`y` is arranged two by two when the desk opens (test seeds: `web/tests/support/desk.ts`). |
| `web/src/pedals/` | `index.ts` (`PEDALS`: each pedal's def, Add-menu group, MIDI, optional face), `<id>-face.ts/.css` custom faces (FRAY, TAPE, REEL, TANGLE, SPOOL, CRUMB), `face-samples.ts`, `<id>/controls.generated.ts`. |
| `web/src/lander/` | front page; `instruments.ts` lists the pages. |
| `web/src/manual/` | the manuals on the site (`/manual/?m=<id>`, page `web/manual/index.html`): `docs/manuals/*.md` bundled at build time, `md.ts` the small Markdown renderer they need; linked from the lander and each desk item's `?`. |
| `web/<id>/index.html`, `web/<id>/listen/`, `web/desk/`, `web/audition/` | page entries; every one is an input in `web/vite.config.ts`. |
| `web/dev/` | dev pages: `kit.html` (panel), `host.html` (EngineHost + probe), `synth.html`, `desk-bench.html`. |
| `web/tests/*.spec.ts` | Playwright (Chromium + WebKit). `instrument-ui.spec.ts` covers every instrument from `tests/support/instruments.ts`; `desk-*.spec.ts` the desk and each pedal (`-audio` = sound checks); `cpu.spec.ts` runs alone (`test:cpu`). |
| `web/public/wasm/` | built modules (by `tools/build_wasm.py`); `web/public/audition/` renders (gitignored). |

## 5. Data, tools, tests

| Path | Contents |
|---|---|
| `spec/` | Fivefold's SPEC, controls, routing, sources at the top; `spec/<id>/` per instrument (SPEC.md, controls.json, init_patch.json, sources.md); `spec/pedals/<id>/controls.json` (with a `pedal` block); schemas `controls.schema.json`, `preview.schema.json`. |
| `presets/` | factory banks: `index.json` + `factory/` (Fivefold), `presets/<id>/index.json` (others; Skillet/Colander/Whisk/Curdle written by `tools/<id>_bank.py`). |
| `tools/instruments.py` | registry: `INSTRUMENTS`, `ENGINES`, `PEDALS`, `PREVIEWS` (empty now) and their paths. Every tool's `--instrument` reads it. |
| `tools/check.py` | the full check (fmt, clippy, cargo test, pytest, thresholds, wasm, web tests); writes `reports/check-summary.txt`. |
| `tools/gen_patch.py`, `patch_model.py`, `controls.py` | controls.json → generated tables. |
| `tools/build_wasm.py`, `wasm_report.py`, `node/` | WASM builds, size/export report, node render/RTF benches. |
| `tools/measure_*.py` | measurement library (alias, response, selfosc, env, clicks), tested in `tools/tests/`. |
| `tools/*_report.py` | one report per hardware measurement → `reports/*.json` (Fivefold phases P4–P13). |
| `tools/fuzz.py`, `parity_report.py`, `stability_report.py` | fuzzing, native-vs-WASM parity, stability. |
| `tools/render_presets.py`, `build_audition.py`, `filter_audition.py`, `guide_audition.py` | factory renders, listening pages. |
| `tools/make_report.py` | writes `REPORT.md` (Fivefold's final report; do not edit by hand). |
| `tools/tasks.py` | the open part of TASKS.md (runnable / waiting / HUMAN / blocked); `--show ID` for full lines. |
| `tests/thresholds.toml` | acceptance thresholds (never loosened without a DECISIONS entry). |
| `tests/python/test_<task>_*.py` | render-based acceptance tests, named by task (`p4`, `k2`, `s2`, `c2`, `w2`, `dk3`…). |
| `reports/` | measured numbers and plots; `metrics/`; `check-summary.txt`. |
| `.claude/` | `hooks/stop_gate.py` (keeps an unattended run going while tasks are runnable), `agents/verifier.md` (phase sign-off), `launch.json` (dev server). |
| `.github/workflows/` | `pages.yml` (deploy to GitHub Pages), `web-audio.yml` (WebKit audio tests on Linux). |

## 6. Where to change what

| To… | Touch |
|---|---|
| add or change a control | the instrument's `controls.json` → `py -3 tools/gen_patch.py --instrument <id>` → engine `map.rs`/engine code; the panel follows by itself. |
| add a DSP block | new module in `crates/dsp` (never change an existing one's behaviour; goldens pin it), list it in `docs/kit/README.md`. |
| add a shared engine part | `crates/kit` (no instrument names; an option or variant, not an id branch), list it in `docs/kit/README.md`. |
| add a kit UI/host feature | `web/src/kit/…`, its dev page or a kit spec; list it in `docs/kit/README.md`. |
| add an instrument | `docs/kit/README.md` §2 recipe, plus: `web/src/desk/instruments/<id>.ts` + `desk/modules.ts` + `desk/main.ts` to put it on the desk; a line in §1 and §3 here. |
| add a pedal | `spec/pedals/<id>/controls.json` (with `pedal` and a `bypass` footswitch) → `PEDALS` in `tools/instruments.py` → gen_patch → `crates/pedals/src/<id>/mod.rs` (+ `pub mod` in `lib.rs`) → feature in `crates/pedals-wasm/Cargo.toml` and `src/lib.rs` → `build_wasm.py --instrument <id>` → `pedal(...)` in `web/src/pedals/index.ts` (group, face) → `web/tests/desk-<id>.spec.ts`. |
| change the desk | `web/src/desk/` (see §4); tests `web/tests/desk-*.spec.ts`; plan and decisions in `docs/desk/PLAN.md`. |
| add a factory preset | `presets/<id>/…` (or the bank script), then `tools/render_presets.py --instrument <id>`. |
| add a task | `TASKS.md` under its phase, a new ID (never renumber), deps listed. |

## 7. Process files

| File | Role |
|---|---|
| `TASKS.md` | every task, by phase; `[ ]` open, `[x]` done, `[!]` blocked, `[HUMAN]` the user's. Read the open part with `py -3 tools/tasks.py`. |
| `PROGRESS.md` | run summaries at the top, one line per finished task at the bottom. |
| `DECISIONS.md` | `D-###` entries; the index at the top lists them all. |
| `BLOCKERS.md` | diagnostics for `[!]` tasks (and resolved ones, marked). |
| `REPORT.md` | generated Fivefold report. |
| `README.md` | short project front door; points here. |
