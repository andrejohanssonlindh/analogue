// R2c, DK1.3: the desk sends its CV cables between items to the engine host once audio
// runs (D-085). Audio: Chromium locally, WebKit in CI (playwright.config.ts).
import { expect, test, type Locator, type Page } from "@playwright/test";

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
    localStorage.setItem("rack.slots.v1", JSON.stringify(v));
  }, slots);
  await page.reload();
}

test("the engine host gets the cables as jack indices once audio runs", async ({ page }) => {
  await start(page, ["kettle", "whisk", "kettle", null]);
  await drag(page, jack(page, 0, "out_trigger"), jack(page, 2, "in_trigger"));
  // A cable into Whisk (playable since W5.1): one of its inputs.
  const wk = await slot(page, 1).locator("[data-jack]:not([data-fixed-jack])").evaluateAll((els) =>
    els.map((e) => (e as HTMLElement).dataset.jack!),
  );
  const wkIn = wk.find((id) => id.startsWith("in_"))!;
  await drag(page, jack(page, 0, "out_vco1"), jack(page, 1, wkIn));
  await expect(page.locator(".rack-cables li[data-rack-cable]")).toHaveCount(2);
  await page.getByRole("button", { name: "Start audio" }).click();
  await expect(page.locator("#audio-status")).toHaveAttribute("data-state", "running");
  await expect.poll(() => page.evaluate(() => window.desk.hostCables().length)).toBe(2);
  const cables = await page.evaluate(() => window.desk.hostCables());
  expect(cables.map((c) => `${c.from}->${c.to}`).sort()).toEqual(["0->1", "0->2"]);
  for (const c of cables) {
    expect(c.out).toBeGreaterThanOrEqual(0);
    expect(c.inp).toBeGreaterThanOrEqual(0);
  }
});
