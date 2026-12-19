// DK14.1: the common item hook (D-202). Every desk item answers what it can do through
// `hook`: its sound (as scenes keep it), its stored programs, its controls as host
// destinations, and a sound compiled for the host: every programmable control at the
// engine's index, every input jack's cable, the program's data blocks. The desk code that
// reads sounds and lists items for sequencers asks the hook, not the item's class.
import { readFileSync } from "node:fs";
import { expect, test, type Page } from "@playwright/test";

type Sound = { program?: string; patch?: unknown; values?: Record<string, number | boolean>; face?: unknown };
type Engine = { sets: [number, number][]; cables: [number, number][]; data: { k: number; values: number[] }[] };
type Hook = {
  plays: boolean;
  steps?: { steps: number; light: number };
  controls(): { id: string }[];
  keys?(): unknown;
  running(): boolean;
  dest(id: string): { slot: number; param: number; min: number; max: number } | undefined;
  sound(): Sound | undefined;
  restore(s: Sound): void;
  compile?(s: Sound): Engine | undefined;
  reflect?(s: Sound): void;
  programs?(): { id: string; name: string }[];
  program?(id: string): Sound | undefined;
};
type Mod = { hook: Hook; synth?: { indexOf(id: string): number; params: string[]; patchCount: number } };
type W = { desk: { slots: (Mod | undefined)[]; view: { set(v: object): void } } };
const item = (slot: number, kind: string, x: number, y: number) => ({ slot, kind, x, y, midi: "off", theme: "desk" });
const KINDS = ["fivefold", "kettle", "skillet", "colander", "whisk"];

async function open(page: Page, items: ReturnType<typeof item>[], audio = false): Promise<void> {
  await page.setViewportSize({ width: 1600, height: 1000 });
  await page.goto("./desk/");
  await page.evaluate((items) => {
    localStorage.clear();
    localStorage.setItem("desk.v1", JSON.stringify({ v: 3, items, theme: "black" }));
  }, items);
  await page.reload();
  await page.evaluate(() => (window as unknown as W).desk.view.set({ x: 10, y: 10, zoom: 0.3 }));
  if (!audio) return;
  await page.getByRole("button", { name: "Start audio" }).click();
  await expect(page.locator("#audio-status")).toHaveAttribute("data-state", "running");
  const slots = items.filter((it) => it.slot < 16).map((it) => it.slot);
  await expect.poll(() => page.evaluate((s) => s.every((k) => !!(window as unknown as W).desk.slots[k]?.synth), slots), { timeout: 15_000 }).toBe(true);
}

test("every instrument's hook keeps its sound, lists its programs and gives one as a sound", async ({ page }) => {
  await open(page, KINDS.map((k, i) => item(i, k, (i % 3) * 2600, Math.floor(i / 3) * 1600)));
  const got = await page.evaluate((n) => {
    const out = [];
    for (let k = 0; k < n; k++) {
      const h = (window as unknown as W).desk.slots[k]!.hook;
      const list = h.programs!();
      const second = h.program!(list[1].id)!;
      h.restore(second);
      const now = h.sound()!;
      out.push({ plays: h.plays, keys: !!h.keys, steps: h.steps ?? null, count: list.length, second: list[1], picked: now.program, same: JSON.stringify(now.patch) === JSON.stringify(second.patch) });
    }
    return out;
  }, KINDS.length);
  for (const [i, g] of got.entries()) {
    expect(g.plays, KINDS[i]).toBe(true);
    expect(g.keys, KINDS[i]).toBe(true);
    expect(g.count, KINDS[i]).toBeGreaterThan(1);
    expect(g.picked, KINDS[i]).toBe(g.second.id);
    expect(g.same, KINDS[i]).toBe(true);
    // Only Kettle has a step sequencer TIMER can drive.
    expect(g.steps === null, KINDS[i]).toBe(KINDS[i] !== "kettle");
  }
  for (const [i, k] of KINDS.entries()) await expect(page.locator(`#program-name-slot${i + 1}`), k).toHaveText(got[i].second.name);
});

test("pedals, sequencers, devices, Output and Input answer through the same hook", async ({ page }) => {
  await open(page, [item(0, "probe", 0, 0), item(1, "crumb", 900, 0), item(16, "output", 1800, 0), item(18, "recipe", 0, 900), item(19, "ferment", 0, 1800), item(20, "timer", 0, 2700)]);
  const got = await page.evaluate(() => {
    const s = (window as unknown as W).desk.slots;
    const h = (k: number) => s[k]!.hook;
    return {
      probe: { plays: h(0).plays, controls: h(0).controls().length, values: !!h(0).sound()?.values },
      crumb: { plays: h(1).plays, controls: h(1).controls().length, values: !!h(1).sound()?.values, programs: !!h(1).programs },
      output: { plays: h(16).plays, sound: h(16).sound() ?? null, controls: h(16).controls().length },
      recipe: { plays: h(18).plays, keys: !!h(18).keys, face: h(18).sound()?.face !== undefined },
      ferment: { plays: h(19).plays, keys: !!h(19).keys, face: h(19).sound()?.face !== undefined },
      timer: { plays: h(20).plays, keys: !!h(20).keys, face: h(20).sound()?.face !== undefined },
    };
  });
  expect(got.probe).toEqual({ plays: false, controls: got.probe.controls, values: true });
  expect(got.probe.controls).toBeGreaterThan(0);
  expect(got.crumb).toEqual({ plays: false, controls: got.crumb.controls, values: true, programs: false });
  expect(got.output).toEqual({ plays: false, sound: null, controls: 0 });
  // RECIPE takes the keys but no track plays it; FERMENT and TIMER do both.
  expect(got.recipe).toEqual({ plays: false, keys: true, face: true });
  expect(got.ferment).toEqual({ plays: true, keys: true, face: true });
  expect(got.timer).toEqual({ plays: true, keys: true, face: true });
});

test("the desk asks the hook, not the item's class, for sounds and for what sequencers reach", () => {
  const src = readFileSync("src/desk/main.ts", "utf8");
  const body = (start: string) => {
    const i = src.indexOf(start);
    expect(i, start).toBeGreaterThanOrEqual(0);
    const j = src.indexOf("\n}\n", i);
    return src.slice(i, j);
  };
  for (const f of ["function restoreSound", "function saveSounds", "function capture(", "function recipeEnv(", "function timerEnv("]) expect(body(f), f).not.toMatch(/instanceof (Recipe|Ferment|Timer|Device|Pedal|Fivefold|Kettle|Skillet|Colander|Whisk|Output|Input|Probe)Module/);
  expect(src).not.toMatch(/STEPPED|kindControls|engineOf/);
});
