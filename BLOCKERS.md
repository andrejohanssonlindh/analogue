# BLOCKERS

Tasks that failed after the retry budget (3 substantially different approaches),
marked `[!]` in TASKS.md. Each entry has enough detail to resume without re-running.

<!-- Entry format:
## <task ID> Title (YYYY-MM-DD)
Approaches tried:
1. ... -> result (measured numbers / error output)
2. ...
3. ...
Diagnosis: what is known about why it fails.
Needed to unblock: information, tool, or human decision.
-->

## P1.1 Obtain sources (2026-12-10) — RESOLVED 2026-12-11 (user approved downloads; see spec/sources.md)
Blocked on: user approval to download. Downloading files needs explicit permission
from the user, asked in chat on 2026-12-10, no answer yet.
Done so far: candidate sources located by web search and logged with links and status in
spec/sources.md (commit 0148aea). refs/ is empty. Not found online: the original CEM3320/
CEM3310 datasheets, and full text of Välimäki & Huovilainen 2007 and D'Angelo &
Välimäki 2013 (IEEE paywall); substitutes are named in spec/sources.md.
Unblock: user says yes (then download the "located" items into refs/ and log them), or the
user puts the files into refs/ themselves. Then set P1.1 back to [ ].

## P5.8 Real ngspice run (2026-12-11) — RESOLVED: user said yes to installing ngspice; now task P5.8a
P5.8 is done through its comparison-report branch (D-027: continuous-time cross-check).
A SPICE run of a behavioural OTA cascade would also need ngspice installed, which needs
the user's approval (asked in chat 2026-12-11, no answer yet). D-027 explains why a
behavioural netlist would mostly re-encode the same equations.
Needed to unblock: user says yes to installing ngspice, or no (close this entry).

## P9.5 Native CPU threshold not met (2026-12-11) — RESOLVED: user chose (a), thresholds re-based (D-043)
Threshold: cpu.native_realtime_factor ≥ 40× (5 voices, 4x filter, full modulation, one
core). Measured with crates/engine/examples/engine_bench.rs (reports/cpu-bench.json):
- before P9.5: 5.00× (4,167 ns per output sample);
- after three approaches: 7.36× at 4x, 10.26× at 2x (2,829 / 2,030 ns). Details in
  D-042.
Tried:
1. ladders in SIMD lanes, four voices per vector (5.0 → 6.5×; matches the scalar
   ladders to −97 dB);
2. per-sample math cuts (poly-mod constants, one exp per output sample for the cutoff;
   coefficient interpolation reached 7.7× but was rejected: −37 dB under 5 kHz cutoff
   FM, against the −60 dB solver threshold);
3. skipping settled knob smoothers (no gain under full modulation).
Why it cannot be met as specified: the 40× budget is 521 ns per output sample. The
ladder calls alone cost about 600 ns (two 4-lane vectors × 4 sub-samples × 76 ns).
cpu.wasm_desktop_realtime_factor ≥ 15× is out of reach for the same reason, since
WASM runs slower than native.
Options for the user:
(a) Re-base the CPU thresholds on what playing needs, e.g. native ≥ 5× and WASM desktop
    ≥ 3× at 4x. Keep the phone test (H3, 2x ≤ 50 % of the audio quantum) as the real
    gate. Needs a DECISIONS entry.
(b) Make 2x the default quality (10.3× native). This trades the filter accuracy chosen
    in D-028.
(c) A new task for a cheaper ladder solver (e.g. predictor-only, no Newton step), to be
    re-measured against every filter threshold. Uncertain gain, perhaps 1.5–2×.
Blocks: P9.6 and everything after it. Nothing else is runnable meanwhile, except the
HUMAN tasks.

## P10.4 Web MIDI with a virtual input (2026-12-11) — NOTE, not blocking
- The dev PC has no virtual MIDI port: no loopMIDI-style driver, and none is installed
  without the user's say. So web/tests/input.spec.ts replaces navigator.requestMIDIAccess
  with an API-level fake input. That covers parsing, the channel filter and routing in
  web/src/input/midi.ts. It does not cover the browser's MIDI stack.
- A real device is checked by the user (H3 / P14.4).

## DK3.5 Desk CPU budget not met (2026-12-14) — RESOLVED: user chose (a), budget re-based to 2.2x (D-162)
Acceptance: WASM real-time factor ≥ 3 for 4 instruments + 5 pedals at 48 kHz (docs/desk/PLAN.md).
Measured by web/bench/desk-bench.spec.ts (`npm --prefix web run test:cpu -- desk-bench`, dev PC, desktop Chromium, one engine host, offline render, best of 3 × 5 s). Each instrument plays its first factory program (Fivefold five held notes, Kettle and Whisk their sequencers, Colander PLAY, Skillet a held note); all five pedals in one chain at their wet defaults.
Alone: Fivefold 5.2x (19 % of real time), Kettle 20.4x, Skillet 16.2x, Colander 15.2x, Whisk 14.6x (6–7 % each), the five pedals together 77.9x (1.3 %). The parts add up to the whole: the host adds nothing measurable.
Approaches tried:
1. The plan's desk at default settings (the four costliest: Fivefold, Whisk, Colander, Skillet + 5 pedals) -> 2.56x (39 % of the audio thread). Every instrument + 5 pedals: 2.27x; with Fivefold on its P10.5 stress patch: 2.26x.
2. Every instrument on its CPU fallback settings (InstrumentDef.settings.lower; only Fivefold has one, 4x -> 2x filter oversampling, D-043) -> 2.94x.
3. The plan's own fallback, a second host for the pedals -> not worth building: the pedals are 1.3 % of the load, and every worklet node of one AudioContext runs on the same render thread, so a second host adds latency without adding a thread. Also checked for a cheaper setting on the other four: none; each runs fixed 4x oversampling at 48 kHz (crates/<id>/src, `Factor::X4` below 50 kHz).
Diagnosis: the budget is spent by the instruments (a mono instrument costs more than one Fivefold voice), not by the pedals or the host. 3x is not reachable without changing instruments.
Needed to unblock (the user's decision):
(a) Set the desk budget to what a full desk measures, e.g. 2.5x (40 % of the audio thread on the dev PC), as P9.5 was re-based (D-043): a threshold in tests/thresholds.toml enforced by the bench. Smallest change; a full desk already plays with headroom here.
(b) Give Kettle, Skillet, Colander and Whisk a quality setting (4x or 2x oversampling) with a CPU fallback, as Fivefold has: about 2x cheaper each by Fivefold's 28 % figure scaled up, likely > 3x for the desk; changes their sound at 2x and touches their aliasing tests (four model tasks).
(c) Profile and optimise the instruments' engines: open-ended; renders must stay identical or goldens change.
Recommendation: (a) now, (b) later if a slower machine drops out.
