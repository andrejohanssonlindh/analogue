// DK1.1, DK1.2: the desk. A surface you pan (drag the empty desk, two fingers) and zoom
// (wheel about the pointer, pinch, − / + / 100 % / Fit), with instruments placed anywhere
// (Add, drag by the grip, Remove after a second click). The view and the items are kept;
// items saved without a place open two by two, with their MIDI channels, themes and
// cables (M6).
import AxeBuilder from "@axe-core/playwright";
import { expect, test, type Page } from "@playwright/test";
import { deskItems } from "./support/desk";

type View = { x: number; y: number; zoom: number };
type Item = { slot: number; kind: string; x: number; y: number; midi: string; theme: string };
interface DeskApi {
  view: { view: View; set(v: View): void; save(): void; toDesk(x: number, y: number): { x: number; y: number } };
  items(): Item[];
  add(kind: string): number;
  rects(): { x: number; y: number; w: number; h: number }[];
}
const rects = (page: Page) => page.evaluate(() => (window as unknown as { desk: DeskApi }).desk.rects());
const view = (page: Page) => page.evaluate(() => (window as unknown as { desk: DeskApi }).desk.view.view);
const items = (page: Page) => page.evaluate(() => (window as unknown as { desk: DeskApi }).desk.items());

async function fresh(page: Page, storage: Record<string, unknown> = {}): Promise<void> {
  await page.setViewportSize({ width: 1600, height: 1000 });
  await page.goto("./desk/");
  await page.evaluate((s) => {
    localStorage.clear();
    for (const [k, v] of Object.entries(s)) localStorage.setItem(k, JSON.stringify(v));
  }, storage);
  await page.reload();
  await expect(page.getByRole("heading", { name: "Desk" })).toBeVisible();
}

/** A point on the empty desk, in page coordinates (below every item). */
async function emptySpot(page: Page): Promise<{ x: number; y: number }> {
  const vp = (await page.locator(".desk-viewport").boundingBox())!;
  return { x: vp.x + vp.width - 40, y: vp.y + vp.height - 40 };
}

test("the wheel zooms about the pointer; dragging the empty desk pans", async ({ page }) => {
  await fresh(page);
  await page.evaluate(() => (window as unknown as { desk: DeskApi }).desk.add("kettle"));
  const p = await emptySpot(page);
  const before = await page.evaluate(([x, y]) => (window as unknown as { desk: DeskApi }).desk.view.toDesk(x, y), [p.x, p.y]);
  await page.mouse.move(p.x, p.y);
  await page.mouse.wheel(0, -300);
  await expect.poll(async () => (await view(page)).zoom).toBeGreaterThan(1.2);
  const z = (await view(page)).zoom;
  const after = await page.evaluate(([x, y]) => (window as unknown as { desk: DeskApi }).desk.view.toDesk(x, y), [p.x, p.y]);
  // The desk point under the pointer stays under it, to within a pixel on screen.
  expect(Math.abs(after.x - before.x) * z).toBeLessThan(1);
  expect(Math.abs(after.y - before.y) * z).toBeLessThan(1);
  // The wheel over a knob turns the knob instead.
  await page.getByRole("button", { name: "Fit every item in view" }).click();
  const knob = page.locator('.desk-item [data-control="tempo"]');
  const zoom0 = (await view(page)).zoom;
  await knob.hover();
  await page.mouse.wheel(0, -100);
  expect((await view(page)).zoom).toBe(zoom0);
  // Pan.
  const v0 = await view(page);
  await page.mouse.move(p.x, p.y);
  await page.mouse.down();
  await page.mouse.move(p.x - 120, p.y - 70, { steps: 5 });
  await page.mouse.up();
  const v1 = await view(page);
  expect(v1.x - v0.x).toBeCloseTo(-120, 0);
  expect(v1.y - v0.y).toBeCloseTo(-70, 0);
});

