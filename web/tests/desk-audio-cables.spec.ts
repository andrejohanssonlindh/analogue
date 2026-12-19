// DK2.1: audio cables on the desk. Every instrument has an audio OUT, the Output item an
// audio IN (and pedals both, later; a test pass-through stands in for them here). Click or
// Enter on one jack, then on another, or drag between them; an out may feed many ins and an
// in sums many outs; a cable that would close a loop is refused with a message. Audio
// cables are drawn on their own layer, thicker than CV cables, listed in the top bar to
// unplug, and kept across reloads.
import { expect, test, type Locator, type Page } from "@playwright/test";

type Item = { slot: number; kind: string; x: number; y: number; midi: string; theme: string };
const OUT = 16; // the Output item's slot

async function open(page: Page, items: Item[]): Promise<void> {
  await page.setViewportSize({ width: 1600, height: 1000 });
  await page.goto("./desk/");
  await page.evaluate((items) => {
    localStorage.clear();
    localStorage.setItem("desk.v1", JSON.stringify({ v: 3, items, theme: "black" }));
  }, items);
  await page.reload();
  await expect(page.getByRole("heading", { name: "Desk" })).toBeVisible();
  // After the reload: leaving the page saves its own view (pagehide).
  await page.evaluate(() => (window as unknown as { desk: { view: { set(v: object): void } } }).desk.view.set({ x: 10, y: 10, zoom: 0.4 }));
}
const item = (slot: number, kind: string, x: number, y: number): Item => ({ slot, kind, x, y, midi: "off", theme: "desk" });
const jack = (page: Page, name: string) => page.getByRole("button", { name, exact: true });
const list = (page: Page) => page.locator(".desk-audio-cables li[data-audio-cable]");
const paths = (page: Page) => page.locator(".desk-audio-layer path.desk-audio-cable");
const saved = (page: Page) => page.evaluate(() => JSON.parse(localStorage.getItem("desk.audio.v1") ?? "[]"));

async function drag(page: Page, a: Locator, b: Locator): Promise<void> {
  const p = (await a.boundingBox())!;
  const q = (await b.boundingBox())!;
  await page.mouse.move(p.x + p.width / 2, p.y + p.height / 2);
  await page.mouse.down();
  await page.mouse.move(p.x + p.width / 2 + 20, p.y + p.height / 2 + 20, { steps: 4 });
  await page.mouse.move(q.x + q.width / 2, q.y + q.height / 2, { steps: 8 });
  await page.mouse.up();
}

test("DK8.3: audio jacks are drawn as the bay's sockets, named beside; a cable ends at the socket's centre", async ({ page }) => {
  await open(page, [item(0, "kettle", 0, 0), item(OUT, "output", 0, 1400)]);
  const out = jack(page, "Audio out of Kettle 1");
  const bay = page.locator(".pb-socket").first();
  const look = (l: Locator) =>
    l.evaluate((e) => {
      const s = getComputedStyle(e);
      return { radius: s.borderTopLeftRadius, image: s.backgroundImage, w: e.getBoundingClientRect().width, h: e.getBoundingClientRect().height };
    });
  const socket = out.locator(".desk-jack-socket");
  const [a, b] = [await look(socket), await look(bay)];
  expect(a.radius).toBe("50%");
  expect(a.image).toBe(b.image);
  expect(a.w).toBeCloseTo(a.h, 0);
  // The same size as the bay's sockets on the desk.
  expect(Math.abs(a.w - b.w)).toBeLessThan(0.5);
  expect(Math.abs(a.h - b.h)).toBeLessThan(0.5);
  await expect(out.locator(".desk-jack-name")).toHaveText("OUT");
  await expect(jack(page, "Audio in of Output").locator(".desk-jack-name")).toHaveText("IN");
  await out.click();
  await jack(page, "Audio in of Output").click();
  // The drawn cable ends at the sockets' centres (within a pixel and a half on screen), not
  // at the names'.
  const ends = await page.locator(".desk-audio-layer path.desk-audio-cable").first().evaluate((p) => {
    const path = p as SVGPathElement;
    const m = path.getScreenCTM()!;
    return [0, path.getTotalLength()].map((at) => {
      const pt = path.getPointAtLength(at);
      return { x: pt.x * m.a + m.e, y: pt.y * m.d + m.f };
    });
  });
  const centres = [];
  for (const s of [socket, jack(page, "Audio in of Output").locator(".desk-jack-socket")]) {
    const box = (await s.boundingBox())!;
    centres.push({ x: box.x + box.width / 2, y: box.y + box.height / 2 });
  }
  for (const c of centres) expect(Math.min(...ends.map((e) => Math.hypot(e.x - c.x, e.y - c.y)))).toBeLessThan(1.5);
});

