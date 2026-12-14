# Pedal sources

The desk's pedals (docs/desk/PLAN.md, DK3–DK5) are ported from the user's own FXboard
project; a read-only copy sits in refs/fxboard (gitignored). They are post-original
features (CLAUDE.md "feature tasks"): no hardware facts, no SPEC work. Each pedal's
controls.json cites the FXboard file its parameters and DSP come from.

| ID | Item | Status | Used for |
|---|---|---|---|
| FX | FXboard: engine/src/kinds.rs (parameter lists, ranges, curves, UI hints), engine/src/nodes/*.rs (DSP and tests), ui/src/faces/common.ts (chassis, footswitch and lamp) | read 2026-12-13 | every pedal's controls, its DSP and its face |
| DK | docs/desk/PLAN.md and the DECISIONS entries it names | ours | test pedals and controls the desk adds (bypass) |