test("DK8.1: the grid pans with the view; Shift + wheel zooms in small steps", async ({ page }) => {
  await fresh(page);
  const p = await emptySpot(page);
  const grid = () => page.locator(".desk-viewport").evaluate((e) => getComputedStyle(e).backgroundPosition);
  const g0 = await grid();
  // The grid moves with the desk: dragging the empty desk moves both.
  await page.evaluate(() => (window as unknown as { desk: DeskApi }).desk.view.set({ x: 0, y: 0, zoom: 1 }));
  await page.mouse.move(p.x, p.y);
  await page.mouse.down();
  await page.mouse.move(p.x - 13, p.y - 7, { steps: 3 });
  await page.mouse.up();
  expect(await grid()).toBe("-13px -7px");
  expect(g0).not.toBe("");
  // A plain wheel notch against a Shift one (Chromium on Windows sends Shift + wheel as
  // deltaX; others as deltaY): the Shift step is under a quarter of the plain one.
  const step = async (shift: boolean, dx: number, dy: number) => {
    await page.evaluate(() => (window as unknown as { desk: DeskApi }).desk.view.set({ x: 0, y: 0, zoom: 1 }));
    await page.locator(".desk-viewport").dispatchEvent("wheel", { deltaX: dx, deltaY: dy, deltaMode: 0, shiftKey: shift, clientX: p.x, clientY: p.y, bubbles: true, cancelable: true });
    return Math.abs(Math.log((await view(page)).zoom));
  };
  const plain = await step(false, 0, -100);
  expect(plain).toBeGreaterThan(0.1);
  for (const [dx, dy] of [[0, -100], [-100, 0]] as const) {
    const fine = await step(true, dx, dy);
    expect(fine).toBeGreaterThan(0);
    expect(fine).toBeLessThan(plain / 4);
  }
});

test("DK8.2: the Add menu is in groups, each with its heading", async ({ page }) => {
  await fresh(page);
  await page.locator(".desk-add summary").click();
  const menu = page.getByRole("group", { name: "Add to the desk" });
  const want: Record<string, string[]> = {
    Instruments: ["Fivefold", "Kettle", "Skillet", "Colander", "Whisk", "Curdle"],
    Effects: ["Sieve", "Bitcrush", "Chorus", "Reverb", "Delay", "Fray"],
    Recorders: ["Tape", "Reel"],
    "Loopers and samplers": ["Tangle", "Spool", "Crumb"],
    Sequencers: ["Recipe", "Ferment", "Timer", "Supper"],
    "Outside gear": ["MIDI device"],
    Desk: ["Output", "Input"],
  };
  const groups = menu.getByRole("group");
  await expect(groups).toHaveCount(Object.keys(want).length);
  for (const [name, kinds] of Object.entries(want)) {
    const g = menu.getByRole("group", { name });
    await expect(g.getByRole("heading", { name })).toBeVisible();
    await expect(g.getByRole("button")).toHaveText(kinds.map((k) => new RegExp(`^${k}`)));
  }
  await menu.getByRole("button", { name: "Add Reel" }).click();
  await expect(page.locator(".desk-add")).not.toHaveAttribute("open", "");
  expect((await items(page)).map((i) => i.kind)).toEqual(["reel"]);
});

test("DK8.9: every kind in the Add menu adds itself", async ({ page }) => {
  // Twenty-odd items one after another: about 15 s alone in WebKit, more under a full run.
  test.slow();
  await fresh(page);
  const kinds = await page.locator(".desk-add-list button[data-add]").evaluateAll((bs) => bs.map((b) => (b as HTMLElement).dataset.add!));
  expect(kinds.length).toBeGreaterThan(15);
  // More kinds than the desk's 16 engine slots (CU1.5): each engine item is removed again
  // once it is there; the others stay.
  const kept: string[] = [];
  for (const kind of kinds) {
    await page.locator(".desk-add summary").click();
    await page.locator(`.desk-add-list button[data-add="${kind}"]`).click();
    await expect.poll(async () => (await items(page)).some((i) => i.kind === kind), kind).toBe(true);
    const it = (await items(page)).find((i) => i.kind === kind)!;
    if (it.slot < 16) {
      await page.evaluate((s) => (window as unknown as { desk: { remove(s: number): void } }).desk.remove(s), it.slot);
      await expect.poll(async () => (await items(page)).some((i) => i.kind === kind), kind).toBe(false);
    } else kept.push(kind);
  }
  expect((await items(page)).map((i) => i.kind).sort()).toEqual(kept.sort());
});

