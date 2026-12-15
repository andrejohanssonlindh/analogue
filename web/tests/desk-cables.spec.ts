// R2c, DK1.3: CV cables between desk items (D-085), as they were between rack slots. A drag
// from a jack to a jack on another item makes one; it is listed in the top bar, drawn
// across the desk (following items as they move and the view as it zooms), kept across
// reloads, and sent to the engine host; an input takes one plug (desk or own cable).
import { expect, test, type Locator, type Page } from "@playwright/test";
import { deskJson } from "./support/desk";

const slot = (page: Page, i: number) => page.locator(`.slot[data-slot="${i}"]`);
const jack = (page: Page, i: number, id: string) => slot(page, i).locator(`[data-jack="${id}"]`);

async function drag(page: Page, a: Locator, b: Locator): Promise<void> {
  const p = (await a.boundingBox())!;
  const q = (await b.boundingBox())!;
  await page.mouse.move(p.x + p.width / 2, p.y + p.height / 2);
  await page.mouse.down();
  await page.mouse.move(p.x + p.width / 2 + 20, p.y + p.height / 2 + 20, { steps: 4 });
  await page.mouse.move(q.x + q.width / 2, q.y + q.height / 2, { steps: 8 });
  await page.mouse.up();
}

async function start(page: Page, slots: (string | null)[]): Promise<void> {
  await page.setViewportSize({ width: 3440, height: 1392 });
  await page.goto("./desk/");
  await page.evaluate((v) => {
    localStorage.clear();
    localStorage.setItem("desk.v1", v);
  }, deskJson(slots));
  await page.reload();
}

test("a drag between two Kettles makes a desk cable: listed, drawn, kept, and removed", async ({ page }) => {
  await start(page, ["kettle", "kettle", null, null]);
  await drag(page, jack(page, 0, "out_trigger"), jack(page, 1, "in_trigger"));
  const items = page.locator(".desk-cables li[data-desk-cable]");
  await expect(items).toHaveCount(1);
  await expect(items.first()).toContainText(/Kettle 1 .* → Kettle 2 /);
  await expect(page.locator(".desk-cable-layer path")).toHaveCount(1);
  await expect(jack(page, 1, "in_trigger")).toHaveAttribute("data-desk-cable", "true");
  // Not a cable inside slot 1's own bay (same jack id there).
  expect(await page.evaluate(() => window.desk.slots[0]!.bay!.get())).toEqual({});
  // Either way round: from an input to another slot's output.
  await drag(page, jack(page, 0, "in_velocity"), jack(page, 1, "out_vca_eg"));
  await expect(items).toHaveCount(2);
  await page.reload();
  await expect(items).toHaveCount(2);
  await expect(page.locator(".desk-cable-layer path")).toHaveCount(2);
  // An own cable into a desk-patched input replaces the desk cable.
  await drag(page, jack(page, 1, "out_vco1"), jack(page, 1, "in_trigger"));
  await expect(items).toHaveCount(1);
  expect(await page.evaluate(() => window.desk.slots[1]!.bay!.get())).toHaveProperty("in_trigger");
  // And a desk cable into it replaces the own cable.
  await drag(page, jack(page, 0, "out_trigger"), jack(page, 1, "in_trigger"));
  await expect(items).toHaveCount(2);
  expect(await page.evaluate(() => window.desk.slots[1]!.bay!.get())).not.toHaveProperty("in_trigger");
  // Remove from the list.
  await page.locator(".desk-cables summary").click();
  await page.getByRole("button", { name: /Remove desk cable Kettle 1 .*→ Kettle 2 / }).first().click();
  await expect(items).toHaveCount(1);
  // Removing an item drops its cables.
  await page.getByRole("button", { name: "Remove Kettle 2" }).click();
  await page.getByRole("button", { name: "Confirm: remove Kettle 2 from the desk" }).click();
  await expect(items).toHaveCount(0);
  await expect(page.locator(".desk-cable-layer path")).toHaveCount(0);
});

