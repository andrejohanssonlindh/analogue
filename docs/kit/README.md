# The instrument kit

Parts for building another instrument without rebuilding the host, the UI or the tests.
Fivefold, the polysynth at `/fivefold/`, is the first instrument built from these parts
and the reference for every recipe below.

The layout (the whole repo, with the other instruments, the desk and the pedals: `docs/MAP.md`):

```
crates/dsp/            DSP blocks, no_std, no allocation (Rust)
crates/kit/            instrument-neutral engine parts + the WASM ABI (Rust)
crates/engine/         Fivefold's engine (voices, params.rs generated from spec/controls.json)
crates/wasm/           Fivefold's WASM module: one line, kit::export_wasm!(engine::Engine)
web/src/kit/           the browser host and UI, instrument-neutral (TypeScript)
web/src/instruments/fivefold/   Fivefold's page code: definition, settings, panel CSS, audition pages
web/src/lander/        the front page (instrument picker)
web/<id>/index.html    one page per instrument
```

## 1. What you can take

### Rust: `crates/kit`

| Part | What it is | Variants / extension points |
|---|---|---|
| `Instrument` trait (`instrument.rs`) | The contract a WASM host drives: `new(rate, seed)`, parameters by index (`param_id`, `set`, `get`, `load_patch`), notes, a settings array (`SETTINGS` names), `process(&mut [f32])` mono out. Optional, with empty defaults: audio in and stereo out (`AUDIO_IN` 0/2, `AUDIO_OUT` 1/2, `process_audio`, ABI 10, D-147), the host's transport each block (`transport`, DK0.3), MIDI real-time bytes (`midi_realtime`), other MIDI messages (`midi_message`, D-080), patch data blocks (`DATA`, `data`, `set_data`), sample slots (`SAMPLES`, `sample_room`, `sample_loaded`, `sample`: the engine's own storage, made in `new()`, that the host writes a library sample into, or a take it reads back; ABI 11, DK4.2, D-164), jack values for a host patching between instruments (`jack_out`, `set_jack_external`, R2a), read-only `INDICATORS` (`indicator(k)`), patch bay jacks (`JACKS_IN`, `JACKS_OUT`, `set_cable`, `cable`). | Implement it for any engine. Action controls (buttons such as Retune) are parameters set to 1. |
| `export_wasm!` (`instrument_wasm.rs`) | Generates every `inst_*` export (ABI 11; 5 added `inst_midi_realtime`, 6 the indicators `inst_indicator_count`/`inst_indicator`, 7 the patch bay `inst_jack_in_count`/`inst_jack_out_count`/`inst_set_cable`/`inst_cable`, 8 `inst_midi_message` and the data blocks `inst_data_*`, 9 the jack values across instruments `inst_jack_out`/`inst_set_jack_external`/`inst_clear_jack_external`, 10 audio in and stereo out `inst_audio_in_channels`/`inst_audio_out_channels`/`inst_audio_in_ptr` and the transport `inst_transport`, 11 the sample slots `inst_sample_count`/`inst_sample_room`/`inst_sample_loaded`/`inst_sample_frames`/`inst_sample_rate`/`inst_sample_ptr`) for a type that implements `Instrument`. A WASM crate is then three lines. | `ABI_VERSION`, `MAX_FRAMES` (128), `MAX_SETTINGS` (16). Bump the ABI when the export set changes, in `web/src/kit/worklet/processor.ts` (`ABI`) too. |
| `alloc::VoiceAllocator` | Voice assignment: same-note reuse, then the oldest released voice, then steal the oldest; unison mode with low-note priority; `is_held`. | Mono instruments skip it. |
| `arp::Arp` | Arpeggiator: 13 patterns, octaves, internal tempo, division, gate, swing, latch; fixed-size, no allocation. `arp::Panel` holds its control values; `Params::from_panel` builds its parameters. | Add a pattern: a new `Pattern` arm and its readout name (`ARP_PATTERNS` in `web/src/kit/ui/format.ts`). |
| `stepseq::StepSeq<N>` | Step sequencer clock: `N` steps, internal rate (may change every sample), run/stop (start with or without playing the current step), advance, trigger, external clock edges; each step's start reported with its sub-sample time.; `tick_with(rate, host)` adds swing (`set_swing(share, interval_steps)`: pairs of swing intervals stay on the clock, a step crossing a boundary finishes at the other rate), ratchet sub-hits, gate-offs and ties from each step's `Shape`, reported to a `Host` (`begin` for the shape, then `Event::Step`/`Sub`/`Off` in time order with sub-sample times; zero-length steps are begun but not sounded) (S3.2) | The engine owns the step values (pitch, velocity, ...). |
| `gate::{Gate, Pulse}` | Gate and trigger inputs with hysteresis (default 2.5 V on, 1 V off); fixed-length trigger pulses set in seconds (J1). | |
| `law::Law` | Panel units to physical values between two ends: `Shape` linear, exp, squared (fine control low on the knob) or audio (`audio_taper`: −40 dB at 10 %, linear in dB above; V3), the controls.json `curve`; `off_at_min` in the JSON makes a readout say "off" at the lowest position. With feature `check`, `check_laws` compares an instrument's laws with its controls.json in tests (J1); a linear law whose ends are the panel's range is the identity and needs none. web/src/kit/ui/format.ts reads the same curves. | |
| `midicc` | MIDI channel-message helpers for `Instrument::midi_message` (ABI 8, D-080): `Cc14` pairs CC n / n + 32 into 14 bits, `bend` (−1..1), `song_position` (sixteenths) | — |
| `params::DataBlock`, `Instrument::DATA`, `data`, `set_data` | named fixed-length blocks saved with a patch (format v3, D-080): sequencer memory, engine state; generated from controls.json `data`; a block with `memory: true` (S5.2) is the instrument's own memory, set and read the same way but left out of patches; WASM `inst_data_*`, worklet `setData`/`getData`, render CLI and parity renderer apply them | controls.json `data` |
| `midiclock::MidiClock` | MIDI or analog clock follower: START/CONTINUE/STOP, ticks per step possibly fractional (a step between ticks comes as `StepIn(fraction)`), tick-period estimate and timeout (J2). | The instrument maps the events to its sequencer. |
| `mono::MonoNotes` | Monophonic note priority (last, low, high) over 16 held keys, with legato (J3). | |
| `quantize::Scale` | Quantizes 1 V/oct voltages to a cent table above a root; ties go down (J9). | The scales are the instrument's. |
| `clockdiv::ClockDiv`, `Merge` | K integer dividers (1..16) of a pulse stream, from a downbeat after reset; a target advances on the OR (any) or XOR (exactly one) of its assigned dividers (C0.5). | Which dividers drive which target is the instrument's. |
| `patchbay::PatchBay<I, O>` | Cables from `O` outputs to `I` inputs: one cable per input, fan-out allowed; an unpatched input reads its normal. `set_external(inp, Some(v))` drives an input from outside the engine (another instrument's output on the desk, R2a): it reads as patched with that value until cleared; `Instrument::jack_out` / `set_jack_external` expose this to hosts. Inputs read the outputs of the previous sample, so any cable (feedback too) evaluates. A dummy plug is output index `O` (`PatchBay::DUMMY`): it breaks the normal and reads 0 V; it passes through `set_cable`/`cable` and the WASM ABI as that index, and patches write it as `"none"` (S4.3, D-105). | The engine supplies each input's normal and fills the outputs array each sample. |
| `transport::Clock`, `Transport` | the desk transport (DK0.3, D-149): internal 20–10 000 BPM (D-167) or 24-ppq MIDI clock, START/STOP/CONTINUE, song position; `advance(frames)` per block; `transport()` is what engines get. `web/src/kit/audio/transport.ts` is the host's copy of the same rules. | — |
| `probe::Probe` | a stereo pass-through test engine (input × gain + dc, an impulse action; indicators: frames and the transport it was told), not an instrument: `--instrument probe` in the render CLI, `probe-wasm` → `web/public/wasm/probe.wasm` for host tests (DK0.1). | — |
| `params` | `ControlInfo`, `Kind` (knob, wheel, switch, pedal, parameter button) and `quantise`, shared by the generated parameter tables. | |

### Rust: `crates/dsp`

Blocks modelled on specific chips. Each module's header says which circuit it models and
names its DECISIONS entries. They take volts and seconds, not 0..1, so they compose like
the circuit does.

| Module | Block |
|---|---|
| `osc`, `blosc`, `blep`, `minblep_table` | CEM3340-style oscillator: saw, triangle, pulse; band-limited with BLEP/BLAMP or minBLEP; through-zero FM break points |
| `expconv`, `pitch`, `drift` | 1 V/oct exponential converter with tracking error; pitch CV summing; slow drift |
| `filter`, `filter_cv`, `oversample` | 4-pole OTA ladder (linear and nonlinear, `NlLadder4xN` for SIMD voices); cutoff control law; 2x/4x halfband oversampling |
| `env` | CEM3310-style ADSR (RC segments) |
| `ladder_bjt` | bipolar transistor ladder, 4-pole LP/HP, tanh stages, zero-delay secant solve; LP self-oscillation sine; laws in `LadderConfig` (HP resonance `Window`, `Flat` or `InputTaps`: the taps against the input before the feedback, S2.1) (drive, LP onset and k at full, HP resonance as a window or flat with an LP blend, J10; LP bass compensation `lp_comp`, D-199) |
| `decay_env` | attack-decay envelope for percussion (RC, velocity peak and decay scaling, retrigger from the current level) |
| `ad_env` | attack-decay envelope with options: attack lockout, gate hold (attack, hold, decay on release) and a held state; peak 1 (C0.4) |
| `saw_vco` | saw and pulse VCO on `blosc`, both ±5 V; PWM volts −5..+5 → duty 1..99 %; exact 1 V/oct `hz(v, zero_hz)`; phase and reset time exposed for dividers (C2.1) |
| `subdiv` | divide-by-N (1..16) of a VCO's cycle: counts its resets, phase-locked to the sample fraction, band-limited saw and pulse ±5 V; a new N loads at the reload (C2.2) |
| `svf2` | 2-pole state-variable filter (TPT): low-pass with DC gain 1 at any Q, band-pass with unity peak, `morph` LP→BP; integrator inputs saturate at 5 V (bounded under audio-rate modulation) (W2.4) |
| `ringmod`, `softmix`, `tilt` | ring modulator (a·b/ref, soft limit); saturating mixer (audio-taper gain, unity at the centre, soft limit per channel and on the sum); noise with a variable spectral tilt (shelf chain, constant RMS) (W2.2) |
| `wavefold` | smooth sine folder A·sin(g(x+bias)/A) with exact first-order ADAA (W2.3) |
| `tzfm` | sine VCO with thru-zero linear FM (f64 phase, mean pitch kept at any depth) and a triangle that a gate holds at 0 V, band-limited corners and hold edges (W2.1) |
| `butter` | Butterworth low-pass of order 2·S as S biquads: band-limits an output whose voice runs at 1x on a high host rate (C2.10) |
| `blend` | linear VCA, crossfade, two-stream trigger mix (W2.5); `decay_env` gained `DecayOptions` (no velocity-decay scaling, jump to peak) |
| `vco` | triangle/square VCO on `blosc`: ±5 V, exact 1 V/oct, linear FM, hard sync |
| `pink` | white/pink noise source (Kellet filter, rate-independent corners) |
| `softsat` | tanh soft saturation of a sum (mixer into a filter); `soft_limit`, an output stage exact below a knee and bounded by full scale |
| `vca`, `mixer`, `output` | OTA VCA, per-voice mixer, output stage |
| `lfo`, `noise`, `rng` | LFO, seeded white noise, seeded RNG (xoshiro128++), random walk, tolerance profiles |
| `smooth`, `perf`, `denormal`, `fastmath` | parameter smoothing (with stepped mode), glide and bend, denormal flush, fast exp2/tanh/tan with measured error |
| `pmod`, `wmod` | Fivefold's modulation buses (instrument-specific, examples to copy) |

A new instrument whose circuit differs (another filter topology, a VCO with a different
core) adds a module here next to the existing one. It does not change the existing one: Fivefold's
tests and goldens pin its behaviour.

### Web: `web/src/kit`

Every kit module reads the page's instrument from `kit/instrument.ts`. The entry module
registers it first with `useInstrument(def)`.
A page that hosts several kinds (the desk) passes each component its definition instead:
`Panel({ def })`, `new ProgramStore(localStorage, def)`, `new MemoryStore(def)`, the
`def` argument of the patch functions and `host.engine(slot, { def })`, which also maps the
engine's cables and settings by that instrument's tables (S5.1a, D-121, DK1.4).

| Module | What it does | Needs from the instrument |
|---|---|---|
| `instrument.ts` | `InstrumentDef`: id, name, controls, sections, `wasmUrl()`, settings codec, factory programs; `storageKey(name)` | — |
| `audio/runtime.ts` | `AudioRuntime<S>`: AudioContext lifecycle (gesture start, iOS unlock, resume), meter, CPU fallback | `settings.defaults`, `settings.lower` (optional) |
| `audio/host.ts` (`EngineHost`) | the desk host (R2b, DK0.2, D-148): several engines in one worklet ("kit-host"), one stereo output that is the mix. `create(ctx, slots, unwired)`: an engine with no audio cable out plays into the mix (`"mix"`, the default) or is not heard (`"silent"`, the desk's, DK2.6, D-200). `engine(slot, opts)` gives a `Synth` on its own port (it has no output of its own), `remove(slot)`, `setCables([{from, out, to, inp}])` carries CV once per block (D-085), `setAudio([{from, to, gain}])` patches audio (`to` = `OUTPUT` for the mix; resolves to a refusal for a loop), `check(cables)`, `transport({source, bpm, realtime, songPosition})` and `transportState()` (DK0.3), `audioState()` reads the audio cables back (DK2.2), `output({level, limit})` sets the output stage on the mix (`audio/output.ts`: level, then a −1 dBFS limiter and soft clip, DK2.3). `audio/graph.ts` gives the render order; `audio/transport.ts` is the clock. Test page `web/dev/host.html`, with the probe engine | jacks |
| `audio/synth.ts`, `audio/ring.ts`, `worklet/processor.ts` | the AudioWorklet host of any ABI 11 module: SharedArrayBuffer event ring or message-port fallback, `set`, `noteOn/Off`, `action(id)`, `realtime(status)` (MIDI clock/start/stop/continue, from `input/midi.ts` through the router), `midi(status, d1, d2)` (channel messages, song position), `setSettings`, `setSample(k, {l, r, rate})`/`getSample(k)` (sample slots, DK4.2), `debug()` | `wasmUrl()`, `settings.encode/decode` |
| `seq/` (`model.ts`, `engine.ts`, `notes.ts`, `dests.ts`, `core.ts`, `client.ts`, `gen.ts`, `gen-core.ts`, `timer.ts`, `timer-core.ts`, `song.ts`, `song-core.ts`, `order.ts`, `devices.ts`, `devices-send.ts`) | sequencers in the desk host (DK10, D-182). `model.ts`: the program a step sequencer plays (patterns, tracks with a host slot, steps with chords, gate, micro, conditions, retrig, slide, locks; lanes and LFOs as `Dest` = slot, param, min, max), `euclid`, a seeded `Rng`. `engine.ts` `StepSeq`: each block, every event due on its frame (`Block` maps beats to frames, `NoteOffs` keeps one pending off per sounding note). `dests.ts`: the block's `EventQueue` and `Dests`, the table of locked and modulated parameters that keeps each one's own value (base); `EventQueue.select` gives a slot's events by frame, and on one frame sets and cables before notes and actions (D-203). `core.ts` runs one in the worklet on its own port; `client.ts` (`SeqClient`) is the page's side: `program(p)`, `fill(on)`, `sync()`, `onReport`. The host renders an engine with events part way through a block in pieces (`EngineCore.split`). `EngineHost.addSeq(slot, kind, port)` (kind `step`, `gen` or `timer`), `removeSeq`, `destsState`. `gen.ts` `GenSeq` (DK11, D-183, D-185): an algorithmic sequencer, seven modes (DRIFT, WALK, EUCLID, CELLS, ECHO, CHAIN, ARP) in a scale, seeded by hashes of (seed, step, generation), notes in through `input`, a MOD output through the table; `gen-core.ts` runs it in the worklet, `GenClient` in `client.ts` is the page's side. `Dests.route` sends a sequencer's notes aimed at another sequencer to its `input`, on their beat; the host runs a sequencer before those it plays (`HostSeq.aims`, `order.ts` `orderSeqs`, D-188). `devices.ts` (DK12.1, D-189, D-190): MIDI out to outside devices; a sequencer aims at `deviceAim(device, channel)` (ids from `DEVICE_BASE` = 64), its lanes' params are CC numbers; `DeviceOut` turns the block's queued events for those ids into [frame, device, status, d1, d2] records (absolute frames; CCs only on a 7-bit change, at most one per 5 ms; knob values from `EngineHost.deviceSet`, held back while locked) that the host posts as a `midi` reply (`EngineHost.onMidi`); `devices-send.ts` `DeviceSender` sends them on each device's Web MIDI port at the time the frame is heard (`heardAt`, from `getOutputTimestamp`); it keeps each device's sounding notes, and `setPort`, `silence` and `silenceAll` end them with note-offs and All Notes Off (again after the latest scheduled message). `deviceSet(slot, cc, value, send)`: `send` false gives the value without sending it (an item loading). Clock out (DK12.3, D-192): `EngineHost.clockOut(on)`; the host's `ClockTicks` (`audio/transport.ts`) puts START, each tick, STOP and a song position with CONTINUE on their frames as records for `CLOCK_DEVICE` (255); The host posts `DeviceOut.packet()`, the block's records in the smallest of five reused buffers (4 to 1024 records) that holds them (DK12.10). `DeviceSender.setClockPorts` sends them to every clock port (`bytesOf`: one byte for real-time messages). LINE UP (DK12.4, D-193): `EngineHost.lineUp(frames, slots)` delays those engines' outputs in the host (`audio/lineup.ts` `LineDelay`, at most 0.15 s, made off the audio path; `setDelay` crossfades a change over its `fade` frames, 10 ms in the host, DK12.12), and a `MidiPort`'s `shift` (ms) moves its messages from their heard time. Program changes (DK12.6, D-194): a `SeqTrack`'s `program` goes to its slot through `SeqSink.program` when its pattern starts (START, a queued or chained pattern), before the notes on that frame; `Dests` queues it as `EventKind.Midi` 0xC0, which a device sends on the aim's channel. MEASURE (DK12.5, D-195): `EngineHost.onset(threshold, from, until)` reports the first frame the host's input passes a level; `audio/measure.ts` `measureHeard` waits for a quiet input, sends a note at a chosen time, takes the onset frame's heard time less the note's, five times, and gives the median and spread. `timer.ts` `TimerSeq` (DK13.1, D-197): a step-order clock that drives another engine's own step sequencer: it holds the engine's run switch off with a lock and, on each of its steps, sends the engine's advance action (`SeqSink.action`, queued as `EventKind.Action` on the frame) as many times as reach the step it wants, then its trigger action; it reads the engine's step from an indicator at each block (`SeqSink.indicator`, `Dests.indicatorReader`). Patterns (normal, reverse, bounce, odd/even, seeded shuffle and random, custom up to 16), length, rate factors, the desk clock or its own tempo, swing, per-step micro (±60/180 of a step, decided a third of a step ahead) and plays; notes in pick steps by letter (`stepOfNote`). The program names the actions, the run switch, the indicator and the step count. `timer-core.ts` runs it in the worklet; `TimerClient` in `client.ts` is the page's side (`program`, `input`, `reset`). Timed changes for good (DK14.2, D-202): `SeqSink.set` (a value on a frame that becomes the control's base: a lock over it comes back to it), `cable`, `data` (at the block), `mute` (the engine's output, a 5 ms ramp in the host), `cue` (a pattern sequencer starts a pattern from its first step on the frame: `HostSeq.cue`, `StepSeq.cue`; the cued pattern becomes the one asked for), `tempo` (from the next block) and `stop` (after the block); `Dests.ops` is the host's part. `song.ts` `SongSeq` (DK14.3): a song arranger: sections (operations at the first beat, ramps and a tempo ramp from the section's start) played through entries (section × repeats, then the next entry, another once or every time, or STOP; the song's end loops or stops), or LIVE (the section loops; `launch` waits for the quantize: beats from the section's start, its end, or none); `jump`, `apply` (a section at once, stopped); `song-core.ts` runs it in the worklet (reports at once on a section's start; it runs before every other sequencer in a block), `SongClient` in `client.ts` is the page's side (kind `song`); `program(p, place)` tells a playing song where it now is after an edit (`SongPlace`: a removed playing section or entry ends its pass, then the song goes on, DK14.9). | — |
| `audio/fallback.ts` | `QualityGovernor`: lowers settings when the CPU meter stays over budget | `settings.lower` |
| `app/coi.ts` | cross-origin isolation through a service worker (for GitHub Pages) | — |
| `input/notes.ts`, `keyboard.ts`, `keymap.ts`, `midi.ts` | note routing, computer keyboard with a learnable key map, on-screen key strip, Web MIDI in (notes, pitch bend, CC1 mod wheel, CC64 footswitch, all-notes-off, channel filter; `MidiInput.onMessage` hands raw messages to a page that routes them, e.g. one channel per desk item via `handleMidi(router, data, channel)`, R3) | — |
| `programs/patch.ts`, `programs/store.ts` | versioned patch format `<id>-patch`, validation and snapping; with jacks, version 2 adds a `cables` map (D-070); with data blocks (controls.json `data`), version 3 adds a `data` map of fixed-length number blocks (D-080); user programs in localStorage, factory programs read-only | `controls`, `jacks`, `factory()` |
| `programs/memory.ts` | an instrument's `memory` data blocks (S5.2): `MemoryStore` keeps them in localStorage (`<id>.memory.v1`), `memoryText`/`parseMemory` write and validate the whole-memory file `<id>-memory` version 1; the page sends them with `setData` at start and stores them when the engine says they changed | `data` blocks with `memory` |
| `ui/leds.ts` + `leds.css` | rows of lights from one indicator value (D-082): `index` (a step position), `span` (head and length), `bits` (3 bits a light: colour 1–3 and blink); each light announces its state (or the row is `hidden` when the page has its own readout); `onClick` makes them toggle buttons; `at` places them over controls on a panel drawn to scale; colours `--led-off/on/in/c1..c3` | indicators |
| `ui/panel.ts` + `panel.css` | the front panel from the control table: knobs, switches, wheels, buttons; sections (grouped into panel rows when they name a `row`); swipe pages on phones; readouts. Options: `look` "arc" or "scale" (white scale marks, skirted knob; colours are CSS variables) or "pedal" (DK3.1: a desk pedal's enclosure in the def's `pedal.color` with legible ink, screws, a name plate with the def's `name` and `pedal.tagline`, `size: "big"` knobs in a row, and a switch with `footswitch` drawn as a stomp button under a lamp lit `when_off` or `when_on`, moved to the enclosure's foot; a pedal's own face can widen it with `--pedal-width`, DK4.1), `values` (show values under the controls, `showValues()`), `format` (readout override), `def` (another instrument's table, for a page with several). A control with `hidden` (DK4.1) has no element on the face but is set, read and listed in `values()` like any other (a pedal's seed). Controls with `lever` are toggle levers (2-position switches, 3-position stepped knobs). With the table's `layout` and controls' `at` (mm, measured from the original's panel drawing, D-077) the panel is drawn to scale at the original's places above the phone breakpoint (option `place`: a media query, or false); `legend` is the drawn text; buttons are push caps in the "scale" look. A button with `button.mode` is a parameter (D-081): momentary (1 while held, any number of pointers, `touch_latch` for touch screens; with a mouse, Alt-click holds it until the next button press ends and right-click until clicked again, Esc lets go, J15; `LATCH_HELP` is the page help line), cycle (a row of lights) or tristate (long press gives the blinking third state); `hold` adds a second function on a long press or Shift+Enter. A knob's `alt` list gives it second functions (S3.8): while the named momentary buttons are held and the page's flag (`setFlag(name, on)`, e.g. from an engine indicator) is on, the knob shows and sets another control, with that control's name, range and readout. `listen(fn)` (DK10.5) tells others of each change the player makes, as `onChange` does (a sequencer records knob moves through it). Test page: `web/dev/kit.html` | `controls`, `sections`, `layout` |
| `ui/format.ts` | readouts in physical units from each control's value curve | unit strings (below) |
| `ui/programs.ts` | program list: search, load, save, rename, import/export; cables too when given a `CableHost`; data blocks too when given `opts.data` (a `DataHost` the page owns, J5a); `snapshot()` / `restore()` give and take the page's whole sound as a patch with its program id (desk scenes, DK2.4); `reflect()` shows one the engine already has without loading it; `list()` and `snapshotOf(id)` give the stored programs (the desk's item hook, DK14.1) | — |
| `ui/patchbay.ts` + `patchbay.css` | the patch bay: jacks as buttons, cables drawn between them and listed; `onForeignDrop(from, el)` gets a drag that ends on another bay's jack (cables between instruments, R2c); a jack with `cable: false` (the original's MIDI IN) is a socket with a light (`light(id, on)`) that takes no cable and is left out of patches (D-082); drag, tap (select, then target) and keyboard (Enter, Escape, Delete); `--pb-*` colour variables. With a `pos` on every jack: one grid in the original's order, outputs with an inverted legend. A jack with `gate: true` has its legend circled (S4.5). A "Dummy plug" socket after the jacks (`data-jack="none"`) plugs an input with no cable, shown as a stub (S4.3). Option `id` for several bays on a page; option `menu` makes the cable list a dropdown and the status line screen-reader only | `jacks` (controls.json `jacks`, generated into `JACKS`) |
| `samples/library.ts`, `samples/wav.ts`, `ui/samples.ts` | the sample library (DK4.2, D-164): `SampleLibrary` keeps 32-bit float stereo samples with their metadata (id, name, kind take/capture/import, time, frames, rate, source) in IndexedDB (`kit-samples`), asks for persistent storage, imports WAV (PCM 8–32 bits, float 32/64, extensible; mono to both sides) and exports 32-bit float stereo WAV; `SamplesView` is the SAMPLES list (import, export, delete that asks once more). A page hands a sample to an engine with `Synth.setSample` | — |
| `ui/settings.ts` | the settings sheet (dialog, storage, Reset) | a `SettingsForm<S>`: field HTML, `read`, `show` |
| `ui/seed.ts` | the random seed field with New seed (D-123); `AudioRuntime`'s `seed` option passes it to the engine at start | a `seed: string` in its settings; `seedField()`'s html/read/show/wire in its form |
| `ui/keymap.ts`, `ui/extended.ts` | key map editor; Extended features toggle (shows sections marked `extended`) | — |
| `input/midiout.ts` | Web MIDI out of hits: `NoteOut` turns indicator reports (hit count, pitch V at 0 V = note 60, velocity) into note-off/note-on pairs, each ended on its own channel; `MidiOutput` sends them, only while running, to every output or one chosen `port` | indicators `hits`, `pitch_v`, `velocity` |
| `audition/listening.ts` + `listening.css` | the listening page: every factory program with its offline render and live play (program with cables, performance controls to rest, the demo events) | `factory()`; the renders' folder (`tools/instruments.py` `audition`) |