test("DK8.9: a desk saved before panels grew is spread out once, keeping its order; a newer desk is left as it is", async ({ page }) => {
  const it = (slot: number, kind: string, x: number, y: number) => ({ slot, kind, x, y, midi: "off", theme: "desk" });
  const old = [it(0, "kettle", 0, 0), it(1, "skillet", 900, 0), it(2, "colander", 0, 450), it(3, "whisk", 900, 450)];
  const overlaps = (r: { x: number; y: number; w: number; h: number }[]) =>
    r.flatMap((a, i) => r.slice(i + 1).filter((b) => a.x < b.x + b.w && b.x < a.x + a.w && a.y < b.y + b.h && b.y < a.y + a.h)).length;
  await fresh(page, { "desk.v1": { items: old, theme: "black" } });
  await expect.poll(async () => overlaps(await rects(page))).toBe(0);
  const after = await items(page);
  // Order kept: the left column stays left of the right one, the top row above the bottom.
  const at = (k: string) => after.find((i) => i.kind === k)!;
  expect(at("kettle").x).toBeLessThan(at("skillet").x);
  expect(at("colander").x).toBeLessThan(at("whisk").x);
  expect(at("kettle").y).toBeLessThan(at("colander").y);
  expect(at("skillet").y).toBeLessThan(at("whisk").y);
  // Once: saved as the new version, and a reload leaves it.
  const saved = await page.evaluate(() => JSON.parse(localStorage.getItem("desk.v1")!));
  expect(saved.v).toBe(3);
  await page.reload();
  expect(await items(page)).toEqual(after);
  // A newer desk keeps its overlap (the user put them there).
  await fresh(page, { "desk.v1": { v: 3, items: old, theme: "black" } });
  expect((await items(page)).map((i) => [i.x, i.y])).toEqual(old.map((i) => [i.x, i.y]));
});

test("−, +, 100 % and Fit; Fit frames every item; the view is kept over a reload", async ({ page }) => {
  await fresh(page);
  for (const k of ["kettle", "skillet", "whisk"]) {
    await page.evaluate((kind) => (window as unknown as { desk: DeskApi }).desk.add(kind), k);
    // Spread them out: each new one goes to the middle of the view, so pan between.
    await page.evaluate(() => {
      const d = (window as unknown as { desk: DeskApi }).desk;
      const v = d.view.view;
      d.view.set({ ...v, x: v.x - 1500 });
    });
  }
  const zoom = page.getByRole("group", { name: "Zoom" });
  await zoom.getByRole("button", { name: "Zoom to 100 %" }).click();
  expect((await view(page)).zoom).toBe(1);
  await zoom.getByRole("button", { name: "Zoom in" }).click();
  expect((await view(page)).zoom).toBeCloseTo(1.25, 6);
  await zoom.getByRole("button", { name: "Zoom out" }).click();
  await zoom.getByRole("button", { name: "Zoom out" }).click();
  expect((await view(page)).zoom).toBeCloseTo(0.8, 6);
  await zoom.getByRole("button", { name: "Fit every item in view" }).click();
  const vp = (await page.locator(".desk-viewport").boundingBox())!;
  const cells = page.locator(".desk-item");
  await expect(cells).toHaveCount(3);
  for (let i = 0; i < 3; i++) {
    const b = (await cells.nth(i).boundingBox())!;
    expect(b.x).toBeGreaterThanOrEqual(vp.x - 1);
    expect(b.y).toBeGreaterThanOrEqual(vp.y - 1);
    expect(b.x + b.width).toBeLessThanOrEqual(vp.x + vp.width + 1);
    expect(b.y + b.height).toBeLessThanOrEqual(vp.y + vp.height + 1);
  }
  await expect(page.locator(".desk-zoom-value")).toHaveText(`${Math.round((await view(page)).zoom * 100)} %`);
  // Kept: saved a moment after the view settles...
  await page.evaluate(() => (window as unknown as { desk: DeskApi }).desk.view.set({ x: -321, y: 45, zoom: 0.5 }));
  await expect.poll(() => page.evaluate(() => localStorage.getItem("desk.view.v1"))).toBe(JSON.stringify({ x: -321, y: 45, zoom: 0.5 }));
  await page.reload();
  expect(await view(page)).toEqual({ x: -321, y: 45, zoom: 0.5 });
  // ... and when the page goes away straight after a change.
  await page.evaluate(() => (window as unknown as { desk: DeskApi }).desk.view.set({ x: 12, y: -34, zoom: 0.75 }));
  await page.reload();
  expect(await view(page)).toEqual({ x: 12, y: -34, zoom: 0.75 });
  // The surface grows with its items.
  const w = await page.locator(".desk-surface").evaluate((el) => (el as HTMLElement).offsetWidth);
  const far = Math.max(...(await rects(page)).map((r) => r.x + r.w));
  expect(w).toBeGreaterThanOrEqual(Math.max(6000, far + 2000));
});