test("DK8.11: select a jack on one item, then one on another: a desk cable (Kettle and Colander, either way)", async ({ page }) => {
  await start(page, ["kettle", "kettle", "colander", null]);
  const items = page.locator(".desk-cables li[data-desk-cable]");
  const pressed = page.locator('.slot .pb-socket[aria-pressed="true"]');
  await jack(page, 1, "out_trigger").click();
  await expect(jack(page, 1, "out_trigger")).toHaveAttribute("aria-pressed", "true");
  await jack(page, 2, "in_trigger").click();
  await expect(items).toHaveCount(1);
  await expect(items.first()).toContainText(/Kettle 2 .* → Colander 3 /);
  await expect(pressed).toHaveCount(0);
  expect(await page.evaluate(() => [window.desk.slots[1]!.bay!.get(), window.desk.slots[2]!.bay!.get()])).toEqual([{}, {}]);
  // From an input to an output: Colander to the first Kettle.
  await jack(page, 2, "in_vco1").click();
  await jack(page, 0, "out_vco_eg").click();
  await expect(items).toHaveCount(2);
  await expect(items.nth(1)).toContainText(/Kettle 1 .* → Colander 3 /);
  await expect(pressed).toHaveCount(0);
  // A jack of the same direction on another item moves the selection there...
  await jack(page, 0, "out_vca").click();
  await jack(page, 1, "out_vca").click();
  await expect(jack(page, 0, "out_vca")).toHaveAttribute("aria-pressed", "false");
  await expect(jack(page, 1, "out_vca")).toHaveAttribute("aria-pressed", "true");
  // ...and then a jack in the same bay makes that item's own cable.
  await jack(page, 1, "in_vca_cv").click();
  expect(await page.evaluate(() => window.desk.slots[1]!.bay!.get())).toEqual({ in_vca_cv: "out_vca" });
  await expect(items).toHaveCount(2);
  // A dummy plug stays in its own bay.
  await jack(page, 0, "none").click();
  await jack(page, 2, "in_cutoff").click();
  await expect(items).toHaveCount(2);
  expect(await page.evaluate(() => window.desk.slots[2]!.bay!.get())).toEqual({});
  await jack(page, 2, "in_cutoff").click();
  // With nothing selected, a tap on a desk-patched input still removes its cable.
  await jack(page, 2, "in_trigger").click();
  await expect(items).toHaveCount(1);
});

test("DK8.4: an item's patch bay flips to the left and back; cables follow; kept over a reload", async ({ page }) => {
  await start(page, ["kettle", "kettle", null, null]);
  await drag(page, jack(page, 0, "out_trigger"), jack(page, 1, "in_trigger"));
  const side = (i: number) =>
    slot(page, i).evaluate((c) => {
      const panel = c.querySelector(".slot-body > .panel")!.getBoundingClientRect();
      const bay = c.querySelector(".slot-body > .patchbay")!.getBoundingClientRect();
      return bay.right <= panel.left + 1 ? "left" : bay.left >= panel.right - 1 ? "right" : "overlap";
    });
  const ends = () =>
    page
      .locator(".desk-cable-layer path")
      .first()
      .evaluate((el) => {
        const p = el as SVGPathElement;
        const m = p.getScreenCTM()!;
        return [0, p.getTotalLength()].map((l) => {
          const q = p.getPointAtLength(l);
          return { x: m.a * q.x + m.c * q.y + m.e, y: m.b * q.x + m.d * q.y + m.f };
        });
      });
  const onJack = async () => {
    const b = (await jack(page, 0, "out_trigger").boundingBox())!;
    const c = { x: b.x + b.width / 2, y: b.y + b.height / 2 };
    return Math.min(...(await ends()).map((e) => Math.hypot(e.x - c.x, e.y - c.y)));
  };
  expect(await side(0)).toBe("right");
  const flip = slot(page, 0).getByRole("button", { name: "Patch bay to the left" });
  await flip.click();
  expect(await side(0)).toBe("left");
  expect(await side(1)).toBe("right");
  await expect(slot(page, 0).getByRole("button", { name: "Patch bay to the right" })).toBeVisible();
  await expect.poll(onJack).toBeLessThan(2);
  expect((await page.evaluate(() => window.desk.items())).map((i) => i.bay)).toEqual(["left", undefined]);
  await page.reload();
  expect(await side(0)).toBe("left");
  await expect.poll(onJack).toBeLessThan(2);
  // One button per item with a bay.
  await expect(page.getByRole("button", { name: /^Patch bay to the/ })).toHaveCount(2);
  await slot(page, 0).getByRole("button", { name: "Patch bay to the right" }).click();
  expect(await side(0)).toBe("right");
  expect((await page.evaluate(() => window.desk.items()))[0].bay).toBeUndefined();
});