test("DK8.9: a header socket takes its item's theme, as its bay's sockets do", async ({ page }) => {
  await open(page, [{ ...item(0, "kettle", 0, 0), theme: "navy" }, item(1, "kettle", 0, 900), item(OUT, "output", 0, 1800)]);
  const image = (l: Locator) => l.evaluate((e) => getComputedStyle(e).backgroundImage);
  for (const slot of [0, 1]) {
    const cell = page.locator(`.desk-item[data-slot="${slot}"]`);
    expect(await image(cell.locator(".desk-jack-socket")), `slot ${slot}`).toBe(await image(cell.locator(".pb-socket").first()));
  }
  // Navy's socket is not the desk's.
  expect(await image(page.locator('.desk-item[data-slot="0"] .desk-jack-socket'))).not.toBe(await image(page.locator('.desk-item[data-slot="1"] .desk-jack-socket')));
});

test("click an out, then an in: an audio cable, listed, drawn thicker than CV cables, kept, unplugged", async ({ page }) => {
  await open(page, [item(0, "kettle", 0, 0), item(OUT, "output", 0, 1400)]);
  await expect(jack(page, "Audio in of Output")).toBeVisible();
  await expect(jack(page, "Audio out of Kettle 1")).toBeVisible();
  // An instrument has no audio in; Output has no audio out.
  await expect(jack(page, "Audio in of Kettle 1")).toHaveCount(0);
  await expect(jack(page, "Audio out of Output")).toHaveCount(0);
  await expect(page.locator(".desk-audio-cables summary")).toHaveText("No audio cables");
  await jack(page, "Audio out of Kettle 1").click();
  await expect(jack(page, "Audio out of Kettle 1")).toHaveAttribute("aria-pressed", "true");
  await jack(page, "Audio in of Output").click();
  await expect(jack(page, "Audio out of Kettle 1")).toHaveAttribute("aria-pressed", "false");
  await expect(list(page)).toHaveCount(1);
  await expect(list(page).first()).toContainText("Kettle 1 → Output");
  await expect(page.locator(".desk-audio-cables summary")).toHaveText("Audio cables: 1");
  await expect(paths(page)).toHaveCount(1);
  expect(await saved(page)).toEqual([{ from: 0, to: -1, gain: 1 }]);
  // Thicker than a CV cable, on a layer of its own.
  const width = await paths(page).first().evaluate((el) => parseFloat(getComputedStyle(el).strokeWidth));
  expect(width).toBeGreaterThan(4);
  await page.reload();
  await expect(list(page)).toHaveCount(1);
  await expect(paths(page)).toHaveCount(1);
  // Unplug from the list.
  await page.locator(".desk-audio-cables summary").click();
  await page.getByRole("button", { name: "Remove audio cable Kettle 1 → Output" }).click();
  await expect(list(page)).toHaveCount(0);
  await expect(paths(page)).toHaveCount(0);
  expect(await saved(page)).toEqual([]);
  // Either way round, and by dragging.
  await drag(page, jack(page, "Audio in of Output"), jack(page, "Audio out of Kettle 1"));
  await expect(list(page)).toHaveCount(1);
  // Removing an item drops its audio cables.
  await page.getByRole("button", { name: "Remove Output" }).click();
  await page.getByRole("button", { name: "Confirm: remove Output from the desk" }).click();
  await expect(list(page)).toHaveCount(0);
  expect(await saved(page)).toEqual([]);
});

test("keyboard: focus a jack, Enter, focus another, Enter; Escape lets go", async ({ page }) => {
  await open(page, [item(0, "kettle", 0, 0), item(OUT, "output", 0, 1400)]);
  await jack(page, "Audio out of Kettle 1").focus();
  await page.keyboard.press("Enter");
  await expect(jack(page, "Audio out of Kettle 1")).toHaveAttribute("aria-pressed", "true");
  await page.keyboard.press("Escape");
  await expect(jack(page, "Audio out of Kettle 1")).toHaveAttribute("aria-pressed", "false");
  await page.keyboard.press("Enter");
  await jack(page, "Audio in of Output").focus();
  await page.keyboard.press("Enter");
  await expect(list(page)).toHaveCount(1);
  await expect(page.locator(".desk-audio-msg")).toContainText("Kettle 1 → Output");
});