test("two fingers on the empty desk pinch-zoom about their middle", async ({ page }) => {
  await fresh(page);
  const p = await emptySpot(page);
  const mid = { x: p.x - 200, y: p.y - 200 };
  await page.evaluate(() => (window as unknown as { desk: DeskApi }).desk.view.set({ x: 10, y: 10, zoom: 0.5 }));
  const before = await page.evaluate(([x, y]) => (window as unknown as { desk: DeskApi }).desk.view.toDesk(x, y), [mid.x, mid.y]);
  await page.evaluate(
    ([mx, my]) => {
      const vp = document.querySelector(".desk-viewport")!;
      const ev = (type: string, id: number, x: number, y: number) =>
        vp.dispatchEvent(new PointerEvent(type, { pointerId: id, pointerType: "touch", clientX: x, clientY: y, bubbles: true, isPrimary: id === 11 }));
      ev("pointerdown", 11, mx - 50, my);
      ev("pointerdown", 12, mx + 50, my);
      for (let k = 1; k <= 10; k++) {
        ev("pointermove", 11, mx - 50 - 5 * k, my);
        ev("pointermove", 12, mx + 50 + 5 * k, my);
      }
      ev("pointerup", 11, mx - 100, my);
      ev("pointerup", 12, mx + 100, my);
    },
    [mid.x, mid.y],
  );
  const v = await view(page);
  // The fingers spread from 100 px to 200 px apart: twice the zoom.
  expect(v.zoom).toBeCloseTo(1, 6);
  const after = await page.evaluate(([x, y]) => (window as unknown as { desk: DeskApi }).desk.view.toDesk(x, y), [mid.x, mid.y]);
  expect(Math.abs(after.x - before.x) * v.zoom).toBeLessThan(1);
  expect(Math.abs(after.y - before.y) * v.zoom).toBeLessThan(1);
});

/** Dispatch touch pointer events as a browser would: down on the element under the point,
 * moves and ups to the element that holds capture (else the one under the point). */
async function touches(page: Page, steps: { type: string; id: number; x: number; y: number }[]): Promise<void> {
  await page.evaluate((steps) => {
    const held = new Map<number, Element>();
    for (const s of steps) {
      const at = document.elementFromPoint(s.x, s.y)!;
      const t = s.type === "pointerdown" ? at : (held.get(s.id) ?? at);
      if (s.type === "pointerdown") held.set(s.id, at);
      t.dispatchEvent(new PointerEvent(s.type, { pointerId: s.id, pointerType: "touch", clientX: s.x, clientY: s.y, bubbles: true, cancelable: true, isPrimary: s.id === 21, buttons: s.type === "pointerup" ? 0 : 1 }));
    }
  }, steps);
}