test("DK8.9: on a narrow screen each item keeps its bay's side", async ({ page }) => {
  await page.setViewportSize({ width: 900, height: 800 });
  await page.goto("./desk/");
  await page.evaluate(() => {
    localStorage.clear();
    const it = (slot: number, x: number, bay?: string) => ({ slot, kind: "kettle", x, y: 0, midi: "off", theme: "desk", ...(bay ? { bay } : {}) });
    localStorage.setItem("desk.v1", JSON.stringify({ v: 2, items: [it(0, 0, "left"), it(1, 2400)], theme: "black" }));
  });
  await page.reload();
  for (const [i, want] of [[0, "left"], [1, "right"]] as const) {
    const got = await slot(page, i).evaluate((c) => {
      const panel = c.querySelector(".slot-body > .panel")!.getBoundingClientRect();
      const bay = c.querySelector(".slot-body > .patchbay")!.getBoundingClientRect();
      return bay.right <= panel.left + 1 ? "left" : bay.left >= panel.right - 1 ? "right" : "other";
    });
    expect(got, `slot ${i}`).toBe(want);
  }
});

test("output to output and an input without a cable are refused", async ({ page }) => {
  await start(page, ["kettle", "kettle", null, null]);
  await drag(page, jack(page, 0, "out_trigger"), jack(page, 1, "out_trigger"));
  await expect(page.locator(".desk-cables li[data-desk-cable]")).toHaveCount(0);
});

test("R5: a cable being dragged to another item is drawn above that item, not behind it", async ({ page }) => {
  await start(page, ["kettle", "kettle", null, null]);
  const p = (await jack(page, 0, "out_trigger").boundingBox())!;
  const q = (await jack(page, 1, "in_trigger").boundingBox())!;
  await page.mouse.move(p.x + p.width / 2, p.y + p.height / 2);
  await page.mouse.down();
  await page.mouse.move(p.x + p.width / 2 + 20, p.y + p.height / 2 + 20, { steps: 4 });
  await page.mouse.move(q.x + q.width / 2, q.y + q.height / 2, { steps: 8 });
  await expect(slot(page, 0).locator(".pb-dragging")).toHaveCount(1);
  const z = (i: number) => slot(page, i).evaluate((el) => getComputedStyle(el).zIndex);
  // The source item paints over every other item and the desk's cable layer while the drag
  // lasts: touching it brought it to the front.
  const layer = await page.locator(".desk-cable-layer").evaluate((el) => Number(getComputedStyle(el).zIndex));
  expect(Number(await z(0))).toBeGreaterThan(layer);
  expect(Number(await z(1)) || 0).toBeLessThan(layer);
  await page.mouse.up();
  await expect(page.locator(".desk-cable-layer path")).toHaveCount(1);
});

