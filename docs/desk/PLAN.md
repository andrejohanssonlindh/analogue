# Desk — plan

The rack becomes a **desk**: one open surface you pan and zoom around. Instruments and
effect pedals sit anywhere on it, and cables carry control voltages and audio between
them. The desk replaces the 2 × 2 rack at `/rack/` (as `/desk/`, with `/rack/` sending you
there).

The desk and the pedals are our own design. They take their ideas from the user's own
project **FXboard** (a reading copy is in `refs/fxboard/`, gitignored; the original in
`D:\claude\fxboard` is left as it is). FXboard runs its audio in a native Rust engine
with device inputs (ASIO, loopback). That part stays in FXboard. The desk takes these ideas:
- the board you move around;
- the cables with send levels;
- the pedals;
- the scenes.

User request (2026-12-13): "rack becomes desk … a space we can move around and use to
have synths etc on … lift the idea of the pedals and the desk in to this area aswell."

All tasks here are **feature tasks** (CLAUDE.md): they are proven by tests, with a
DECISIONS entry where there is a real choice. Nothing here emulates hardware, so there is
no SPEC work. The pedals are not copies of any product: their names (SIEVE, CHORUS, REVERB,
DELAY, BITCRUSH, FRAY, TAPE, TANGLE, SPOOL) are FXboard's own.

## 1. Goal and what "done" means

- **The desk surface** (`/desk/`):
  - **Moving around:** drag the empty desk to pan; the wheel or a pinch zooms; −, +, 100 % and Fit buttons.
  - **Placing items:** items are placed freely and dragged by a grip; the desk grows as items go further out.
  - **Adding items:** an Add menu puts the new item in the middle of the view.
  - **Saving:** every position, panel, program, cable and setting persists across reloads.
  - **Migration:** a saved rack opens as a desk with its four slots placed 2 × 2, cables and settings kept.
- **Items:**
  - the four rack instruments (Kettle, Skillet, Colander, Whisk), each with its panel, patch bay, programs, theme and MIDI channel as in the rack;
  - Fivefold, as an audio source (it has no patch bay);
  - the pedals (below);
  - one OUTPUT.
- **Cables:**
  - **CV cables** between patch bays, as now (block rate, D-085), drawn as sagging cables across the desk;
  - **audio cables** from any audio out to any audio in. Each has a send level from 0 to 200 % (a tag on the cable to drag; tap or double-click unplugs it);
  - an audio input sums everything patched into it;
  - an instrument with no audio cable plays straight to OUTPUT, so a migrated rack sounds as before; (DK2.6, D-200: no longer. Only what is patched into the Output is heard; desks and scenes saved before are wired to the Output once when loaded.)
  - a cable that would close an audio loop is refused, with a message.
- **Audio runs in one worklet**:
  - engines render in patch order each block, so a chain of pedals adds no latency;
  - audio passes as full 128-sample stereo buffers, not stepped.
- **Pedals:**
  - SIEVE (resonant filter), CHORUS, REVERB, DELAY and BITCRUSH, plus its RAW mode;
  - FRAY (chance glitch delay) and TAPE (recorder; takes are saved in the browser and download as WAV);
  - TANGLE (chance capture looper) and SPOOL (MIDI stretch sampler), on a sample library kept in the browser;
  - each pedal has a bypass footswitch with a lamp, and is drawn from its own `controls.json` like every instrument.