test("two fingers pan and pinch the desk even when they land on an item; the item under them stops", async ({ page }) => {
  await fresh(page);
  await page.evaluate(() => (window as unknown as { desk: DeskApi }).desk.add("kettle"));
  await page.evaluate(() => (window as unknown as { desk: DeskApi }).desk.view.set({ x: 0, y: 0, zoom: 1 }));
  // Both fingers on Kettle's panel, the first on a knob.
  const knob = page.locator('.desk-item [data-control="vcf_cutoff"]');
  const k = (await knob.boundingBox())!;
  const a = { x: k.x + k.width / 2, y: k.y + k.height / 2 };
  const b = { x: a.x, y: a.y + 120 };
  const value0 = await knob.getAttribute("aria-valuenow");
  const mid = { x: a.x, y: (a.y + b.y) / 2 };
  const before = await page.evaluate(([x, y]) => (window as unknown as { desk: DeskApi }).desk.view.toDesk(x, y), [mid.x, mid.y]);
  const steps: { type: string; id: number; x: number; y: number }[] = [{ type: "pointerdown", id: 21, ...a }, { type: "pointerdown", id: 22, ...b }];
  // Spread from 120 to 180 px about the same middle: zoom × 1.5. The first finger moves up
  // from the knob, which would turn it if the knob still had it.
  for (let i = 1; i <= 6; i++) {
    steps.push({ type: "pointermove", id: 21, x: a.x, y: a.y - 5 * i });
    steps.push({ type: "pointermove", id: 22, x: b.x, y: b.y + 5 * i });
  }
  steps.push({ type: "pointerup", id: 21, x: a.x, y: a.y - 30 }, { type: "pointerup", id: 22, x: b.x, y: b.y + 30 });
  await touches(page, steps);
  const v = await view(page);
  expect(v.zoom).toBeCloseTo(1.5, 6);
  const after = await page.evaluate(([x, y]) => (window as unknown as { desk: DeskApi }).desk.view.toDesk(x, y), [mid.x, mid.y]);
  expect(Math.abs(after.x - before.x) * v.zoom).toBeLessThan(1);
  expect(Math.abs(after.y - before.y) * v.zoom).toBeLessThan(1);
  // The knob under the first finger did not turn with the gesture.
  await expect(knob).toHaveAttribute("aria-valuenow", value0!);
  // Two fingers moving together pan (no zoom): the midpoint moves 80, 40.
  const c = { x: 300, y: 600 };
  const d = { x: 400, y: 600 };
  const pan: { type: string; id: number; x: number; y: number }[] = [{ type: "pointerdown", id: 21, ...c }, { type: "pointerdown", id: 22, ...d }];
  for (let i = 1; i <= 4; i++) {
    pan.push({ type: "pointermove", id: 21, x: c.x + 20 * i, y: c.y + 10 * i });
    pan.push({ type: "pointermove", id: 22, x: d.x + 20 * i, y: d.y + 10 * i });
  }
  pan.push({ type: "pointerup", id: 21, x: c.x + 80, y: c.y + 40 }, { type: "pointerup", id: 22, x: d.x + 80, y: d.y + 40 });
  await touches(page, pan);
  const w = await view(page);
  expect(w.zoom).toBeCloseTo(1.5, 6);
  expect(w.x - v.x).toBeCloseTo(80, 6);
  expect(w.y - v.y).toBeCloseTo(40, 6);
});

