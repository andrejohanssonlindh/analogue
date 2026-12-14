// DK2.2: send tags. Each audio cable carries a tag at its middle showing its send level,
// 0–200 %: drag it up or down (Shift for fine steps), or focus it and use the arrow keys
// (Shift: 1 %), Home / End; double-click, Delete, or a tap and a second tap unplug it.
// The level is kept across reloads.
import { expect, test, type Page } from "@playwright/test";

type Item = { slot: number; kind: string; x: number; y: number; midi: string; theme: string };
const item = (slot: number, kind: string, x: number, y: number): Item => ({ slot, kind, x, y, midi: "off", theme: "desk" });

async function open(page: Page): Promise<void> {
  await page.setViewportSize({ width: 1600, height: 1000 });
  await page.goto("./desk/");
  await page.evaluate((items) => {
    localStorage.clear();
    localStorage.setItem("desk.v1", JSON.stringify({ items, theme: "black" }));
    localStorage.setItem("desk.audio.v1", JSON.stringify([{ from: 0, to: -1, gain: 1 }]));
  }, [item(0, "kettle", 0, 0), item(16, "output", 600, 1500)]);
  await page.reload();
  await page.evaluate(() => (window as unknown as { desk: { view: { set(v: object): void } } }).desk.view.set({ x: 10, y: 10, zoom: 0.4 }));
}
const tag = (page: Page) => page.getByRole("slider", { name: "Send level, Kettle 1 → Output" });
const gain = (page: Page) => page.evaluate(() => (JSON.parse(localStorage.getItem("desk.audio.v1") ?? "[]") as { gain: number }[]).map((c) => c.gain));

test("a tag sits on each audio cable and shows its level", async ({ page }) => {
  await open(page);
  await expect(tag(page)).toHaveAttribute("aria-valuenow", "100");
  await expect(tag(page)).toHaveAttribute("aria-valuemin", "0");
  await expect(tag(page)).toHaveAttribute("aria-valuemax", "200");
  await expect(tag(page)).toHaveText("100 %");
  // On the cable: its centre within a few pixels of the path's middle.
  const mid = await page.locator(".desk-audio-layer path.desk-audio-cable").evaluate((el) => {
    const p = el as SVGPathElement;
    const m = p.getScreenCTM()!;
    const q = p.getPointAtLength(p.getTotalLength() / 2);
    return { x: m.a * q.x + m.c * q.y + m.e, y: m.b * q.x + m.d * q.y + m.f };
  });
  const b = (await tag(page).boundingBox())!;
  expect(Math.hypot(b.x + b.width / 2 - mid.x, b.y + b.height / 2 - mid.y)).toBeLessThan(2);
});

test("drag up and down sets the level, Shift for fine steps; kept over a reload", async ({ page }) => {
  await open(page);
  const b = (await tag(page).boundingBox())!;
  const c = { x: b.x + b.width / 2, y: b.y + b.height / 2 };
  // Up 50 px: +50 %.
  await page.mouse.move(c.x, c.y);
  await page.mouse.down();
  await page.mouse.move(c.x, c.y - 50, { steps: 5 });
  await page.mouse.up();
  await expect(tag(page)).toHaveAttribute("aria-valuenow", "150");
  expect(await gain(page)).toEqual([1.5]);
  // Beyond the top: 200 %.
  const b2 = (await tag(page).boundingBox())!;
  await page.mouse.move(b2.x + b2.width / 2, b2.y + b2.height / 2);
  await page.mouse.down();
  await page.mouse.move(b2.x + b2.width / 2, b2.y + b2.height / 2 - 400, { steps: 8 });
  await page.mouse.up();
  await expect(tag(page)).toHaveAttribute("aria-valuenow", "200");
  // Shift: a fifth as fast (down 50 px: −10 %).
  const b3 = (await tag(page).boundingBox())!;
  await page.keyboard.down("Shift");
  await page.mouse.move(b3.x + b3.width / 2, b3.y + b3.height / 2);
  await page.mouse.down();
  await page.mouse.move(b3.x + b3.width / 2, b3.y + b3.height / 2 + 50, { steps: 5 });
  await page.mouse.up();
  await page.keyboard.up("Shift");
  await expect(tag(page)).toHaveAttribute("aria-valuenow", "190");
  await page.reload();
  await expect(tag(page)).toHaveAttribute("aria-valuenow", "190");
  expect(await gain(page)).toEqual([1.9]);
});

test("arrow keys, Shift+arrow, Home and End; Delete unplugs", async ({ page }) => {
  await open(page);
  await tag(page).focus();
  await page.keyboard.press("ArrowDown");
  await expect(tag(page)).toHaveAttribute("aria-valuenow", "95");
  await page.keyboard.press("Shift+ArrowUp");
  await expect(tag(page)).toHaveAttribute("aria-valuenow", "96");
  await page.keyboard.press("Home");
  await expect(tag(page)).toHaveAttribute("aria-valuenow", "0");
  await expect(tag(page)).toHaveText("0 %");
  await page.keyboard.press("End");
  await expect(tag(page)).toHaveAttribute("aria-valuenow", "200");
  await page.keyboard.press("Delete");
  await expect(tag(page)).toHaveCount(0);
  expect(await gain(page)).toEqual([]);
});

test("double-click unplugs; a tap asks first, a second tap unplugs", async ({ page }) => {
  await open(page);
  await tag(page).dblclick();
  await expect(tag(page)).toHaveCount(0);
  expect(await gain(page)).toEqual([]);
  // Back, then by taps (a click without a drag asks; the next one unplugs).
  await page.getByRole("button", { name: "Audio out of Kettle 1", exact: true }).click();
  await page.getByRole("button", { name: "Audio in of Output", exact: true }).click();
  await tag(page).click();
  await expect(tag(page)).toHaveText("Unplug?");
  await expect(tag(page)).toHaveCount(1);
  // Any other key or blur lets it go.
  await page.keyboard.press("Escape");
  await expect(tag(page)).toHaveText("100 %");
  await tag(page).click();
  await page.waitForTimeout(350); // not a double-click
  await tag(page).click();
  await expect(tag(page)).toHaveCount(0);
});