test("a desk cable shows in both items' cable lists; tapping its input removes it", async ({ page }) => {
  await start(page, ["kettle", "whisk", null, null]);
  await drag(page, jack(page, 0, "out_trigger"), jack(page, 1, "in_trigger"));
  const deskCables = page.locator(".desk-cables li[data-desk-cable]");
  await expect(deskCables).toHaveCount(1);
  // Each slot's own list names it, with a Remove button; both sockets read as patched.
  for (const i of [0, 1]) {
    await expect(slot(page, i).locator(".pb-list li.pb-external")).toHaveCount(1);
    await expect(slot(page, i).locator(".pb-list li.pb-external")).toContainText(/Kettle 1 .* → Whisk 2 /);
  }
  await expect(jack(page, 1, "in_trigger")).toHaveAttribute("data-patched", "true");
  await expect(jack(page, 0, "out_trigger")).toHaveAttribute("data-patched", "true");
  // Tapping the receiving input removes it, as for a slot's own cable.
  await jack(page, 1, "in_trigger").click();
  await expect(deskCables).toHaveCount(0);
  await expect(slot(page, 1).locator(".pb-list li.pb-external")).toHaveCount(0);
  await expect(jack(page, 1, "in_trigger")).toHaveAttribute("data-patched", "false");
  // Again, removed from the sending slot's list.
  await drag(page, jack(page, 0, "out_trigger"), jack(page, 1, "in_trigger"));
  await expect(deskCables).toHaveCount(1);
  await slot(page, 0).locator(".pb-menu summary").click();
  await expect(slot(page, 0).locator(".pb-menu summary")).toHaveText("Cables: 1");
  await slot(page, 0).locator(".pb-list li.pb-external").getByRole("button", { name: /Remove/ }).click();
  await expect(deskCables).toHaveCount(0);
  // Tapping the sending output does not remove it (an output feeds many cables): it selects.
  await drag(page, jack(page, 0, "out_trigger"), jack(page, 1, "in_trigger"));
  await jack(page, 0, "out_trigger").click();
  await expect(deskCables).toHaveCount(1);
});

test("DK1.3: a desk cable ends on its jacks, within a pixel, after an item moves and the view zooms", async ({ page }) => {
  await start(page, ["kettle", "kettle", null, null]);
  await drag(page, jack(page, 0, "out_trigger"), jack(page, 1, "in_trigger"));
  await expect(page.locator(".desk-cable-layer path")).toHaveCount(1);
  const ends = () =>
    page.locator(".desk-cable-layer path").evaluate((el) => {
      const p = el as SVGPathElement;
      const m = p.getScreenCTM()!;
      const at = (l: number) => {
        const q = p.getPointAtLength(l);
        return { x: m.a * q.x + m.c * q.y + m.e, y: m.b * q.x + m.d * q.y + m.f };
      };
      return [at(0), at(p.getTotalLength())];
    });
  const centre = async (i: number, id: string) => {
    const b = (await jack(page, i, id).boundingBox())!;
    return { x: b.x + b.width / 2, y: b.y + b.height / 2 };
  };
  const near = async () => {
    const [a, b] = await ends();
    const p = await centre(0, "out_trigger");
    const q = await centre(1, "in_trigger");
    // Either end may be the source; each lands on one of the two jacks.
    const d = (u: { x: number; y: number }, v: { x: number; y: number }) => Math.hypot(u.x - v.x, u.y - v.y);
    return Math.max(Math.min(d(a, p), d(a, q)), Math.min(d(b, p), d(b, q)));
  };
  const base = await near();
  expect(base).toBeLessThan(1);
  // Move item 2 by its grip; the cable follows.
  const grip = page.getByRole("button", { name: /^Move Kettle 2/ });
  const g = (await grip.boundingBox())!;
  await page.mouse.move(g.x + g.width / 2, g.y + g.height / 2);
  await page.mouse.down();
  await page.mouse.move(g.x + g.width / 2 + 150, g.y + g.height / 2 + 300, { steps: 5 });
  await page.mouse.up();
  expect(Math.abs((await near()) - base)).toBeLessThan(1);
  // Zoom the view (button and wheel); still on the jacks, at the new scale.
  await page.getByRole("button", { name: "Zoom out" }).click();
  await expect.poll(async () => Math.abs((await near()) - base * 0.8)).toBeLessThan(1);
  await page.getByRole("button", { name: "Zoom to 100 %" }).click();
  await expect.poll(async () => Math.abs((await near()) - base)).toBeLessThan(1);
});

