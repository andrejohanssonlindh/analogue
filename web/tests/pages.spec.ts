// P0.5a: the production build with the GitHub Pages base path (/analogue/) loads
// from a plain static server that, like Pages, sends no COOP/COEP headers.
import { expect, test } from "@playwright/test";

test("Pages build loads under /analogue/ with no failed requests", async ({ page }) => {
  const failed: string[] = [];
  const consoleErrors: string[] = [];
  page.on("response", (r) => {
    if (r.status() >= 400) failed.push(`${r.status()} ${r.url()}`);
  });
  page.on("requestfailed", (r) => failed.push(`failed ${r.url()}`));
  page.on("console", (m) => {
    if (m.type() === "error") consoleErrors.push(m.text());
  });
  page.on("pageerror", (e) => consoleErrors.push(e.message));

  const response = await page.goto("./fivefold/");
  expect(response?.status()).toBe(200);
  await isolated(page).toBe(true); // after the service worker's one reload (P10.8)
  expect(new URL(page.url()).pathname).toBe("/analogue/fivefold/");
  await expect(page).toHaveTitle("Fivefold");
  await expect(page.getByRole("heading", { name: "Fivefold" })).toBeVisible();

  // Every script and stylesheet resolves under the base path.
  const assetPaths = await page.evaluate(() =>
    [...document.querySelectorAll<HTMLScriptElement | HTMLLinkElement>("script[src], link[href]")].map(
      (el) => new URL("src" in el && el.src ? el.src : (el as HTMLLinkElement).href).pathname,
    ),
  );
  expect(assetPaths.length).toBeGreaterThan(0);
  for (const p of assetPaths) expect(p.startsWith("/analogue/")).toBe(true);

  expect(failed).toEqual([]);
  expect(consoleErrors).toEqual([]);
});

// P10.8: Pages sends no COOP/COEP. A service worker (public/coi-sw.js) adds them and the
// page reloads once; then the shared-memory path is used. If service workers are
// unavailable, the message-port fallback plays.
const isolated = (page: import("@playwright/test").Page) =>
  expect.poll(() => page.evaluate(() => globalThis.crossOriginIsolated).catch(() => "reloading"), {
    timeout: 15_000,
  });

async function startAndPlay(page: import("@playwright/test").Page): Promise<number> {
  await page.getByRole("button", { name: "Start audio" }).click();
  await expect(page.locator("#audio-status")).toHaveAttribute("data-state", "running", { timeout: 15_000 });
  return page.evaluate(async () => {
    window.fivefoldInput.router.on(57, 100, "screen");
    await new Promise((r) => setTimeout(r, 400));
    let peak = 0;
    for (let i = 0; i < 8; i++) {
      peak = Math.max(peak, window.fivefoldRuntime.level());
      await new Promise((r) => setTimeout(r, 25));
    }
    return peak;
  });
}

test("service worker makes the Pages build cross-origin isolated; audio uses shared memory", async ({ page }) => {
  const errors: string[] = [];
  page.on("pageerror", (e) => errors.push(e.message));
  await page.goto("./fivefold/");
  await isolated(page).toBe(true);
  await expect(page.getByText("shared-memory audio path available")).toBeVisible();
  expect(await startAndPlay(page)).toBeGreaterThan(0.01);
  await expect(page.locator("#audio-status")).toContainText("sab");
  expect(errors).toEqual([]);
});

test.describe("service workers blocked", () => {
  test.use({ serviceWorkers: "block" });
  test("the Pages build stays unisolated and plays through the message-port fallback", async ({ page }) => {
    await page.goto("./fivefold/");
    await page.waitForTimeout(500);
    expect(await page.evaluate(() => globalThis.crossOriginIsolated)).toBe(false);
    await expect(page.getByText("message-port audio path")).toBeVisible();
    expect(await startAndPlay(page)).toBeGreaterThan(0.01);
    await expect(page.locator("#audio-status")).toContainText("message");
  });
});

test("filter audition page and its clips load under /analogue/ (P5.10)", async ({ page, request }) => {
  const failed: string[] = [];
  page.on("response", (r) => {
    if (r.status() >= 400) failed.push(`${r.status()} ${r.url()}`);
  });
  page.on("pageerror", (e) => failed.push(e.message));
  const response = await page.goto("./audition/filter.html");
  expect(response?.status()).toBe(200);
  const players = page.locator("audio[data-clip]");
  await expect(players.first()).toBeVisible();
  const srcs = await players.evaluateAll((els) => els.map((e) => (e as HTMLAudioElement).src));
  expect(srcs.length).toBeGreaterThanOrEqual(10);
  for (const src of srcs) {
    expect(new URL(src).pathname.startsWith("/analogue/audition/filter/")).toBe(true);
    expect((await request.get(src)).status(), src).toBe(200);
  }
  expect(failed).toEqual([]);
});

// P10.2: on the Pages build (no COOP/COEP) the engine plays through the message-port path.
test("engine plays on the Pages build through the message-port fallback", async ({ page }) => {
  const errors: string[] = [];
  page.on("pageerror", (e) => errors.push(e.message));
  page.on("response", (r) => {
    if (r.status() >= 400) errors.push(`${r.status()} ${r.url()}`);
  });
  await page.goto("./dev/synth.html");
  await expect(page.getByText("Ready.")).toBeVisible();
  const r = await page.evaluate(() => window.fivefold.render({ mode: "auto", seconds: 0.5 }));
  expect(r.mode).toBe("message");
  expect(r.finite).toBe(true);
  expect(r.rms).toBeGreaterThan(0.01);
  expect(errors).toEqual([]);
});

// P14.1: the listening page in the Pages build: every preset render is served.
test("listening page under /analogue/audition/ serves every render", async ({ page, request }) => {
  const res = await page.goto("./audition/");
  expect(res?.status()).toBe(200);
  const rows = page.locator(".aud-preset");
  await expect(rows.first()).toBeVisible();
  const srcs = await page.locator(".aud-preset audio").evaluateAll((els) => els.map((a) => (a as HTMLAudioElement).src));
  expect(srcs.length).toBeGreaterThanOrEqual(24);
  for (const src of srcs) {
    expect(new URL(src).pathname.startsWith("/analogue/audition/presets/")).toBe(true);
    expect((await request.get(src)).status(), src).toBe(200);
  }
});

test("the lander lists the instruments and opens Fivefold under the base path", async ({ page }) => {
  const res = await page.goto("./");
  expect(res?.status()).toBe(200);
  const card = page.getByRole("list", { name: "Instruments" }).getByRole("listitem").filter({ hasText: "Fivefold" });
  await card.getByRole("link", { name: /Fivefold/ }).click();
  await expect(page).toHaveURL(/\/analogue\/fivefold\/$/);
  await expect(page.getByRole("heading", { name: "Fivefold" })).toBeVisible();
});
