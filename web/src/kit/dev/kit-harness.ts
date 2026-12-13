// Kit test page (web/dev/kit.html): kit parts on a toy instrument, no engine.
// - J6: a panel of parameter buttons; every change is logged on window.changes
//   (web/tests/buttons.spec.ts).
// - J5: the patch model with data blocks, as window.kitPatch (web/tests/kit-patch.spec.ts).
// - J7: rows of lights, as window.leds (web/tests/leds.spec.ts).
// - J8: a patch bay with a jack that takes no cable, as window.bay (web/tests/nocable.spec.ts).
import { useInstrument, type ControlDef, type SectionDef } from "../instrument";
import { defaultData, fromDict, toDict, type Data } from "../programs/patch";
import { copyData, ProgramStore } from "../programs/store";
import { LedRow } from "../ui/leds";
import { Panel, type Value } from "../ui/panel";
import { PatchBayView } from "../ui/patchbay";
import { ProgramsView } from "../ui/programs";

const SECTIONS: readonly SectionDef[] = [{ id: "buttons", label: "Buttons" }];
const base = { section: "buttons", kind: "button" as const, scope: "live", programmable: false, min: 0, default: 0 };
const CONTROLS: readonly ControlDef[] = [
  { id: "level", label: "Level", section: "buttons", kind: "knob", scope: "patch", programmable: true, min: 0, max: 10, default: 5 },
  { ...base, id: "mom_a", label: "Hold A", max: 1, button: { mode: "momentary" } },
  { ...base, id: "mom_b", label: "Hold B", max: 1, button: { mode: "momentary" } },
  { ...base, id: "shift", label: "Shift", max: 1, button: { mode: "momentary", touch_latch: true } },
  { ...base, id: "cyc", label: "Range", max: 3, button: { mode: "cycle" }, hold: { id: "cyc_alt", label: "Alt mode" } },
  { ...base, id: "tri", label: "Envelope", max: 2, button: { mode: "tristate" } },
];

useInstrument({
  id: "toy",
  name: "Toy",
  controls: CONTROLS,
  sections: SECTIONS,
  data: [
    { id: "steps", label: "Step notes", length: 4, min: -5, max: 5, default: 0 },
    { id: "flags", label: "Step flags", length: 2, min: 0, max: 255, default: 1 },
  ],
  wasmUrl: () => "",
  settings: { defaults: {}, encode: () => [], decode: () => ({}), clamp: (s) => s },
});

const changes: [string, Value][] = [];
const w = window as unknown as { changes: typeof changes; kitPatch: unknown };
w.changes = changes;
w.kitPatch = { fromDict, toDict, defaultData };
const panel = new Panel({
  look: "scale",
  place: false,
  onChange: (id, v) => changes.push([id, v]),
});
document.getElementById("panel")!.append(panel.root);
// J15: a button pressed from outside the panel (computer keys on an instrument page).
Object.assign(window, { kitPanel: panel });

const clicks: number[] = [];
const leds = {
  index: new LedRow({ count: 4, mode: "index", label: (i) => `Step ${i + 1}` }),
  span: new LedRow({ count: 4, mode: "span" }),
  bits: new LedRow({ count: 4, mode: "bits" }),
  toggle: new LedRow({ count: 4, mode: "bits", label: (i) => `Track ${i + 1}`, onClick: (i) => clicks.push(i) }),
};
const ledBox = document.createElement("section");
ledBox.setAttribute("aria-label", "Lights");
for (const [k, r] of Object.entries(leds)) {
  r.root.dataset.leds = k;
  ledBox.append(r.root);
}
document.getElementById("panel")!.after(ledBox);
Object.assign(window, { leds, ledClicks: clicks });

const bay = new PatchBayView(
  [
    { id: "out_a", label: "A", direction: "out" },
    { id: "in_b", label: "B", direction: "in" },
    { id: "in_midi", label: "MIDI", direction: "in", cable: false },
    { id: "in_c", label: "C", direction: "in" },
  ],
  () => {},
  { id: "kit-bay" },
);
ledBox.after(bay.root);
Object.assign(window, { bay });

// J5a: programs with data blocks; the page's blocks live here (window.kitData).
let pageData: Data = defaultData();
let programs: ProgramsView | undefined;
const kitData = {
  get: () => copyData(pageData),
  set: (d: Data) => (pageData = copyData(d)),
  /** A page edit (a test stands in for a step editor). */
  change: (d: Data) => {
    pageData = copyData(d);
    programs?.changed();
  },
};
programs = new ProgramsView(new ProgramStore(), panel, () => {}, undefined, { data: kitData, idSuffix: "-kit" });
bay.root.after(programs.root);
Object.assign(window, { kitData });
document.getElementById("ready")!.textContent = "ready";
