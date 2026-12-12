// P0.5: the dev server sends COOP/COEP, so the page is cross-origin isolated
// and SharedArrayBuffer is available (needed for the parameter ring buffer).
import { expect, test } from "@playwright/test";

test("page is cross-origin isolated", async ({ page }) => {
  const response = await page.goto("./fivefold/");
  expect(response?.status()).toBe(200);
  const headers = response!.headers();
  expect(headers["cross-origin-opener-policy"]).toBe("same-origin");
  expect(headers["cross-origin-embedder-policy"]).toBe("require-corp");
  expect(await page.evaluate(() => globalThis.crossOriginIsolated)).toBe(true);
  expect(await page.evaluate(() => typeof SharedArrayBuffer)).toBe("function");
});

test("app shell renders", async ({ page }) => {
  await page.goto("./fivefold/");
  await expect(page).toHaveTitle("Fivefold");
  await expect(page.locator("#app")).toBeVisible();
});
