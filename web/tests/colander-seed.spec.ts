// W0.6: the kit's seed setting on the Colander page. The field shows the default; "New
// seed" stores a fresh 16-digit one that survives a reload; Reset restores the default.
import { expect, test } from "@playwright/test";

const SEED_DEFAULT = "5eedf1e5";

test("New seed stores a fresh seed; it persists, and Reset restores the default", async ({ page }) => {
  await page.addInitScript(() => {
    if (!sessionStorage.getItem("cleared")) {
      localStorage.clear();
      sessionStorage.setItem("cleared", "1");
    }
  });
  await page.goto("./colander/");
  await page.getByRole("button", { name: "Settings" }).click();
  const field = page.getByRole("textbox", { name: /Random seed/ });
  await expect(field).toHaveValue(SEED_DEFAULT);
  await page.getByRole("button", { name: "New seed" }).click();
  await expect(field).toHaveValue(/^[0-9a-f]{16}$/);
  const seed = await field.inputValue();
  expect(seed).not.toBe(SEED_DEFAULT);
  const stored = await page.evaluate(() => JSON.parse(localStorage.getItem("colander.settings.v1") ?? "{}").seed);
  expect(stored).toBe(seed);
  // A typed seed is cleaned (prefix, case) when it is committed.
  await field.fill("0xABC");
  await field.press("Tab");
  await expect(field).toHaveValue("abc");
  await field.fill(seed);
  await field.press("Tab");
  await page.reload();
  await page.getByRole("button", { name: "Settings" }).click();
  await expect(page.getByRole("textbox", { name: /Random seed/ })).toHaveValue(seed);
  await page.getByRole("button", { name: "Reset to defaults" }).click();
  await expect(page.getByRole("textbox", { name: /Random seed/ })).toHaveValue(SEED_DEFAULT);
});

// W0.8: the verifier's follow-ups on the seed setting.
test("a typed invalid seed keeps the last valid one, and the button is not in the field's name", async ({ page }) => {
  await page.addInitScript(() => {
    if (!sessionStorage.getItem("cleared")) {
      localStorage.clear();
      sessionStorage.setItem("cleared", "1");
    }
  });
  await page.goto("./colander/");
  await page.getByRole("button", { name: "Settings" }).click();
  const field = page.getByRole("textbox", { name: /Random seed/ });
  await expect(field).not.toHaveAccessibleName(/New seed/);
  await expect(field).toHaveAccessibleDescription(/reload/);
  await field.fill("c0ffee");
  await field.press("Tab");
  await expect(field).toHaveValue("c0ffee");
  for (const junk of ["xyz!", "", "0x", "123456789abcdef01"]) {
    await field.fill(junk);
    await field.press("Tab");
    await expect(field).toHaveValue("c0ffee");
  }
  const stored = await page.evaluate(() => JSON.parse(localStorage.getItem("colander.settings.v1") ?? "{}").seed);
  expect(stored).toBe("c0ffee");
});
