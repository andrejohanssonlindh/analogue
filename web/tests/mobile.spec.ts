// P11.5: mobile layout, Fivefold's D-049 measurement (zoom/pan prototype vs swipe pages).
// The generic mobile checks (swipe pages with a section strip, 44 px touch targets,
// keyboard strip, landscape fit) run for every instrument in instrument-ui.spec.ts (K0.3).
import { writeFileSync, mkdirSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { expect, test } from "@playwright/test";

const MOBILE = [
  { width: 844, height: 390, name: "landscape" },
  { width: 390, height: 844, name: "portrait" },
];

test("prototype measurement: zoom-to-fit vs swipe pages (D-049)", async ({ page }) => {
  const result: Record<string, unknown> = {};
  for (const vp of MOBILE) {
    // Zoom/pan prototype: the desktop panel laid out at 1440 px, scaled to fit the width.
    await page.setViewportSize({ width: 1440, height: 900 });
    await page.goto("./fivefold/");
    const natural = (await page.locator(".panel").boundingBox())!;
    const knob = (await page.locator('[data-control="filter_cutoff"] svg').boundingBox())!;
    const toggle = (await page.locator('[data-control="osc_a_saw"]').boundingBox())!;
    const scale = vp.width / natural.width;
    // Swipe pages: measured in the real mobile layout.
    await page.setViewportSize({ width: vp.width, height: vp.height });
    await page.goto("./fivefold/");
    const mKnob = (await page.locator('[data-control="filter_cutoff"] svg').boundingBox())!;
    const mToggle = (await page.locator('[data-control="osc_a_saw"]').boundingBox())!;
    result[`${vp.width}x${vp.height}`] = {
      zoom_fit_scale: +scale.toFixed(3),
      zoom_fit_knob_px: +(knob.width * scale).toFixed(1),
      zoom_fit_toggle_px: [+(toggle.width * scale).toFixed(1), +(toggle.height * scale).toFixed(1)],
      zoom_scale_for_44px_toggle: +(44 / Math.min(toggle.width, toggle.height)).toFixed(3),
      // Panel size at that scale, in screens (wide x high): what you would pan across.
      zoom_pan_screens_w_h: [
        +((natural.width * 44) / Math.min(toggle.width, toggle.height) / vp.width).toFixed(2),
        +((natural.height * 44) / Math.min(toggle.width, toggle.height) / vp.height).toFixed(2),
      ],
      swipe_knob_px: +mKnob.width.toFixed(1),
      swipe_toggle_px: [+mToggle.width.toFixed(1), +mToggle.height.toFixed(1)],
    };
  }
  const out = fileURLToPath(new URL("../../reports/mobile-layout.json", import.meta.url));
  mkdirSync(fileURLToPath(new URL("../../reports/", import.meta.url)), { recursive: true });
  writeFileSync(out, JSON.stringify(result, null, 2) + "\n");
  for (const r of Object.values(result) as { swipe_knob_px: number }[]) expect(r.swipe_knob_px).toBeGreaterThanOrEqual(44);
});