test("DK1.3: after a zoom, the cable in the hand starts on its jack and ends at the pointer", async ({ page }) => {
  await start(page, ["kettle", "kettle", null, null]);
  // Each way of zooming: the buttons, Fit and the wheel (over the empty desk).
  const vp = (await page.locator(".desk-viewport").boundingBox())!;
  const zooms: [string, () => Promise<void>][] = [
    ["Zoom out", () => page.getByRole("button", { name: "Zoom out" }).click()],
    ["100 %", () => page.getByRole("button", { name: "Zoom to 100 %" }).click()],
    ["Zoom in", () => page.getByRole("button", { name: "Zoom in" }).click()],
    ["Fit", () => page.getByRole("button", { name: "Fit every item in view" }).click()],
    [
      "wheel",
      async () => {
        await page.mouse.move(vp.x + vp.width - 30, vp.y + vp.height - 30);
        await page.mouse.wheel(0, -120);
      },
    ],
  ];
  for (const [name, zoom] of zooms) {
    await zoom();
    const b = (await jack(page, 0, "out_trigger").boundingBox())!;
    const from = { x: b.x + b.width / 2, y: b.y + b.height / 2 };
    // Whole pixels: WebKit delivers the pointer at whole pixels.
    const to = { x: Math.round(from.x + 140), y: Math.round(from.y + 90) };
    await page.mouse.move(from.x, from.y);
    await page.mouse.down();
    await page.mouse.move(to.x, to.y, { steps: 6 });
    const [a, z] = await slot(page, 0)
      .locator("path.pb-dragging")
      .evaluate((el) => {
        const p = el as SVGPathElement;
        const m = p.getScreenCTM()!;
        const at = (l: number) => {
          const q = p.getPointAtLength(l);
          return { x: m.a * q.x + m.c * q.y + m.e, y: m.b * q.x + m.d * q.y + m.f };
        };
        return [at(0), at(p.getTotalLength())];
      });
    expect(Math.hypot(a.x - from.x, a.y - from.y), `${name}: start`).toBeLessThan(1);
    expect(Math.hypot(z.x - to.x, z.y - to.y), `${name}: end`).toBeLessThan(1);
    await page.keyboard.press("Escape");
    await page.mouse.up();
  }
});

test("a press on a desk cable over the empty desk moves the desk (cables take no pointer)", async ({ page }) => {
  await start(page, ["kettle", "kettle", null, null]);
  await drag(page, jack(page, 0, "out_trigger"), jack(page, 1, "in_trigger"));
  // Kettle 2 far below, so the cable crosses empty desk.
  await page.getByRole("button", { name: "Zoom out" }).click();
  await page.getByRole("button", { name: "Zoom out" }).click();
  const grip = page.getByRole("button", { name: /^Move Kettle 2/ });
  const g = (await grip.boundingBox())!;
  await page.mouse.move(g.x + g.width / 2, g.y + g.height / 2);
  await page.mouse.down();
  await page.mouse.move(g.x + g.width / 2 + 200, g.y + g.height / 2 + 500, { steps: 5 });
  await page.mouse.up();
  // A point on the cable with nothing but the desk under it.
  const p = await page.locator(".desk-cable-layer path").evaluate((el) => {
    const path = el as SVGPathElement;
    const m = path.getScreenCTM()!;
    const n = path.getTotalLength();
    for (let k = 1; k < 40; k++) {
      const q = path.getPointAtLength((n * k) / 40);
      const x = m.a * q.x + m.c * q.y + m.e;
      const y = m.b * q.x + m.d * q.y + m.f;
      const under = document.elementFromPoint(x, y);
      if (under && (under.classList.contains("desk-surface") || under.classList.contains("desk-viewport"))) return { x, y };
    }
    return null;
  });
  expect(p).not.toBeNull();
  const v0 = await page.evaluate(() => window.desk.view.view);
  await page.mouse.move(p!.x, p!.y);
  await page.mouse.down();
  await page.mouse.move(p!.x + 60, p!.y + 30, { steps: 4 });
  await page.mouse.up();
  const v1 = await page.evaluate(() => window.desk.view.view);
  expect(v1.x - v0.x).toBeCloseTo(60, 0);
  expect(v1.y - v0.y).toBeCloseTo(30, 0);
});
