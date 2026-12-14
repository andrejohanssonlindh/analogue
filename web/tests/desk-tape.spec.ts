// DK4.3: TAPE on the desk, its own face: no bypass (it is always in), SYNC and BARS from
// FXboard, the display, REC as the footswitch with what it will do, and the download of
// the last take (none yet).
import { expect, test } from "@playwright/test";

test("TAPE's face: SYNC, BARS, REC and the display; no bypass", async ({ page }) => {
  await page.setViewportSize({ width: 1600, height: 1000 });
  await page.goto("./desk/");
  await page.evaluate(() => localStorage.clear());
  await page.reload();
  await page.locator("details.desk-add > summary").click();
  await page.getByRole("button", { name: "Add Tape" }).click();
  const panel = page.locator(".desk-item").filter({ has: page.getByRole("heading", { name: /^Tape \d+$/ }) }).locator(".panel.look-pedal");
  await expect(panel.locator(".pedal-name")).toHaveText("Tape");
  await expect(panel.locator(".pedal-tagline")).toHaveText("recorder");
  expect(await panel.evaluate((el) => getComputedStyle(el).backgroundColor)).toBe("rgb(58, 63, 44)");
  await expect(panel.getByRole("button", { name: "Tape Sync" })).toHaveAttribute("aria-pressed", "true");
  await expect(panel.locator('[data-control="bars"] .ctl-value')).toHaveText("Open");
  await expect(panel.getByRole("button", { name: /Bypass/ })).toHaveCount(0);
  await expect(panel.locator('[data-control="rec"]')).toBeHidden();
  const lines = panel.getByRole("group", { name: "Tape display" }).locator(".tape-line");
  await expect(lines).toHaveText(["STOPPED", "0 takes this session", "no takes yet"]);
  const rec = panel.getByRole("button", { name: /^Tape Rec/ });
  await expect(rec).toHaveAccessibleName("Tape Rec (start a take)");
  await expect(rec.locator(".tape-sub")).toHaveText("on the bar · until REC");
  await expect(panel.locator(".tape-lamp")).toHaveAttribute("data-lit", "false");
  await expect(panel.getByRole("button", { name: "Download last take" })).toBeDisabled();
  // BARS and SYNC say what REC will do.
  await panel.locator('[data-control="bars"]').focus();
  await page.keyboard.press("End");
  await expect(panel.locator('[data-control="bars"] .ctl-value')).toHaveText("16 bars");
  await panel.getByRole("button", { name: "Tape Sync" }).click();
  await expect(rec.locator(".tape-sub")).toHaveText("now · 16 bars");
});