- **Transport:** the desk has a tempo (internal BPM, or MIDI clock from the desk's MIDI input). Clocked pedals follow it; FRAY, DELAY, TAPE and TANGLE have a SYNC switch. The top bar runs it: PLAY / STOP, the tempo and the source (DK4.3a, D-165).
- **Scenes:**
  - named snapshots of the whole desk: save, save as, load, clear, delete;
  - load and clear first keep "previous desk (auto)";
  - export and import as a file.
- **Engineering:** the same bar as the instruments:
  - no allocation in `process()`;
  - every random draw seeded;
  - a WASM real-time-factor budget for a full desk (4 instruments + 5 pedals);
  - Playwright tests in Chromium and WebKit;
  - a verifier PASS per phase.

**Not in scope (stays in FXboard):** the native engine, ASIO/WASAPI devices, loopback, and
multi-channel interfaces. A browser **INPUT** item (mic or line in through `getUserMedia`)
is an optional last phase.

## 2. What FXboard does (read 2026-12-13, refs/fxboard)

- **Board** (`ui/src/main.ts`):
  - **Geometry:** a surface scaled by a CSS transform, with zoom between 0.2 and 1.5, kept in board units. The surface size is max(6000, furthest item + 2000) × max(4000, furthest + 1500).
  - **Moving around:** the wheel zooms about the pointer (over a knob it turns the knob); dragging the empty board pans; Fit frames every box; a box dragged by its body comes to the front.
  - **Cables:** SVG cubic paths with a sag that grows with distance, three strokes each (shadow, outline, colour) and a colour chosen per cable.
  - **Send tags:** a tag at each cable's midpoint sets 0–200 % by vertical drag (Shift for fine) and unplugs on double-click.
- **Boxes** (`engine/src/kinds.rs`, `ui/src/pedals.ts`):
  - **Descriptions:** each kind lists params (key, name, range, curve, UI hint `big` / `knob` / `small` / `toggle` / `select` / `stepper`, options, unit) and actions.
  - **Drawing:** the UI draws a generic face from this list, and has custom faces for INPUT, TANGLE, SPOOL, TAPE, REEL and FRAY. A face may keep state of its own (TANGLE's pattern history), saved with the item's sound and in scenes (DK5.1, D-168).
  - **Chassis:** screws, a name plate with a tagline, a close button, a **?** guide, and jacks (in on the left, out on the right).
  - **Bypass:** a footswitch with a red lamp.
- **DSP** (`engine/src/nodes/*.rs`):
  - **Interface:** a `Node` has `process(ctx, [in L, in R], [out L, out R])`, `set_param`, `trigger`, `status`, and blobs for sample buffers handed over off the audio thread.
  - **Context:** `Ctx` carries the sample rate, the frame count, the transport (tempo, beat position, running) and this block's MIDI.
  - **Constraints:** nodes are std-only Rust and do not allocate in `process()`, which fits our WASM engines.
  - **Size:** about 3,700 lines of DSP in all: DELAY 257, REVERB 263, CHORUS 175, filter 72, BITCRUSH 198, FRAY 797, TAPE 229, TANGLE 1085, SPOOL 525.
- **Tests:** `cargo test --release` covers:
  - TANGLE: determinism, a seamless loop at WEAVE 0, envelopes;
  - FRAY: silence at CHANCE 0, echo times, replay, bounded output;
  - SPOOL: pitch against length, freeze;
  - TAPE: bar-synced takes;
  - CHORUS, REVERB (decay time), DELAY (times, ping-pong, bounded output) and BITCRUSH.
  
  These tests come along with the DSP and become our acceptance tests.
- **Scenes** (`engine/src/control/scenes.rs`): a JSON snapshot per name. Load and clear save "previous board (auto)" first. Samples stay in the shared library, so deleting a scene never deletes a sample.
- **Guide** (`ui/src/guide.ts`): a **?** step-through per box. It highlights a control, says what to try, and shows a live reading. It is worth having later; it is not in this plan's acceptance.

## 3. Architecture (reuse first)

| Need | Kit part today | New work |
|---|---|---|
| Several engines in one worklet | `kit-rack` processor and `EngineHost` (R2b), one WASM instance per engine, one output per engine | the **desk host**: engines render in topological order of the audio cables; per-cable gain; stereo buffers summed into each audio input; OUTPUT mixes to one stereo worklet output (DK0.2) |
| Audio inputs and stereo out in an engine | `Instrument::process(&mut self, out: &mut [f32])`, mono | optional `AUDIO_IN` (0 or 2 channels) and `AUDIO_OUT` (1 or 2) in the trait; ABI 10 `inst_audio_in_ptr`, `inst_audio_out_channels`; instruments unchanged (DK0.1) |
| Desk transport | each instrument has its own clock; Whisk, Skillet and Kettle read MIDI clock | **new** kit transport block: BPM, beat position, running, set by the host each block from the desk tempo or MIDI clock (`kit::midiclock`); `Instrument::transport(&Transport)` optional (DK0.3) |
| Pedal DSP | — | **new** `crates/pedals`: each FXboard node ported as a kit `Instrument` with audio in, its tests with it; `spec/pedals/<id>/controls.json` per pedal (DK3–DK5); a pedal that plays notes (SPOOL) takes them through the kit's note calls, with the desk item's MIDI channel and the computer keys (DK5.2, D-169) |
| Pedal WASM | one WASM crate per instrument | one module per pedal kind, built from one crate (D-147: `export_wasm!` builds its tables from the engine type, so a shared module would need run-time dispatch in every export; `inst_select` dropped) |
| Pedal faces | `kit/ui/panel.ts` (looks `arc`, `scale`), push buttons, levers | a `pedal` look: enclosure colour, name plate, footswitch with lamp, big-knob row; generic layout from controls.json (DK3.1) |
| Free surface, pan/zoom | rack grid (`rack/main.ts`, D-075) | **new** `web/src/desk/`: surface, items, Fit, saved positions, migration from `rack.slots.v1` (DK1) |
| CV cables across the desk | `rack/cables.ts` `RackCables`, kit `PatchBayView.onForeignDrop`, external cable lists (R6, D-142) | drawn from jack to jack wherever the items are; the bays' external lists unchanged (DK1.3) |
| Audio cables and send tags | — | **new** desk audio jacks (an instrument's main out; pedal in/out; OUTPUT in), cable tags with send level, loop refusal (DK2) |
| Samples and takes | programs in localStorage | **new** kit sample library in IndexedDB (32-bit float stereo, an id per sample, metadata); WAV export and import; samples handed to engines through kit sample slots (ABI 11: written straight into storage the engine made in `new()`, between quanta; D-164 replaced the data-block route) (DK4.2, DK4.3, DK5.1) |
| Scenes | programs per instrument (`ProgramStore`) | desk scenes in IndexedDB: the desk JSON plus references to samples (DK2.4) |

Kit code stays instrument-neutral (CLAUDE.md): the desk host knows engines, jacks and
cables, not instrument or pedal names. Pedal kinds live in `crates/pedals` and
`spec/pedals/`.

## 4. Phases

Each phase ends with a verifier sign-off in feature mode and, where you need to hear or try
something, a [HUMAN] check prepared with instructions. The task lines below go into
TASKS.md as written.

### DK0 — Kit: audio between engines, transport
```
## Desk — Phase DK0: kit (feature; docs/desk/PLAN.md §4)
- [ ] DK0.0 Review the Desk plan (docs/desk/PLAN.md): scope, pedal list and order, what stays in FXboard [HUMAN] — user's go-ahead
- [ ] DK0.1 (feature, kit) Audio in and stereo out for engines, ABI 10: optional `AUDIO_IN` (0/2) and `AUDIO_OUT` (1/2) on kit::Instrument, `inst_audio_in_ptr`, `inst_audio_out_channels`, and `inst_select(kind)` for a module with several kinds; processor.ts and the native render CLI accept a stereo input file (`--audio-in <wav>`); DECISIONS entry on one pedals WASM vs one per kind (deps: DK0.0) — Rust test: a pass-through test engine returns its input sample for sample; every instrument's renders bit-identical (parity green); allocation guard covers the new path
- [ ] DK0.2 (feature, kit) The desk host: engines in topological order of audio cables, per-cable gain, inputs summed, cycles refused (setCables returns the refusal), OUTPUT mix to one stereo worklet output; an engine with no audio cable goes to OUTPUT; CV cables as before (deps: DK0.1) — Playwright (audio, chromium + webkit): a test engine chain A → B → OUTPUT adds no block of delay (impulse lands on the same sample); gain 0.5 measured −6.02 dB ±0.05; a loop is refused and the old cables stay; the existing rack-audio tests pass on the new host
- [ ] DK0.3 (feature, kit) Desk transport: BPM 20–300 or MIDI clock (24 ppq, Start/Stop/Continue, Song Position) from the desk's MIDI input, beat position and running state to every engine each block through an optional `Instrument::transport` (deps: DK0.1) — Rust tests: beat position after N samples at 120 BPM exact to 1 sample; MIDI clock stream gives the expected beats; Start resets to beat 0
- [ ] DK0.4 Phase DK0 verifier sign-off, feature mode (deps: DK0.1, DK0.2, DK0.3) — verifier PASS logged
```

### DK1 — The desk surface
```
## Desk — Phase DK1: surface
- [ ] DK1.1 /desk/ page: pan (drag empty desk, two-finger drag), zoom (wheel about the pointer, pinch, − / + / 100 % / Fit), the surface grows with its items; zoom and view kept; the lander lists the Desk; /rack/ redirects (deps: DK0.4) — Playwright: wheel zoom keeps the point under the pointer within 1 px; Fit frames every item; pinch on WebKit touch; reload keeps view; axe clean
- [ ] DK1.2 Desk items: Add menu (instruments, pedals, OUTPUT) at the view centre, drag by a grip, bring to front, remove (confirm), positions saved (desk.v1); migration from rack.slots.v1 + rack.midi.v1 + rack.theme.v1 + rack cables into a 2 × 2 layout (deps: DK1.1) — Playwright: add, move, reload, remove; a saved rack (fixture) opens as four items with their programs, MIDI channels, themes and cables
- [ ] DK1.3 CV cables across the desk: RackCables over free positions, sagging paths redrawn as items move or the view zooms, the R6 external lists unchanged; the floating keyboard aims at an item (deps: DK1.2) — the rack-cables and rack-midi specs pass on the desk; a cable follows a dragged item (end points within 1 px of the jacks)
- [ ] DK1.4 Fivefold as a desk item: its panel and programs, audio out only (no bay), on the desk host (deps: DK1.2, DK0.2) — Fivefold's page tests unchanged; on the desk it sounds from MIDI and the keyboard
- [ ] DK1.5 Try the desk: move around, add and arrange instruments, check that a saved rack came over [HUMAN] (deps: DK1.3, DK1.4) — user's notes in PROGRESS
- [ ] DK1.6 Phase DK1 verifier sign-off, feature mode (deps: DK1.1, DK1.2, DK1.3, DK1.4) — verifier PASS logged
```

### DK2 — Audio cables, OUTPUT, scenes
```
## Desk — Phase DK2: audio cables, OUTPUT, scenes
- [ ] DK2.1 Audio jacks on desk items: each instrument's main out, OUTPUT's in; audio cables drawn apart from CV cables (thicker, own colours), fan-out and summing; a refused loop shows why (deps: DK1.6) — Playwright: patch, unpatch, reload; a loop attempt is refused with a message; keyboard path to patch (focus jack, Enter, focus jack, Enter)
- [ ] DK2.2 Send tags: 0–200 % by vertical drag (Shift fine), arrow keys, double-click or tap-and-confirm to unplug; saved (deps: DK2.1) — Playwright: drag sets the level the host gets (debug read); measured level change in an offline render matches ±0.1 dB
- [ ] DK2.3 OUTPUT item: LEVEL, stereo meters, a soft limiter on the sum (no clipping above 0 dBFS); only one per desk (deps: DK2.1) — Playwright: meters move; worst case (4 instruments at full) peaks ≤ 1.0
- [ ] DK2.4 Scenes: save, save as, load, clear, delete, previous desk (auto), export/import as a file, kept in IndexedDB (deps: DK2.1) — Playwright: round trip of a desk with cables and programs; load then load "previous desk (auto)" restores the first; a bad file is refused
- [ ] DK2.5 Phase DK2 verifier sign-off, feature mode (deps: DK2.2, DK2.3, DK2.4) — verifier PASS logged
```

### DK3 — First pedals
```
## Desk — Phase DK3: first pedals
- [ ] DK3.1 crates/pedals and the pedal look: a pedal is a kit Instrument with AUDIO_IN 2 / AUDIO_OUT 2 and a bypass control; spec/pedals/<id>/controls.json with gen_patch; pedals-wasm; the `pedal` panel look (enclosure colour, plate, big-knob row, footswitch and lamp); a desk item kind for pedals (deps: DK2.5) — a pass-through test pedal on the desk passes audio bit-exact with bypass on and off; controls lint passes
- [ ] DK3.2 SIEVE and BITCRUSH (with RAW mode) ported with their FXboard tests (deps: DK3.1) — FXboard's filter and bitcrush tests pass in crates/pedals; SIEVE LP −3 dB within 10 % of CUTOFF; allocation guard green
- [ ] DK3.3 CHORUS and REVERB ported with their tests (deps: DK3.1) — CHORUS dry at MIX 0, echo window 12–21 ms, WIDTH 0 gives identical sides; REVERB RT60 within 10 % of DECAY at 0.5, 2.5 and 10 s; bounded at full settings
- [ ] DK3.4 DELAY ported, its CLOCK sync on the desk transport (deps: DK3.1, DK0.3) — FXboard's delay tests (free and clocked times, ping-pong, bounded at full feedback) pass; time follows a tempo change
- [ ] DK3.5 Desk CPU budget: 4 instruments + 5 pedals at 48 kHz (deps: DK3.2, DK3.3, DK3.4) — WASM real-time factor ≥ 3 for the whole desk in web-cpu (re-based to ≥ 2.2 by the user's choice, D-162)
- [ ] DK3.6 Listen to the pedals on an instrument (an audition page with dry and wet renders, and live on the desk) [HUMAN] (deps: DK3.5) — user's notes in PROGRESS
- [ ] DK3.7 Phase DK3 verifier sign-off, feature mode (deps: DK3.2, DK3.3, DK3.4, DK3.5) — verifier PASS logged
```

### DK4 — Clocked pedals: FRAY, TAPE
```
## Desk — Phase DK4: FRAY and TAPE
- [ ] DK4.1 FRAY ported (chance, time/div/sync, smear, glitch, repeat with dice/undo, rate/depth/shape/mod, dissolve, filter, mix modes), its seed a control, its lamps as indicators; its custom face (deps: DK3.7) — FXboard's FRAY tests pass (silent at CHANCE 0, echo times, replayed moments with REPEAT, reverse, bounded at full feedback); same seed and events → identical render
- [ ] DK4.2 Kit sample library: IndexedDB store of float stereo samples with metadata, WAV export/import, a SAMPLES list; samples reach an engine through set_data off the audio thread (deps: DK3.7) — Playwright: store, list, export (WAV header checked), import; a 4 s sample reaches a test engine intact
- [ ] DK4.3 TAPE: REC free or on the bar (SYNC), BARS open/1–16, takes into the library, download as WAV (deps: DK4.2, DK0.3) — FXboard's TAPE tests pass; Playwright: a 1-bar take at 120 BPM is 2.000 s ±1 sample long
- [ ] DK4.4 Phase DK4 verifier sign-off, feature mode (deps: DK4.1, DK4.3) — verifier PASS logged
```

### DK5 — Samplers: TANGLE, SPOOL
```
## Desk — Phase DK5: TANGLE and SPOOL
- [ ] DK5.1 TANGLE ported: capture, three slots, WEAVE patterns with history (back, forward, recall a line), RHYTHM/TEXTURE, SCALE/RANDOM, FREE/CLOCK, samples from the library; its custom face with the history display (deps: DK4.4) — FXboard's TANGLE tests pass (seamless at WEAVE 0, every cycle repeats exactly, envelopes leave saved patterns alone); history kept in the desk state and scenes
- [ ] DK5.2 SPOOL ported: HELD/LIVE, SPEED, GRAIN, ATTACK, RELEASE, START, MIDI channel and ROOT, 8 voices, one-octave strip; notes from the desk's MIDI routing and the computer keyboard (deps: DK4.4) — FXboard's SPOOL tests pass (pitch does not change length, freeze at SPEED 0, channel filter, live mode)
- [ ] DK5.3 Try FRAY, TAPE, TANGLE and SPOOL on the desk [HUMAN] (deps: DK5.1, DK5.2) — user's notes in PROGRESS
- [ ] DK5.4 Phase DK5 verifier sign-off, feature mode (deps: DK5.1, DK5.2) — verifier PASS logged
```

### DK6 — Optional: browser INPUT
```
## Desk — Phase DK6: browser input (optional)
- [ ] DK6.1 INPUT item: a getUserMedia device (mic, line in) into the desk host's worklet input, channel picking, a gain knob and meters; off until chosen (no feedback by default) (deps: DK2.5) — Playwright with a fake media stream: the input reaches a pedal; permission refusal shows a message
```

### DK7 — Multitrack recording
The user asked (2026-12-14) for one recorder with several named channels, added with +, so the parts of a piece come out as separate files for mastering. REEL is that recorder (D-170):
- one desk item with up to 8 channels, each an audio input of its own (a kit "port": an engine may take several stereo inputs, and an audio cable names the port it plugs into);
- one REC, SYNC and BARS for all channels: they share TAPE's state machine, so every channel's take starts and ends on the same sample;
- each armed channel's take goes to Samples named after the channel (a blank name takes the name of what is patched in), and the whole take downloads as one ZIP of WAVs;
- its output is the sum of its channels, so it can sit before OUTPUT as a submix (a TAPE after it records the mix).
```
## Desk — Phase DK7: multitrack recording
- [ ] DK7.1 (feature, kit) Audio ports (deps: DK6.1)
- [ ] DK7.2 (feature) REEL's engine on TAPE's state machine (deps: DK7.1)
- [ ] DK7.3 (feature) REEL's face: channels, names, arm, ZIP download (deps: DK7.2)
- [ ] DK7.5 Record parts on REEL and try the stems in a DAW [HUMAN] (deps: DK7.3)
- [ ] DK7.4 Phase DK7 verifier sign-off, feature mode (deps: DK7.1, DK7.2, DK7.3)
```

### DK8 — The user's desk and panel notes
The user's notes (2026-12-14) after using the desk: the view should pan as a whole (the grid stays put today); a finer wheel zoom; the Add menu in groups; audio jacks that look like the bay's sockets; each instrument's patch bay on either side; text spilling out of Skillet on the desk; button legends too close to their caps; Colander's VCO WAVE legend under a knob and its frames overlapping.

```
## Desk — Phase DK8: the user's desk and panel notes
- [ ] DK8.1 (feature) Desk view: the grid pans; Shift + wheel zooms finely (deps: DK7.4)
- [ ] DK8.2 (feature) Add menu in groups (deps: DK7.4)
- [ ] DK8.3 (feature) Audio jacks drawn as bay sockets (deps: DK7.4)
- [ ] DK8.4 (feature) Patch bay on the left or right, per item (deps: DK7.4)
- [ ] DK8.5 (feature) Placed panels at a fixed scale on the desk (deps: DK7.4)
- [ ] DK8.6 (feature) Button legends clear of their caps (deps: DK8.5)
- [ ] DK8.7 (feature) Colander's lever legends and frame lines (deps: DK8.5)
- [ ] DK8.8 Phase DK8 verifier sign-off, feature mode (deps: DK8.1–DK8.7)
```

### DK9 — CRUMB: a granular looper pedal
The user asked (2026-12-14) for a pedal after a granular looper they own, with its owner's manual in docs/ (a gitignored PDF, read for this plan). The original is a digital pedal; its manual describes each effect in one line and gives no algorithms. So CRUMB is a feature, not a model: every algorithm is our own, built to do what the manual's line says. Its name and styling are our own. Panel layout may follow the original; the eleven effect names are plain words and stay.

What CRUMB has, after the manual:
- **11 effects in 4 groups, each with 4 variations A–D (44 in all), chosen on a selector ring:**
  - MICRO LOOP: MOSAIC, SEQ, GLIDE;
  - GRANULES: HAZE, TUNNEL, STRUM;
  - GLITCH: BLOCKS, INTERRUPT, ARP;
  - MULTIDELAY: PATTERN, WARP.
- **Eight knobs, each with a second function under SHIFT:**
  - ACTIVITY (density) and REPEATS (duration; SHIFT: pitch-mod depth);
  - SHAPE (envelope contour; SHIFT: mod rate) and FILTER (a resonant low-pass after the effect, fully clockwise bypassed, fully anticlockwise kills the effect; SHIFT: resonance);
  - MIX (dry/wet; SHIFT: effect volume) and TIME (subdivision, or global tempo in TEMPO mode; SHIFT: looper speed);
  - SPACE (reverb and delay amount; SHIFT: one of 4 reverb modes, bright room, dark medium, large hall, ambient) and LOOP LEVEL (SHIFT: loop fade time).
- **Buttons:**
  - SELECT/SHIFT: tap toggles SUBDIV and TEMPO; hold is SHIFT;
  - FWD/REV on the selector: reverses the effect;
  - PHRASE LOOPER: on/off; hold for its options;
  - REVERSE: reverses the loop.
- **Footswitches:**
  - TAP (REC/PLAY/DUB with the looper on; hold to undo the overdub);
  - BYPASS;
  - HOLD (STOP/ERASE with the looper on; hold to erase).
- **The HOLD sampler:** it freezes the most recent playing and feeds it on through the effect. It works as a toggle or held down. The looper clears it.
- **The phrase looper:**
  - 60 s, stereo; record, play, overdub (unlimited), undo, stop, erase, reverse;
  - speed ¼–4×, in steps or smoothly; LOOP LEVEL and a fade;
  - options: pre- or post-effect, quantize to the effect's tempo, looper only, burst, order (rec → play → dub, or rec → dub → play).
- **Presets:**
  - 16 user presets keep the settings and the loop; on the desk the loop goes to the sample library and the preset keeps its reference;
  - the desk's scenes keep CRUMB like any pedal.
- **MIDI on its item's channel:** the manual's CC map (CC 5–31, 34, 35, 45–48, 93, 102) and program changes 1–60. Its clock is the desk transport, which follows MIDI clock.

Left out, because the desk has no such thing: mono/stereo input and instrument/line level (the desk is stereo, at line level), the expression input, true bypass, MIDI thru and firmware, the selector's scroll style.

Engine (crates/pedals/src/crumb):
- a stereo history ring of the input, which HOLD stops writing;
- a pool of grains (start, speed ±, length, envelope, gain, pan, optional filter and bit-crush) read from the history with interpolation;
- an onset detector;
- one scheduler per effect, which places grains on the tempo grid, at onsets or at random from a seeded stream;
- then pitch modulation, the reverb (four tunings of the REVERB pedal's network), the resonant low-pass (the manual puts it at the end of the chain), effect volume and MIX;
- the looper before or after all of it.
Tempo: the desk transport, or TAP (FRAY's SYNC pattern). No allocation in process().

```
## Desk — Phase DK9: CRUMB, a granular looper
- [ ] DK9.1 (feature) Core: controls, history, grains, onsets, post chain, tempo, HOLD, FWD/REV, MOSAIC A–D (deps: DK8.9)
- [ ] DK9.2 (feature) SEQ and GLIDE A–D (deps: DK9.1)
- [ ] DK9.3 (feature) HAZE, TUNNEL and STRUM A–D (deps: DK9.1)
- [ ] DK9.4 (feature) BLOCKS, INTERRUPT and ARP A–D (deps: DK9.1)
- [ ] DK9.5 (feature) PATTERN and WARP A–D (deps: DK9.1)
- [ ] DK9.6 (feature) The phrase looper (deps: DK9.1)
- [ ] DK9.7 (feature) CRUMB's face: selector ring, A–D lights, SHIFT, looper controls, footswitches, user presets (deps: DK9.2–DK9.6)
- [ ] DK9.8 (feature) MIDI: the CC map and program changes on the item's channel (deps: DK9.7)
- [ ] DK9.9 Try CRUMB on the desk [HUMAN] (deps: DK9.7)
- [ ] DK9.10 Phase DK9 verifier sign-off, feature mode (deps: DK9.1–DK9.8)
```

## 5. Risks and decisions to expect

- **One worklet for everything.**
  - All engines share one audio thread. A heavy desk can drop out where separate worklets would not.
  - DK3.5 measures this. If the budget fails, the fallback is a second host for pedals, at the cost of one block of latency across hosts.
- **Topological order and CV feedback.**
  - Audio loops are refused (FXboard does the same).
  - CV cables keep the block-rate model (D-085), so CV loops stay allowed, as now.
  - An audio cable whose source is computed later in the order (impossible without a loop) is a test case.
- **Pedal look against the instruments' look.** Pedals are not panels from an original. Their look is ours: closer to FXboard's enclosures than to the scale look. DK3.1 gets a short DECISIONS entry.
- **WASM size.** One module per pedal kind (D-147); measure each at DK3.1.
- **Storage.** Samples and takes go in IndexedDB, which the browser can evict under storage pressure. Ask for persistent storage (`navigator.storage.persist`), and offer export of samples and scenes.
- **Phones.** A free desk with full instrument panels is a desktop tool. On phones it needs pinch and pan, and a "focus an item" mode that fills the screen with one item. DK1.1 covers pinch; the focus mode is a follow-up if DK1.5 asks for it.
- **The rack goes away.** `/rack/` redirects and its saved state migrates (DK1.2). The rack's tests move to the desk.
- **FXboard keeps evolving.** The copy in `refs/fxboard/` is a snapshot from 2026-12-13. Ports cite FXboard file names. If FXboard changes later, a re-copy and a diff can show what to bring over.

### DK10 — RECIPE: the desk's step sequencer
The user asked (2026-12-15) for "a sequencer that [the big groove-box makers] would be proud of, for the desk": most instruments will be played from it instead of their own sequencers, it should change any setting of the instrument it plays (the instruments' "internal MIDI"), be powerful and easy to understand, and reach the other items too. RECIPE is that sequencer, under our own name and look (D-182).

What RECIPE has:
- **8 tracks**, each aimed at a desk item that takes notes (an instrument, SPOOL, a FERMENT). Mute and solo per track.
- **16 patterns**, each with its own steps for every track. A pattern queued during play starts when the playing one ends; a **chain** plays a list of patterns in turn.
- **Per track and pattern:** a length of 1–64 steps (polymeter), a speed (1/8×, 1/4×, 1/2×, 3/4×, 1×, 3/2×, 2× of a sixteenth), and the defaults for note, velocity and gate. The pattern has a swing of 50–80 %.
- **Per step:**
  - a note trig or a lock trig (locks only, no note);
  - up to four notes (a chord), velocity and gate (1/16 step to 16 steps, or until the next trig);
  - micro-timing in 1/24 of a step (±23);
  - a condition: a probability, A:B (the A-th of every B loops), FILL / NOT FILL, PRE / NOT PRE (the track's last condition), NEI / NOT NEI (the track above's), 1ST / NOT 1ST;
  - a retrig at 2–8 hits a step with a velocity fade;
  - slide (the note runs into the next, for the target's glide).
- **Locks:** a track's lanes each name any control of any desk item (its own target by default). A step may hold a value on any lane. The value holds from that trig to the track's next trig, then the control goes back to where its knob is.
- **LFOs:** two per track and pattern. Each has a wave (sine, triangle, ramps, square, random, smooth random), a rate in steps, a depth of ± the control's range and a mode (free, restart on each trig, hold the value at each trig, one shot). Each LFO drives any control of any item.
- **Playing it:** the desk transport runs it (PLAY / STOP and the tempo, or MIDI clock). FILL can be held or latched. Edit tools: copy and paste of steps, pages and tracks, shift left and right, reverse, Euclid fill, clear.
- **Recording:**
  - live: notes from the computer keys and MIDI into the selected track, quantized or with their micro-timing, and knob moves on the target as locks on the playing step;
  - step: select a step, play a note.
- **Saving:** the item's patterns are its sound, kept over a reload and in scenes.

Engine (kit, `web/src/kit/seq/`): the sequencers run in the worklet, inside the desk host.
- **Timing:** each block they read the transport (the beat at the block's start, the tempo) and place every event on its exact frame.
- **Sub-block events:** the host renders an engine with events part way through a block in pieces split at those frames. A note or lock lands on its sample, at no cost to engines without events.
- **Locks and LFOs:** these go through one table of destinations. Each entry keeps the control's own value (its base). A change made by the panel while it is locked becomes the new base. The base comes back when the lock ends, when the transport stops, and when the lane is removed.
- **Talking to the page:** the page compiles the item's state into a program (control ids resolved to the engines' parameter indices) and posts it on the sequencer's own port. The sequencer posts back the playing steps for the face.
- **Engineering:** no allocation in the audio path. Every random draw comes from the item's seed, re-seeded at START.

```
## Desk — Phase DK10: RECIPE, the desk's step sequencer (the user's request, 2026-12-15; docs/desk/PLAN.md DK10)
- [ ] DK10.1 (feature, kit) The sequencer model and engine (web/src/kit/seq): patterns, tracks, steps, conditions, swing, micro-timing, retrigs, slide, gates, chords, pattern queue and chain, seeded probability — Playwright (node, no browser): step times exact to the frame at 120 and 133 BPM; swing and micro offsets; each condition's firing over 8 loops; retrig count and fade; polymeter lengths; queue switches at the pattern end; same seed → same events
- [ ] DK10.2 (feature, kit) Sequencers in the desk host: their own ports, events to engines on their frame (sub-block rendering), the destination table (locks, LFOs, the base kept and restored), positions to the page (deps: DK10.1) — Playwright audio: a lock on the probe's DC lands on its exact sample at 48 kHz; a note to Fivefold sounds; the base comes back after the lock and on STOP; a knob turned while locked is kept; allocation-free path reviewed
- [ ] DK10.3 (feature) RECIPE on the desk: Add → Sequencers, the face (tracks with targets, mute, solo; the 16-step grid with pages; patterns, queue, chain; FILL; playhead), saved with the item's sound and in scenes (deps: DK10.2) — Playwright: add, aim a track at Kettle, enter steps, reload keeps them, a scene round trip, the playhead moves with PLAY
- [ ] DK10.4 (feature) The step editor: notes and chords, velocity, gate, micro, condition, retrig, slide; track settings (length, speed, defaults, swing); edit tools (copy/paste, shift, reverse, Euclid, clear) (deps: DK10.3) — Playwright: each field reaches the program the host gets; tools give the expected steps
- [ ] DK10.5 (feature) Locks and LFOs on the face: lanes picked from any item's controls, values drawn per step, the LFO editor; knob moves recorded as locks (deps: DK10.4) — Playwright: a lane on CRUMB's FILTER from a Kettle track reaches the host; a knob turned while recording writes a lock on the playing step; audio: an LFO moves the probe's DC at its rate
- [ ] DK10.6 (feature) Recording and playing: live notes from the keys and MIDI into the selected track (quantized or not), step recording, FILL held or latched, a hint and a one-click fix when a target's own sequencer follows the desk clock (deps: DK10.4) — Playwright: notes played while running land on the right steps; step record; FILL conditions follow the button
- [ ] DK10.7 RECIPE's manual (docs/manuals/recipe.md) (deps: DK10.5, DK10.6)
- [ ] DK10.8 Try RECIPE on the desk [HUMAN] (deps: DK10.7)
- [ ] DK10.9 Phase DK10 verifier sign-off, feature mode (deps: DK10.1, DK10.2, DK10.3, DK10.4, DK10.5, DK10.6, DK10.7)
```

### DK11 — FERMENT: an algorithmic sequencer
The user asked (2026-12-15) for a module "inspired by the sequencer": an algorithmic sequencer that either makes sequences of its own and sends them on, or takes notes in and grows its sequences from them, in several modes. FERMENT is that module (D-183). It runs in the desk host like RECIPE, on the same transport, and plays any item that takes notes. Notes come in from its MIDI channel, from the computer keys, or from a RECIPE track aimed at it.

Modes:
- **DRIFT:** a looping random melody that changes by CHANGE's chance per step (0 locked, 1 new every loop), in the scale.
- **WALK:** a random walk through the scale, steps of at most SPREAD degrees.
- **EUCLID:** two Euclidean rhythms (hits in steps, rotation), one playing the scale's root and fifth, the other the degrees.
- **CELLS:** a one-dimensional cellular automaton (rule 0–255). Each generation is a step; its live cells give the rhythm, their places the degrees.
- **ECHO:** the notes played in, replayed later. Each repeat is shifted by an interval in the scale, thinned by a chance and possibly reversed or inverted.
- **CHAIN:** a Markov chain learnt from the notes played in, intervals and durations; it plays on in their style.
- **ARP:** the held notes as an arpeggio (up, down, up-down, random, converge, as played), with octaves, a skip chance and ratchets.

Common controls:
- RATE (a step in sixteenths), LENGTH (1–32);
- DENSITY (the chance a step plays), CHANGE (mutation);
- SCALE (12 scales), ROOT, RANGE (octaves);
- VELOCITY with SPREAD, GATE;
- SEED with DICE and UNDO; HOLD freezes the loop.

The modes that take input follow the last note in as their root (FOLLOW).

Outputs:
- the notes, to one target;
- MOD: each step's value (pitch, velocity or random), sent to any control of any item.

```
## Desk — Phase DK11: FERMENT, an algorithmic sequencer (the user's request, 2026-12-15; docs/desk/PLAN.md DK11)
- [ ] DK11.1 (feature, kit) The generator engine: the seven modes, scales, the common controls, input notes, MOD values, seeded (deps: DK10.2) — Playwright (node): each mode's output from fixed seeds (scale membership, DENSITY's rate, CHANGE 0 repeats exactly, EUCLID's hits, CELLS rule 90's pattern, ECHO's delay and interval, CHAIN plays only learnt intervals, ARP's orders); same seed → same notes
- [ ] DK11.2 (feature) FERMENT on the desk: Add → Sequencers, its face, its target and MOD destination, input from its MIDI channel, the keys and RECIPE tracks, saved and in scenes (deps: DK11.1, DK10.3) — Playwright: a FERMENT playing Kettle sends notes the host gets; a RECIPE track into FERMENT ECHO comes back transposed; DICE/UNDO; reload
- [ ] DK11.3 FERMENT's manual (docs/manuals/ferment.md) (deps: DK11.2)
- [ ] DK11.4 Try FERMENT on the desk [HUMAN] (deps: DK11.3)
- [ ] DK11.5 Phase DK11 verifier sign-off, feature mode (deps: DK11.1, DK11.2, DK11.3)
```

### Manuals
Each instrument gets a short manual in `docs/manuals/<id>.md` (the user's request, 2026-12-15: no manuals exist): what it is, a quick start, the panel by section, its sequencer and patch bay, playing it on the desk, sound recipes, troubleshooting. They use panel labels and no trademarked names.
```
## Manuals (the user's request, 2026-12-15)
- [ ] MAN.1 (feature) Manuals for Fivefold, Kettle, Skillet, Colander and Whisk in docs/manuals/, with an index (docs/manuals/README.md) — each checked against controls.json (every label it names exists) by a test
- [ ] MAN.2 (feature) The manuals on the site: /manual/<id>/ pages rendered from the Markdown, linked from the lander and each desk item's header (deps: MAN.1)
```

### DK12 — Outside gear: MIDI out, clock out, lining up
The user asked (2026-12-16) whether outside gear, such as their USB groove box, could work with the desk the way it does in FXboard. Its audio already comes in through the INPUT item (DK6.1), with the browser's latency: WASAPI shared mode on Windows, roughly 20–40 ms (not measured). What was missing is the other way: the desk sends no MIDI to outside gear, so RECIPE and FERMENT cannot play it, and its sound comes back late. DK12 adds MIDI out and clock out, plus a way to line the gear's sound up with the desk's own instruments, without a native engine (D-189).

**The MIDI DEVICE item** (Add → Outside gear) stands for one piece of gear on one Web MIDI output port:
- **Settings:** a name the user gives it, the port (saved by name and found again on reload), and a default channel.
- **Knobs:** up to 16, each with a label and a CC number. The user adds them or learns them: turn a knob on the gear and the item takes the CC from the gear's MIDI in. Turning one of the item's knobs sends its CC.
- **Sequencers aim at it like an instrument:**
  - A RECIPE track aimed at a device has its own channel (the item's by default), so one item can play every track of a multi-track groove box.
  - Lock lanes and LFOs list the item's knobs and can also take any CC number. A lock or LFO goes out as a CC on the track's channel. The knob's value is the base: it is sent again when the lock ends and at STOP.
  - FERMENT's notes and MOD go to a device the same way.
- **No stuck notes:** STOP, removing the item, changing its port and leaving the page send note-offs for every held note, then All Notes Off (CC 123).
- **Program changes:** a RECIPE pattern can send a program change to each device it plays when the pattern starts, so the gear changes pattern with the desk.
- **Browser support:** Web MIDI exists in Chromium browsers and Firefox but not in Safari; there, the item says so.

**Clock out:** the transport bar's MIDI menu lists the output ports, each with **SEND CLOCK**:
- It sends 24 ticks a beat, START, STOP and CONTINUE, plus a song position before a CONTINUE. The ticks are the host's clock ticks (D-179).
- The port the desk takes MIDI clock from cannot send clock back to itself: it is greyed out with a hint, to prevent a loop.

**Timing (kit, the desk host):**
- Device items take host ids in a range of their own, as the sequencers do.
- Sequencer events aimed at a device, and the clock ticks for a port, go into a preallocated out queue. Each record holds its frame and the MIDI bytes.
- The host posts the queue to the page once per block, only when it is not empty. The page turns each frame into the time it is heard, using `AudioContext.getOutputTimestamp()`, and sends the bytes with Web MIDI's timestamped `send`. The browser does the exact timing; the page's own jitter doesn't matter.
- A CC goes out only when its 7-bit value changes. LFOs are thinned to one message per CC every 5 ms, so a DIN-MIDI interface keeps up.

**Lining up:**
- Each output port has a **HEARD AFTER** time L: how long the gear takes from a MIDI message to its sound reaching the speakers, through the INPUT item if that is how it is heard.
- **MEASURE** finds L: it sends a note, finds its onset in an INPUT item, repeats five times and takes the median, then shows L and the spread.
- With **LINE UP** on, the host delays its own instruments' audio by A = max(0, the largest L + 5 ms − the output latency). It uses a delay line on each engine's output, preallocated up to 150 ms. Pedals, the INPUT item and the recorder are not delayed.
- MIDI then goes out at the frame's heard time + A − L, so the gear's sound and the desk's land together.
- The cost: the desk's own instruments answer keys and knobs A later. LINE UP is off until a port has an L, then on; the transport bar shows "+A ms".
- With LINE UP off, A = 0: MIDI goes out at heard − L, or at once if that time has passed.

```
## Desk — Phase DK12: outside gear, MIDI out, clock out, lining up (the user's question, 2026-12-16; docs/desk/PLAN.md DK12)
- [ ] DK12.1 (feature, kit) MIDI out from the desk host: device ids; notes, CCs (locks, LFOs, knobs; the base sent back) and program changes from the sequencers into a preallocated out queue with frames; posted per block when not empty; the page sends them with Web MIDI timestamps from getOutputTimestamp (deps: DK11.6) — Playwright (harness, OfflineAudioContext): a RECIPE program aimed at a device id gives note on/off at the steps' exact frames on the track's channel; an LFO's CCs only on a 7-bit change and at most one per 5 ms; a lock's base CC at its end and on STOP; Chromium page with a fake MIDI access: send() timestamps = the heard time of each frame within 1 ms; the out path allocation-free
- [ ] DK12.2 (feature) The MIDI DEVICE item: Add → Outside gear; name, port (by name, found on reload), channel, up to 16 knobs (label, CC; learn from the gear's MIDI in) that send CC; RECIPE tracks and FERMENT aim at it, a RECIPE track's channel, lanes list its knobs or any CC; note-offs and CC 123 on STOP, removal, port change and pagehide; saved, in scenes; a message where there is no Web MIDI (deps: DK12.1) — Playwright with a fake MIDI access: a track on channel 3 sends its notes on channel 3; a lane lock sends its CC; a knob sends its CC; learn takes the CC; reload finds the port; removal sends the offs and CC 123
- [ ] DK12.3 (feature, kit) Clock out: SEND CLOCK per output port in the transport bar's MIDI menu; ticks, START/STOP/CONTINUE and a song position from the host's clock ticks; the port the desk follows clock from greyed out (deps: DK12.1) — harness: 24 ticks a beat at 120 and 133 BPM, timestamps 1/24 beat apart within 0.1 ms; START before the first tick, STOP after the last; song position then CONTINUE; Playwright: the clock-source port cannot be ticked
- [ ] DK12.4 (feature, kit) Lining up: HEARD AFTER per port; LINE UP delays the engines' outputs by A (preallocated, up to 150 ms; pedals, INPUT and the recorder not delayed); MIDI at heard + A − L; "+A ms" in the transport bar; off until a port has an L (deps: DK12.3) — harness: with L = 30 ms, the probe's DC step comes out exactly A frames late and the device note's timestamp is heard + A − 30 ms; INPUT not delayed; A = 0 with LINE UP off; the delay allocation-free
- [ ] DK12.5 (feature) MEASURE: a note out, its onset found in an INPUT item, five times, the median and spread; messages for no INPUT, no onset and a spread over 5 ms (deps: DK12.4, DK6.1) — Playwright: a fake MIDI port whose send() starts a click in a fake getUserMedia stream 37 ms later measures 37 ± 3 ms; no onset → the message
- [ ] DK12.6 (feature) Program changes: a RECIPE pattern may send a program change to each device it plays at its start (none by default) (deps: DK12.2) — harness: a queued pattern's program change lands on the pattern's first frame, before its first note
- [ ] DK12.7 The manual: docs/manuals/midi-device.md (hooking up a USB groove box: its audio into INPUT, its MIDI port, the gear's own clock and channel settings, a channel per track, knobs and learn, MEASURE and LINE UP, troubleshooting); RECIPE's and FERMENT's manuals point to it; listed on the site (deps: DK12.5, DK12.6)
- [ ] DK12.8 Try the desk with your groove box [HUMAN] (deps: DK12.7)
- [ ] DK12.9 Phase DK12 verifier sign-off, feature mode (deps: DK12.1, DK12.2, DK12.3, DK12.4, DK12.5, DK12.6, DK12.7)
```

### DK13 — TIMER: a step-order clock for a step sequencer
The user asked (2026-12-17) for a desk version of a sequencer add-on made for the 2018 semi-modular percussion synth that Kettle follows (reading notes from the maker's pages: `refs/timer/notes.md`, not committed). The add-on holds the synth's own 8-step sequencer and drives its ADV/CLOCK input: a burst of advance pulses moves to any step, so the same eight steps play in other orders, lengths, repeats and timings. TIMER does this on the desk with the host's frame-exact events instead of pulses on cables (the desk's CV cables are block-rate, D-085), so no alignment is needed: the host reads where the target's sequencer is (D-197).

**What it drives:** any instrument item whose controls have ADVANCE and TRIGGER actions, a RUN switch and a step light (Kettle today). While TIMER runs it holds the target's RUN off (a lock, released at STOP: the target's own RUN comes back). On each TIMER step it sends as many ADVANCE actions as reach the step it wants, then one TRIGGER, all on that step's frame.

**The face:**
- **RUN** and **RESET** (back to the pattern's first step on the next step).
- **CLOCK:** DESK (the desk's transport and tempo, which may follow MIDI clock) or OWN (its own **TEMPO**, running with RUN alone).
- **RATE:** ×1 ×2 ×3 ×4 ÷2 ÷3 ÷4 of a sixteenth (the add-on's clock factors).
- **PATTERN:** NORMAL, REVERSE, BOUNCE (forward then back, the end steps once), ODD/EVEN (the odd steps, then the even), SHUFFLE (a seeded order of the steps, kept; a new one each time SHUFFLE is picked), RANDOM (a seeded step each time), CUSTOM (up to 16 steps, recorded by clicking the step row).
- **LENGTH** 1–8 (CUSTOM has its own length).
- **SWING:** every second step 1/3 of a step late.
- **MICRO** and **MULTI** switches apply each step's microtiming (±60 in 1/180 of a step, at most ±1/3 step) and plays (1–8: the step plays on that many steps of the clock before the pattern moves on). Each step's values are edited from the step row: pick a step, set its MICRO and PLAYS.
- **The step row:** eight buttons that light the target's step.

**Notes in** (its MIDI channel, the computer keys, a RECIPE track aimed at it): C D E F G A B♭ B pick steps 1–8 in any octave, as the add-on's MIDI mode does. While running, the picked step plays on the next step and the pattern goes on from its place; other notes do nothing. Stopped, a step's note plays it at once and any other note plays the pattern's next step.

**Not taken:** the jacks (Clock out, Cycle out, Trigger in, Reset in: the desk's transport, MIDI clock and RESET stand in), the add-on's MIDI CCs for length, pattern and clock factor, its screen settings and V/Oct calibration, and alignment (not needed).

```
## Desk — Phase DK13: TIMER, a step-order clock for a step sequencer (the user's request, 2026-12-17; docs/desk/PLAN.md DK13)
- [ ] DK13.1 (feature, kit) The step-order clock in the desk host (deps: DK11.6)
- [ ] DK13.2 (feature) TIMER on the desk (deps: DK13.1, DK10.3)
- [ ] DK13.3 TIMER's manual (deps: DK13.2)
- [ ] DK13.4 Try TIMER with Kettle [HUMAN] (deps: DK13.3)
- [ ] DK13.5 Phase DK13 verifier sign-off, feature mode (deps: DK13.1, DK13.2, DK13.3)
```

### DK14 — SUPPER: the desk's song arranger (scene controller)
The user asked (2026-12-20) for "a scene controller: a sequencer that can shift a full scene, load and start a full desk, or load a saved setting for an instrument", so that a whole song can be made on the desk; it should reach every item through one common hook rather than code per instrument, after a look at how the sequencers reach items now. SUPPER is that item (D-202). A meal served course by course: a song played section by section.

**How the sequencers reach items now (read 2026-12-20).** In the host it is done well: sequencers write to one sink (`SeqSink`: notes, locks, LFO offsets, actions, program changes, indicators), every event on its frame, no allocation, a lock's base kept and given back (`Dests`). On the page it is not: the desk decides what an item can do by its class (`soundOf`, `restoreSound`, the scene checks, `recipeEnv`'s item list, `resolver.plays` and `dest` each test `instanceof` for RECIPE, FERMENT, TIMER, a MIDI device, a pedal), TIMER's targets come from a table that names Kettle, and a sequencer can only hold a value for a while (a lock), never change a sound for good. Program changes reach outside gear only. SUPPER needs all of that, so it comes first.

**The common hook (`ItemHook`, every desk item has one).** What any item can do, asked of the item instead of tested on its class:
- `name`, `kind`; `controls()`: the controls a sequencer may set, lock, move or press (knobs, switches, buttons, actions);
- `notes`: where its notes go (instruments, note-playing pedals, FERMENT, TIMER, a MIDI device);
- `sound()`, `restore(s)`: its whole sound now, and putting one back (as `soundOf`/`restoreSound` did). (Built so in DK14.1: a scene's sounds are still checked by kind (`DEFS`/`FACE_CHECK` in main.ts), because the check runs before the scene's items exist; no `check` on the hook.)
- `compile(s)`: a sound as what the host can apply on a frame: parameter values, patch cables and data blocks for an engine (absent where a sound is page-only, e.g. a sequencer's or a pedal face's own state);
- `reflect(s)`: show a sound the host has already applied (knobs, the program's name) without writing to the engine again;
- `programs()`: its stored programs (id, name), for "load program X";
- `steps`: a step sequencer of its own that TIMER can drive (count, step light, ADVANCE, TRIGGER, RUN), replacing the table;
- `patterns`: a pattern sequencer (RECIPE) SUPPER can cue;
- `follows`: whether it can follow the desk clock.
The desk code (scenes, sounds over a reload, RECIPE/FERMENT/TIMER's item lists, SUPPER) goes through the hook only. Kit code names no instrument: an instrument's hook is built from its `InstrumentDef` and its `ProgramsView`.

**New host operations (kit, `SeqSink`):** `set` (a value written for good on a frame: it becomes the control's base, so a lock over it comes back to the new value), `cable` (a patch cable of an engine on a frame), `data` (a data block, at the block that holds the frame), `mute` (an engine's output to its cables muted or not, a 5 ms ramp), `cue` (a pattern sequencer starts pattern N from its first step on the frame), `tempo` (the desk tempo from that block; a ramp is a tempo each block) and `stop` (the transport stops after the frame).

**SUPPER's song:**
- **Taking sounds.** A section's **Take** copies every item's sound from the desk through the hook (program and patch, values, a face's or a sequencer's own state) into the section: one "sound" change an item, replaced when taken again. ▶ on a section while stopped puts it on the desk at once (to hear it). (Built so in DK14.4: the sounds live in the section itself, not in a separate list of snapshots; send levels and the OUTPUT level are not taken.)
- **Sections** (Intro, Verse, …): a name, a colour and a length (bars × beats per bar, 1–64 bars; a bar is 1–16 beats, 4 by default). What happens at its first beat:
  - **items:** for each item, keep (default), its taken sound, a stored program (a link: editing that program changes the song), mute or unmute (a mute lasts until a section unmutes it or SUPPER leaves the desk);
  - **patterns:** a RECIPE (or any item with `patterns`) starts a pattern or a chain;
  - **sets:** any control of any item to a value (an instrument's own RUN, a pedal's bypass, Kettle's TEMPO, …), or an action pressed (RESET, TRIGGER);
  - **ramps:** any knob of any item from a value to another over the section (or over N bars), linear or curved, written each block;
  - **tempo:** keep, a tempo, or a ramp to a tempo over the section;
- **The song (arrangement):** a list of entries, each a section × repeats (1–64) and what follows it: the next entry, another entry (go to, for a loop: once, or every time), stop, or the end of the song (stop or loop to the start). One section can be used in several entries.
- **Desk scenes in the song** (a set list): an entry may load a desk scene instead of a section. This is not seamless: the transport stops, the desk changes (SUPPER stays, with its song), and when every engine is ready the transport starts again at the next entry if AUTO START is on. Sections that come after it reach the new desk's items by slot.

**Playing it:**
- **SONG:** PLAY on the desk plays the song from its first entry (or from the entry picked as the start); STOP stops; the playhead shows entry, repeat, bar and beat. Picking an entry while running jumps there at the next bar (or at once: a quantize setting).
- **LIVE:** the transport runs; a section is launched by a click, a computer key (1–9, 0) while SUPPER has the keys, a MIDI note on its channel (C3 = section 1, up by semitones) or a MIDI program change (program n = section n+1); it starts at the next bar, beat, the playing section's end, or at once (QUANTIZE). The playing section loops until another is launched (or follows its entry's follow action if FOLLOW is on).
- **Stopped:** a click on a section applies it at once (to audition a section's sound).
- **The host does the timing.** The page compiles the song through the hooks into a program (every section's sets, cables, data, mutes, cues, ramps, tempi) whenever the song or the desk changes; SUPPER runs in the host on the desk transport and applies it on the exact frame of each section's first beat, so a note on that beat plays with the new sound. What only the page can do (a pedal face's state, a sequencer's own saved state, a desk scene) the page does when the host reports the section start (a block or so later), and the page reflects the new sounds on the panels.
- **Saving:** SUPPER's song is its sound: kept over a reload, in desk scenes and in its own song file (export, import).

**Not taken (yet):** per-section time signature changes in the transport (a section's bar length is SUPPER's own), recording a song from live launches, MIDI song position to entries beyond "beats since START", and a timeline view (the song is a list).

```
## Desk — Phase DK14: SUPPER, the desk's song arranger (the user's request, 2026-12-20; docs/desk/PLAN.md DK14)
- [ ] DK14.1 (feature, kit) The common item hook: ItemHook on every desk item; scenes, sounds over a reload, RECIPE/FERMENT/TIMER's lists and the resolver go through it; TIMER's targets from `steps` (deps: DK13.5)
- [ ] DK14.2 (feature, kit) Host operations for timed changes: set, cable, data, mute, cue, tempo, stop (deps: DK14.1)
- [ ] DK14.3 (feature, kit) SUPPER's engine in the host: the song model, sections, entries, repeats, follow actions, live launches with quantize, ramps, tempo; reports (deps: DK14.2)
- [ ] DK14.4 (feature) SUPPER on the desk: snapshots, sections, the song, SONG and LIVE, compile through the hooks, reflect, saving (deps: DK14.3)
- [ ] DK14.5 (feature) Desk scenes in the song, MIDI and keys for live launches, song files (deps: DK14.4)
- [ ] DK14.6 SUPPER's manual (deps: DK14.5)
- [ ] DK14.7 Make a song with SUPPER [HUMAN] (deps: DK14.6)
- [ ] DK14.8 Phase DK14 verifier sign-off, feature mode (deps: DK14.1, DK14.2, DK14.3, DK14.4, DK14.5, DK14.6)
```
