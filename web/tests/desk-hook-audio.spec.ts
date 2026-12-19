// DK14.1: the common item hook (D-202) with audio running: a sound compiled for the host,
// every programmable control at the engine's index, every input jack's cable, the program's
// data blocks; controls as host destinations. Chromium (WebKit in CI).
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

test("a sound compiles to every programmable control at the engine's index, the cables and the data", async ({ page }) => {
  await open(page, KINDS.map((k, i) => item(i, k, (i % 3) * 2600, Math.floor(i / 3) * 1600)), true);
  const got = await page.evaluate((n) => {
    const out = [];
    for (let k = 0; k < n; k++) {
      const m = (window as unknown as W).desk.slots[k]!;
      const h = m.hook;
      const sound = h.program!(h.programs!()[1].id)!;
      const e = h.compile!(sound)!;
      const s = m.synth!;
      const ids = e.sets.map(([i]) => s.params[i]);
      out.push({
        sets: e.sets.length,
        patch: s.patchCount,
        inRange: e.sets.every(([i]) => i >= 0 && i < s.patchCount),
        unique: new Set(ids).size === ids.length,
        cables: e.cables.map(([i]) => i),
        outsOk: e.cables.every(([, o]) => o >= -1),
        data: e.data.map((d) => d.k),
        dest: h.dest(s.params[0]),
        index0: s.indexOf(s.params[0]),
        none: h.dest("no_such_control") ?? null,
      });
    }
    return out;
  }, KINDS.length);
  for (const [i, g] of got.entries()) {
    const k = KINDS[i];
    // Every programmable control (the patch part of the engine's table), each once.
    expect(g.sets, k).toBe(g.patch);
    expect(g.inRange && g.unique, k).toBe(true);
    // Every input jack (0, 1, 2, …), patched or not.
    expect(g.cables, k).toEqual(g.cables.map((_, j) => j));
    expect(g.outsOk, k).toBe(true);
    expect(g.dest?.slot, k).toBe(i);
    expect(g.dest?.param, k).toBe(g.index0);
    expect(g.none, k).toBeNull();
  }
  // Instruments with patch bays list their inputs; those with program data blocks send them.
  expect(got[KINDS.indexOf("kettle")].cables.length).toBeGreaterThan(0);
  expect(got[KINDS.indexOf("skillet")].data.length).toBeGreaterThan(0);
  expect(got[KINDS.indexOf("whisk")].data.length).toBeGreaterThan(0);
  expect(got[KINDS.indexOf("fivefold")].data).toEqual([]);
});
