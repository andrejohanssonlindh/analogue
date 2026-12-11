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

  const response = await page.goto("./");
  expect(response?.status()).toBe(200);
  expect(new URL(page.url()).pathname).toBe("/analogue/");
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

test("without COOP/COEP the app reports the message-port fallback", async ({ page }) => {
  await page.goto("./");
  expect(await page.evaluate(() => globalThis.crossOriginIsolated)).toBe(false);
  await expect(page.getByText("message-port audio path")).toBeVisible();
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