**Readout units** (`ui/format.ts`): `Hz`, `s`, `semitones`, `semitones above …`, `octaves…`,
`octaves per second…`, `% duty`, `gain`, `level`, `normalised`, `fraction…`, `wheel…`,
`noise fraction…`, `arp pattern`, `note division`, `octave span`, `BPM`, `% of step`,
`% swing`, `cents`, `degrees`, `× edge`, `Q`. A new unit is one more line in `formatValue`. A stepped control whose
positions have names lists them in its value block, `"choices": ["A", "B", "C"]`, and the
readout shows the name (the validator checks one name per step).

**Control kinds** (`ui/panel.ts`): `knob`, `switch`, `wheel`, `pedal`, `button`. Variants:
a new kind is a new `build` branch in `Panel`. Sequencer step rows, for example, would be
a section whose controls are knobs. A widget that is not a control (a step-position
light) belongs in the instrument's page code. It reads the engine's **indicators**:
`kit::Instrument::INDICATORS` names read-only states (`indicator(k)`), the worklet posts
them when they change (at most 60 times a second), and `RuntimeOptions.onIndicators`
receives them. Kettle's step lights and RUN button use this (`instruments/kettle/main.ts`).

### Tests you get for free

- `web/tests/instrument-ui.spec.ts` runs for every lander entry (`web/tests/support/instruments.ts`, one line per instrument). It checks:
  - every control on the panel with its role, label, range and section;
  - section order, the page title, and no protected names;
  - axe (WCAG 2.1 A/AA) at three sizes, with the settings sheet open and with extended features on;
  - Tab order, announced values, and the focus ring;
  - settings persist and Reset restores them;
  - program Save as, export in `<id>-patch`, and refusal of bad files;
  - mobile swipe pages, 44 px touch targets, the keyboard strip and the landscape fit.
