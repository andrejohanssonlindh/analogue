// P11.5: mobile layout. Landscape first. On small screens each panel section is a page
// you swipe between (scroll snap), with a section strip to jump; the keyboard strip has
// octave shift. Every touch target is at least 44 x 44 CSS px. The zoom/pan alternative
// is measured as a prototype (desktop panel scaled to fit) for the decision (D-049).
import { writeFileSync, mkdirSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { expect, test, type Page } from "@playwright/test";

const MOBILE = [
  { width: 844, height: 390, name: "landscape" },
  { width: 390, height: 844, name: "portrait" },
];

/** Visible interactive elements smaller than 44 x 44 px (inside the viewport's scroll
 * containers: panel pages off screen are scrolled to first). */
async function smallTargets(page: Page): Promise<string[]> {
  return page.evaluate(() => {
    const sel = 'button, [role="slider"], [role="option"], input:not([type="hidden"]), select, a[href]';
    const out: string[] = [];
    for (const el of document.querySelectorAll<HTMLElement>(sel)) {
      if (el.closest("dialog:not([open])") || el.hidden || el.offsetParent === null) continue;
      const r = el.getBoundingClientRect();
      if (r.width < 44 - 0.5 || r.height < 44 - 0.5) {
        out.push(`${el.getAttribute("aria-label") ?? el.textContent?.trim().slice(0, 20) ?? el.tagName} ${r.width.toFixed(0)}x${r.height.toFixed(0)}`);
      }
    }
    return out;
  });
}

for (const vp of MOBILE) {
  test.describe(`${vp.name} ${vp.width}x${vp.height}`, () => {
    test.use({ viewport: { width: vp.width, height: vp.height }, hasTouch: true });

    for (const extended of [false, true]) {
    const ext = extended ? " (extended features on)" : "";
    test(`sections are swipe pages with a section strip${ext}`, async ({ page }) => {
      if (extended) await page.addInitScript(() => localStorage.setItem("fivefold.extended.v1", "true"));
      await page.goto("./fivefold/");
      const panel = page.locator(".panel");
      await expect(panel).toHaveCSS("scroll-snap-type", /x mandatory/);
      const nav = page.getByRole("navigation", { name: "Panel sections" });
      const tabs = nav.getByRole("button");
      const sections = page.locator(".panel-section:visible"); // extended panes are hidden (P15.4)
      await expect(tabs).toHaveCount(await sections.count());
      // P15.5e: with extended features on, the Arpeggiator is a page and a tab too.
      await expect(page.locator('.panel-section[data-section="arp"]:visible')).toHaveCount(extended ? 1 : 0);
      await expect(tabs.filter({ hasText: "Arpeggiator" })).toHaveCount(extended ? 1 : 0);
      // Each section is one page: as wide as the panel's viewport.
      const pw = (await panel.boundingBox())!.width;
      for (const s of await sections.all()) expect(Math.abs((await s.boundingBox())!.width - pw)).toBeLessThan(2);
      // Jumping to a section scrolls it into view and marks its tab current.
      await tabs.filter({ hasText: "Filter" }).click();
      const filter = page.locator('.panel-section[data-section="filter"]');
      await expect.poll(async () => Math.round((await filter.boundingBox())!.x - (await panel.boundingBox())!.x)).toBe(0);
      await expect(tabs.filter({ hasText: "Filter" })).toHaveAttribute("aria-current", "true");
      // Swiping (horizontal scroll) moves a page and updates the strip.
      await panel.evaluate((el) => el.scrollBy({ left: el.clientWidth, behavior: "instant" }));
      await expect(tabs.filter({ hasText: "Amplifier" })).toHaveAttribute("aria-current", "true");
      if (extended) {
        await tabs.filter({ hasText: "Arpeggiator" }).click();
        const arp = page.locator('.panel-section[data-section="arp"]');
        await expect.poll(async () => Math.round((await arp.boundingBox())!.x - (await panel.boundingBox())!.x)).toBe(0);
      }
      await page.screenshot({ path: test.info().outputPath(`mobile-${vp.width}x${vp.height}${extended ? "-ext" : ""}.png`) });
    });

    test(`every touch target is at least 44 px${ext}`, async ({ page }) => {
      if (extended) await page.addInitScript(() => localStorage.setItem("fivefold.extended.v1", "true"));
      await page.goto("./fivefold/");
      const sections = page.locator(".panel-section:visible"); // extended panes are hidden (P15.4)
      const bad = new Set<string>();
      for (const s of await sections.all()) {
        await s.evaluate((el) => el.scrollIntoView({ inline: "start", block: "nearest", behavior: "instant" }));
        for (const b of await smallTargets(page)) bad.add(b);
      }
      expect([...bad]).toEqual([]);
    });
    }

    test("keyboard strip: octave shift, every key at least 44 px wide", async ({ page }) => {
      await page.goto("./fivefold/");
      const keys = page.locator(".osk-key");
      const first = Number(await keys.first().getAttribute("data-note"));
      expect(first % 12).toBe(0);
      expect(await keys.count()).toBeGreaterThanOrEqual(12);
      await page.getByRole("button", { name: "Octave up" }).click();
      expect(Number(await keys.first().getAttribute("data-note"))).toBe(first + 12);
      await page.getByRole("button", { name: "Octave down" }).click();
      await page.getByRole("button", { name: "Octave down" }).click();
      expect(Number(await keys.first().getAttribute("data-note"))).toBe(first - 12);
      for (const k of await keys.all()) expect((await k.boundingBox())!.width).toBeGreaterThanOrEqual(43.5);
    });

    if (vp.name === "landscape") {
      test("landscape: the panel page and the keyboard fit on one screen", async ({ page }) => {
        await page.goto("./fivefold/");
        const panel = (await page.locator(".panel").boundingBox())!;
        const kb = (await page.locator(".osk").boundingBox())!;
        expect(panel.y).toBeGreaterThanOrEqual(0);
        expect(kb.y + kb.height).toBeLessThanOrEqual(vp.height + 0.5);
        expect(kb.y).toBeGreaterThanOrEqual(panel.y + panel.height - 0.5);
      });
    }
  });
}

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