test("an out feeds many ins, an in sums many outs; loops and out-to-out are refused with a message", async ({ page }) => {
  // Two test pass-throughs (audio in and out) stand in for pedals.
  await open(page, [item(0, "kettle", 0, 0), item(1, "skillet", 1800, 0), item(2, "probe", 0, 1400), item(3, "probe", 1200, 1400), item(OUT, "output", 0, 2000)]);
  const patch = async (a: string, b: string) => {
    await jack(page, a).click({ timeout: 5000 });
    await jack(page, b).click({ timeout: 5000 });
  };
  await patch("Audio out of Kettle 1", "Audio in of Test pass-through 3");
  await patch("Audio out of Kettle 1", "Audio in of Output"); // fan-out
  await patch("Audio out of Skillet 2", "Audio in of Test pass-through 3"); // summing
  await patch("Audio out of Test pass-through 3", "Audio in of Test pass-through 4");
  await expect(list(page)).toHaveCount(4);
  expect(await saved(page)).toEqual([
    { from: 0, to: 2, gain: 1 },
    { from: 0, to: -1, gain: 1 },
    { from: 1, to: 2, gain: 1 },
    { from: 2, to: 3, gain: 1 },
  ]);
  // 4 → 3 would close the loop 3 → 4 → 3.
  await patch("Audio out of Test pass-through 4", "Audio in of Test pass-through 3");
  await expect(list(page)).toHaveCount(4);
  await expect(page.locator(".desk-audio-msg")).toHaveText("Test pass-through 4 → Test pass-through 3 refused: it would close an audio loop.");
  // Into itself.
  await patch("Audio out of Test pass-through 4", "Audio in of Test pass-through 4");
  await expect(list(page)).toHaveCount(4);
  await expect(page.locator(".desk-audio-msg")).toContainText("audio loop");
  // Out to out.
  await patch("Audio out of Kettle 1", "Audio out of Skillet 2");
  await expect(page.locator(".desk-audio-msg")).toHaveText("Patch an audio out to an audio in.");
  // The same cable twice.
  await patch("Audio out of Kettle 1", "Audio in of Output");
  await expect(list(page)).toHaveCount(4);
  await expect(page.locator(".desk-audio-msg")).toHaveText("Kettle 1 → Output is already patched.");
  // Drawn: one path per cable, ending on the jacks.
  await expect(paths(page)).toHaveCount(4);
});

test("audio cables follow a moved item and the zoom", async ({ page }) => {
  await open(page, [item(0, "kettle", 0, 0), item(OUT, "output", 0, 1400)]);
  // At 100 % the Output is below the view: reaching its jack scrolls the viewport, which the
  // desk turns into a pan.
  await page.evaluate(() => (window as unknown as { desk: { view: { set(v: object): void } } }).desk.view.set({ x: 10, y: 10, zoom: 1 }));
  await jack(page, "Audio out of Kettle 1").click();
  await jack(page, "Audio in of Output").click();
  const ends = () =>
    paths(page)
      .first()
      .evaluate((el) => {
        const p = el as SVGPathElement;
        const m = p.getScreenCTM()!;
        const at = (l: number) => {
          const q = p.getPointAtLength(l);
          return { x: m.a * q.x + m.c * q.y + m.e, y: m.b * q.x + m.d * q.y + m.f };
        };
        return [at(0), at(p.getTotalLength())];
      });
  const centre = async (name: string) => {
    // A cable ends at the jack's socket (DK8.3).
    const b = (await jack(page, name).locator(".desk-jack-socket").boundingBox())!;
    return { x: b.x + b.width / 2, y: b.y + b.height / 2 };
  };
  const off = async () => {
    const [a, b] = await ends();
    const p = await centre("Audio out of Kettle 1");
    const q = await centre("Audio in of Output");
    return Math.max(Math.hypot(a.x - p.x, a.y - p.y), Math.hypot(b.x - q.x, b.y - q.y));
  };
  // The scroll becomes a pan at the next frame (until then the SVG's screen matrix leaves
  // out the viewport's scroll); then the cable is on its jacks.
  await expect.poll(off).toBeLessThan(1);
  expect(await page.locator(".desk-viewport").evaluate((el) => el.scrollTop)).toBe(0);
  const grip = page.getByRole("button", { name: /^Move Output/ });
  const g = (await grip.boundingBox())!;
  await page.mouse.move(g.x + g.width / 2, g.y + g.height / 2);
  await page.mouse.down();
  await page.mouse.move(g.x + g.width / 2 + 200, g.y + g.height / 2 - 100, { steps: 5 });
  await page.mouse.up();
  expect(await off()).toBeLessThan(1);
  await page.getByRole("button", { name: "Zoom in" }).click();
  expect(await off()).toBeLessThan(1);
});

test("one Output per desk: Add offers it only while there is none", async ({ page }) => {
  await open(page, [item(0, "kettle", 0, 0)]);
  await page.locator(".desk-add summary").click();
  await page.getByRole("button", { name: "Add Output" }).click();
  await expect(jack(page, "Audio in of Output")).toBeVisible();
  await page.locator(".desk-add summary").click();
  await expect(page.getByRole("button", { name: "Add Output" })).toBeDisabled();
  // The test pass-through is not in the menu.
  await expect(page.getByRole("button", { name: /Add Test/ })).toHaveCount(0);
});