test("Add puts an item in the middle of the view; the grip moves it; Remove asks first; kept over a reload", async ({ page }) => {
  await fresh(page);
  await expect(page.locator(".desk-empty")).toBeVisible();
  await page.locator(".desk-add summary").click();
  await page.getByRole("button", { name: "Add Skillet" }).click();
  const cell = page.locator(".desk-item");
  await expect(cell).toHaveCount(1);
  await expect(page.locator(".desk-empty")).toBeHidden();
  const vp = (await page.locator(".desk-viewport").boundingBox())!;
  const b = (await cell.boundingBox())!;
  expect(Math.abs(b.x + b.width / 2 - (vp.x + vp.width / 2))).toBeLessThan(2);
  expect(Math.abs(b.y + b.height / 2 - (vp.y + vp.height / 2))).toBeLessThan(2);
  // Drag by the grip (at 50 %: 100 screen pixels are 200 desk units).
  await page.evaluate(() => (window as unknown as { desk: DeskApi }).desk.view.set({ x: 0, y: 0, zoom: 0.5 }));
  const [it0] = await items(page);
  const grip = page.getByRole("button", { name: /^Move Skillet 1/ });
  const g = (await grip.boundingBox())!;
  await page.mouse.move(g.x + g.width / 2, g.y + g.height / 2);
  await page.mouse.down();
  await page.mouse.move(g.x + g.width / 2 + 100, g.y + g.height / 2 + 50, { steps: 4 });
  await page.mouse.up();
  const [it1] = await items(page);
  expect(it1.x - it0.x).toBe(200);
  expect(it1.y - it0.y).toBe(100);
  // Arrow keys on the grip.
  await grip.focus();
  await page.keyboard.press("ArrowRight");
  expect((await items(page))[0].x).toBe(it1.x + 20);
  await page.reload();
  expect(await items(page)).toEqual([{ slot: 0, kind: "skillet", x: it1.x + 20, y: it1.y, midi: "off", theme: "desk" }]);
  // A second one comes to the front when touched.
  await page.evaluate(() => (window as unknown as { desk: DeskApi }).desk.add("kettle"));
  const z = (sel: string) => page.locator(sel).evaluate((el) => Number(getComputedStyle(el).zIndex));
  await page.locator('.desk-item[data-slot="0"] > .slot-head > h2').click();
  expect(await z('.desk-item[data-slot="0"]')).toBeGreaterThan(await z('.desk-item[data-slot="1"]'));
  // Remove: the first click asks, the second removes.
  const rm = page.getByRole("button", { name: "Remove Skillet 1" });
  await rm.click();
  await expect(page.getByRole("button", { name: "Confirm: remove Skillet 1 from the desk" })).toBeVisible();
  await expect(cell).toHaveCount(2);
  await page.getByRole("button", { name: "Confirm: remove Skillet 1 from the desk" }).click();
  await expect(cell).toHaveCount(1);
  await page.reload();
  expect((await items(page)).map((i) => i.kind)).toEqual(["kettle"]);
});

test("items saved without a place open two by two, with MIDI channels, themes and cables (M6)", async ({ page }) => {
  await fresh(page, {
    "desk.v1": deskItems(["kettle", "skillet", "colander", "whisk"], {
      midi: ["off", "all", "3", "16"],
      theme: [undefined, "silver", undefined, "cream"],
      deskTheme: "navy",
    }),
    "desk.cables.v1": [{ from: 0, out: "out_trigger", to: 3, inp: "in_trigger" }],
  });
  const it = await items(page);
  expect(it.map((i) => [i.slot, i.kind, i.midi, i.theme])).toEqual([
    [0, "kettle", "off", "desk"],
    [1, "skillet", "all", "silver"],
    [2, "colander", "3", "desk"],
    [3, "whisk", "16", "cream"],
  ]);
  // Two by two: 1 right of 0, 2 below 0, 3 right of 2 and below 1, none overlapping.
  const [a, b, c, d] = await rects(page);
  expect(b.x).toBeGreaterThanOrEqual(a.x + a.w);
  expect(c.y).toBeGreaterThanOrEqual(a.y + a.h);
  expect(c.x).toBe(a.x);
  expect(d.x).toBe(b.x);
  expect(d.y).toBe(c.y);
  expect(d.y).toBeGreaterThanOrEqual(b.y + b.h);
  await expect(page.getByRole("combobox", { name: "Desk theme" })).toHaveValue("navy");
  await expect(page.getByRole("combobox", { name: "MIDI channel for Colander 3" })).toHaveValue("3");
  await expect(page.locator(".desk-cables summary")).toHaveText("Desk cables: 1");
  // Programs belong to the instrument, not the slot: one saved on the Kettle page is listed
  // by the desk's Kettle.
  await page.evaluate(async () => {
    const paths = ["/src/kit/programs/store.ts", "/src/kit/programs/patch.ts", "/src/instruments/kettle/instrument.ts"];
    const [store, patch, k] = await Promise.all(paths.map((p) => import(p)));
    new store.ProgramStore(localStorage, k.KETTLE).saveAs("Page Kick", patch.initParams(k.KETTLE));
  });
  await page.reload();
  const kettle = page.locator('.desk-item[data-slot="0"]');
  await kettle.locator(".prog-head").click();
  await expect(kettle.locator(".prog-list")).toContainText("Page Kick");
  await expect(page.locator(".desk-cables li button")).toHaveAttribute("aria-label", /^Remove desk cable Kettle 1 .* → Whisk 4 /);
  // Saved as a desk from now on: a reload keeps the places.
  const places = (await items(page)).map((i) => [i.x, i.y]);
  await page.reload();
  expect((await items(page)).map((i) => [i.x, i.y])).toEqual(places);
});