- `crates/kit` unit tests: the allocator, the arp, `params::quantise`, the `export_wasm!` macro (through `crates/wasm`).
- `tools/fuzz.py --instrument <id>`: random patches and live events against the render CLI, checking for NaN, DC and runaway output.
  - Each control draws its own random stream, so adding a control does not change the other values of a case.
  - Random global settings come from a per-instrument generator in `SETTINGS_MAKERS`; without one, the engine's defaults are used.
- `tools/parity_report.py --instrument <id>`: native vs WASM renders agree (`CASES[<id>]`; `tests/python/test_p10_parity.py` runs every entry).

## 2. Recipe: a new instrument

Each step is small. The order keeps something playable from step 4 on.

1. **Spec.** Write `spec/<id>/controls.json` with the same schema as `spec/controls.json`
   (sections, controls with `panel` range, `value` curve, `scope`, `programmable`).
   Mark unknown hardware facts `UNVERIFIED` and decide them in DECISIONS.md.
2. **Register.** Add a `layout("<id>", "<Name>")` line to `INSTRUMENTS` in `tools/instruments.py`. That gives the standard paths: `spec/<id>/`, `crates/<id>/`, `crates/<id>-wasm/`, `web/src/instruments/<id>/` and `web/public/wasm/<id>.wasm`.
3. **Engine crate.** Add `crates/<id>/`, which depends on `dsp` and `kit`.
   - Run `py -3 tools/gen_patch.py --instrument <id>`. It writes `src/params.rs`, the init patch and the web control table.
   - Implement `kit::Instrument`: `ID`, `PATCH = &params::PATCH_CONTROLS`, `SETTINGS`, and optionally `with_settings`, `setting_range`, `setting_step`, `setting_ok` (a list of values with gaps, such as 1–14, 24, 48; render refuses the others), `SETTLE_S` and `DEFAULT_SEED`.
   - Add the engine to `INSTRUMENTS` in `crates/render/src/main.rs`. The render CLI and fuzz then work with `--instrument <id>`.