// DK2.6 (D-200): desks and scenes from before it played an item with no audio cable out
// straight into the mix; on load they are wired to the Output so they sound as before.
test("DK2.6: a desk saved before only-wired-is-heard gets its loose items wired to the Output, once", async ({ page }) => {
  await page.setViewportSize({ width: 1600, height: 1000 });
  await page.goto("./desk/");
  const seed = (desk: object, audio: object[]) =>
    page.evaluate(
      ([d, a]) => {
        localStorage.clear();
        localStorage.setItem("desk.v1", JSON.stringify(d));
        localStorage.setItem("desk.audio.v1", JSON.stringify(a));
      },
      [desk, audio] as const,
    );
  const desk = () => page.evaluate(() => JSON.parse(localStorage.getItem("desk.v1") ?? "null") as { v: number; items: Item[] });
  // Kettle already into the Output, Skillet and a pedal loose (the pedal fed by nothing).
  await seed({ v: 2, items: [item(0, "kettle", 0, 0), item(1, "skillet", 0, 900), item(2, "thru", 1200, 900), item(OUT, "output", 1500, 0)], theme: "black" }, [
    { from: 0, to: -1, gain: 0.5 },
  ]);
  await page.reload();
  await expect(page.getByRole("heading", { name: "Desk" })).toBeVisible();
  expect(await saved(page)).toEqual([
    { from: 0, to: -1, gain: 0.5 },
    { from: 1, to: -1, gain: 1 },
    { from: 2, to: -1, gain: 1 },
  ]);
  expect((await desk()).v).toBe(3);
  // Once: a reload adds nothing, and a cable unplugged now stays unplugged.
  await page.reload();
  await expect(list(page)).toHaveCount(3);
  await page.locator(".desk-audio-cables summary").click();
  await page.getByRole("button", { name: "Remove audio cable Skillet 2 → Output" }).click();
  await page.reload();
  await expect(list(page)).toHaveCount(2);
  // No Output item: one is added, to the right of the items and level with the top one.
  await seed({ v: 2, items: [item(0, "kettle", 100, 50), item(1, "skillet", 100, 900)], theme: "black" }, []);
  await page.reload();
  await expect(page.getByRole("heading", { name: "Desk" })).toBeVisible();
  expect(await saved(page)).toEqual([
    { from: 0, to: -1, gain: 1 },
    { from: 1, to: -1, gain: 1 },
  ]);
  const d = await desk();
  const out = d.items.find((i) => i.kind === "output")!;
  expect(out.slot).toBe(OUT);
  expect(out.y).toBe(50);
  const kettleRight = await page.locator('.desk-item[data-slot="0"]').evaluate((el) => (el as HTMLElement).offsetWidth);
  expect(out.x).toBeGreaterThanOrEqual(100 + kettleRight);
  // A current desk is left alone: a loose item stays loose (and silent).
  await seed({ v: 3, items: [item(0, "kettle", 0, 0)], theme: "black" }, []);
  await page.reload();
  await expect(page.getByRole("heading", { name: "Desk" })).toBeVisible();
  expect(await saved(page)).toEqual([]);
  expect((await desk()).items.map((i) => i.kind)).toEqual(["kettle"]);
});

test("DK2.6: a version 1 scene gets its loose items wired to the Output, and is kept wired", async ({ page }) => {
  await open(page, []);
  const old = {
    format: "desk-scene",
    version: 1,
    name: "Old",
    desk: { items: [item(0, "kettle", 0, 0), item(3, "whisk", 0, 900)], theme: "black" },
    cables: [],
    audio: [],
    output: { level: 0 },
    states: {},
  };
  await page.locator("#desk-scene-import").setInputFiles({ name: "Old.desk.json", mimeType: "application/json", buffer: Buffer.from(JSON.stringify(old)) });
  await expect(page.locator(".desk-scene-msg")).toHaveText("Imported “Old”.");
  expect(await saved(page)).toEqual([
    { from: 0, to: -1, gain: 1 },
    { from: 3, to: -1, gain: 1 },
  ]);
  await expect(jack(page, "Audio in of Output")).toBeVisible();
  // Kept wired: cleared, then loaded back from the scene list, it is wired as imported.
  const t = page.getByRole("button", { name: /^Scene:/ });
  if ((await t.getAttribute("aria-expanded")) !== "true") await t.click();
  const scenes = page.getByRole("group", { name: "Scenes" });
  await scenes.getByRole("button", { name: "Clear desk", exact: true }).click();
  expect(await saved(page)).toEqual([]);
  await scenes.getByRole("combobox", { name: "Scenes" }).selectOption({ label: "Old" });
  await scenes.getByRole("button", { name: "Load", exact: true }).click();
  await expect.poll(() => saved(page)).toEqual([
    { from: 0, to: -1, gain: 1 },
    { from: 3, to: -1, gain: 1 },
  ]);
});
