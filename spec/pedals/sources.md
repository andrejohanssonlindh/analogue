# Pedal sources

The desk's pedals (docs/desk/PLAN.md, DK3–DK5) are ported from the user's own FXboard
project; a read-only copy sits in refs/fxboard (gitignored). They are post-original
features (CLAUDE.md "feature tasks"): no hardware facts, no SPEC work. Each pedal's
controls.json cites the FXboard file its parameters and DSP come from.

| ID | Item | Status | Used for |
|---|---|---|---|
| FX | FXboard: engine/src/kinds.rs (parameter lists, ranges, curves, UI hints), engine/src/nodes/*.rs (DSP and tests), ui/src/faces/common.ts (chassis, footswitch and lamp) | read 2026-12-13 | every pedal's controls, its DSP and its face |
| DK | docs/desk/PLAN.md and the DECISIONS entries it names | ours | test pedals and controls the desk adds (bypass) |
| GL | The user's granular looper's owner's manual (the user's PDF in docs/, gitignored; pages cited as GL p.N): its controls, the effects' one-line descriptions, the hold sampler, the phrase looper, the MIDI map | read 2026-12-14 | CRUMB (DK9): what each control and effect does; every algorithm is ours (D-173) |