test("no protected names; axe clean", async ({ page }) => {
  await fresh(page, { "desk.v1": deskItems(["kettle", "skillet", "colander", "whisk"]) });
  await page.evaluate(() => (window as unknown as { desk: DeskApi }).desk.add("fivefold"));
  // An audio cable with its send tag (DK2.1, DK2.2).
  await page.evaluate(() => (window as unknown as { desk: DeskApi }).desk.add("output"));
  await page.getByRole("button", { name: "Audio out of Kettle 1", exact: true }).click();
  await page.getByRole("button", { name: "Audio in of Output", exact: true }).click();
  await expect(page.getByRole("slider", { name: "Send level, Kettle 1 → Output" })).toBeVisible();
  // A pedal's face (DK3.1).
  await page.evaluate(() => (window as unknown as { desk: DeskApi }).desk.add("thru"));
  // DK3.2: a light enclosure with a switch on it (dark ink, the switch's own legend).
  await page.evaluate(() => (window as unknown as { desk: DeskApi }).desk.add("bitcrush"));
  await expect(page.locator(".panel.look-pedal")).toHaveCount(2);
  // The Scenes panel, open (DK2.4).
  await page.getByRole("button", { name: /^Scene:/ }).click();
  await expect(page.getByRole("group", { name: "Scenes" })).toBeVisible();
  const text = (await page.locator("body").innerText()).toLowerCase();
  for (const w of ["prophet", "sequential", "moog", "behringer", "dfam", "mother", "subharmonicon", "labyrinth"]) expect(text).not.toContain(w);
  const r = await new AxeBuilder({ page }).withTags(["wcag2a", "wcag2aa", "wcag21a", "wcag21aa"]).analyze();
  expect(r.violations.map((v) => `${v.id}: ${v.nodes.length} e.g. ${v.nodes[0].target}`)).toEqual([]);
});

test("the lander links the desk", async ({ page }) => {
  await page.goto("./");
  await page.getByRole("link", { name: "desk" }).click();
  await expect(page).toHaveURL(/\/desk\/$/);
});

test("CU1.11: Curdle's dish on the desk, hidden until its header button shows it; the desk keeps which", async ({ page }) => {
  await fresh(page, { "desk.v1": deskItems(["curdle", "curdle"]) });
  const cell = page.locator('.slot[data-slot="0"]');
  const toggle = cell.getByRole("button", { name: "Curdle 1: show the dish" });
  const dish = cell.locator(".dish");
  await expect(toggle).toHaveAttribute("aria-pressed", "false");
  await expect(dish).toBeHidden();
  await toggle.click();
  await expect(toggle).toHaveAttribute("aria-pressed", "true");
  await expect(dish).toBeVisible();
  // Its canvas is sized to its laid-out width, and each item's dish has its own title.
  expect(await dish.locator("canvas").evaluate((c: HTMLCanvasElement) => c.width)).toBeGreaterThan(100);
  await expect(page.locator("#dish-title-slot1")).toHaveCount(1);
  await expect(page.locator("#dish-title-slot2")).toHaveCount(1);
  await expect(page.locator('.slot[data-slot="1"] .dish')).toBeHidden();
  // Kept over a reload.
  await page.reload();
  await expect(cell.locator(".dish")).toBeVisible();
  await expect(page.locator('.slot[data-slot="1"] .dish')).toBeHidden();
  await cell.getByRole("button", { name: "Curdle 1: show the dish" }).click();
  await expect(cell.locator(".dish")).toBeHidden();
  await page.reload();
  await expect(cell.locator(".dish")).toBeHidden();
  expect((await items(page)).every((it) => !("extra" in it))).toBe(true);
});