4. **WASM crate.** Add `crates/<id>-wasm/` with `kit::export_wasm!(<id>::Engine);`. `crates/wasm/` is the template, with its five ABI tests.
   - `py -3 tools/build_wasm.py` builds every instrument's module to `web/public/wasm/<id>.wasm`.
   - check.py reports each module's size and exports.
5. **Page.** Create `web/<id>/index.html`, `web/src/instruments/<id>/instrument.ts`
   (`useInstrument({...})`), `settings.ts` (an `EngineSettings` codec and a `SettingsForm`),
   `main.ts` (copy Fivefold's and drop what the instrument has no use for) and
   `<id>.css` (the panel grid). Add the page to `vite.config.ts` inputs and an entry to
   `web/src/lander/instruments.ts`. To put it on the desk: `web/src/desk/instruments/<id>.ts` (a
   `SlotModule`, copy Kettle's), an entry in `web/src/desk/modules.ts` and its wiring in
   `web/src/desk/main.ts` (docs/MAP.md §6).
6. **Tests.** Add the instrument's control table to `TABLES` in
   `web/tests/support/instruments.ts`: the generic UI spec then covers it. Add parity
   cases to `CASES` in `tools/parity_report.py` (render options and `"settings": {name: value}`), and a settings generator to `SETTINGS_MAKERS` in
   `tools/fuzz.py` if the engine has settings worth fuzzing. Write unit tests in the engine crate
   (the behaviour the spec names) and one render-based measurement per acceptance
   criterion that needs audio.
7. **Presets** (optional): `presets/<id>/…`, returned by `factory()`.

## 3. Rules that keep the kit reusable

- Kit code names no instrument. Instrument facts (settings, units, presets, panel CSS)
  live in `instruments/<id>/` or the instrument's crate.
- Change a kit part in a way that keeps every instrument's tests green; if an
  instrument needs different behaviour, add an option or a variant (a new module, a
  new `Pattern`, a new control kind), never a branch on the instrument id.
- The WASM ABI is shared: export changes bump `ABI_VERSION` in
  `crates/kit/src/instrument_wasm.rs` and `ABI` in `web/src/kit/worklet/processor.ts`.
