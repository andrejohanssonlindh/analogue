// K0.3: the kit UI checks every instrument on the lander gets (tests/support/instruments.ts).
// Panel from the control table; accessibility (axe WCAG 2.1 A/AA, Tab order, values
// announced); settings sheet persistence; program save/export/import; mobile swipe pages
// and 44 px touch targets. Instrument-specific behaviour stays in that instrument's specs
// (e.g. panel.spec.ts, settings.spec.ts, programs.spec.ts for Fivefold).
import AxeBuilder from "@axe-core/playwright";
import { readFileSync } from "node:fs";
import { expect, test, type Page } from "@playwright/test";
import { INSTRUMENTS, type TestInstrument } from "./support/instruments";
import { openPrograms } from "./support/programs";

const ROLE: Record<string, string> = { knob: "slider", wheel: "slider", switch: "button", pedal: "button", button: "button" };
const PROTECTED = ["prophet", "sequential", "moog", "behringer", "dfam"];
const TAGS = ["wcag2a", "wcag2aa", "wcag21a", "wcag21aa"];
const VIEWPORTS = [
  { width: 1440, height: 900 },
  { width: 844, height: 390 },
  { width: 390, height: 844 },
];
const MOBILE = [
  { width: 844, height: 390, name: "landscape" },
  { width: 390, height: 844, name: "portrait" },
];

async function violations(page: Page) {
  const r = await new AxeBuilder({ page }).withTags(TAGS).analyze();
  return r.violations.map((v) => `${v.id}: ${v.nodes.length} node(s), e.g. ${v.nodes[0]?.target.join(" ")} — ${v.help}`);
}

/** Open the page with Extended features on or off (stored before the page loads). */
async function open(page: Page, inst: TestInstrument, extended = false) {
  await page.addInitScript(
    ([key, on]) => {
      if (on) localStorage.setItem(key as string, "true");
    },
    [inst.extendedKey, extended],
  );
  await page.goto(inst.url);
}

/** Visible interactive elements smaller than 44 x 44 px. */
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

for (const inst of INSTRUMENTS) {
  const hasExtended = inst.sections.some((s) => s.extended);
  const patchKnob = inst.controls.find((c) => c.scope === "patch" && c.kind === "knob");

  test.describe(inst.name, () => {
    test.beforeEach(async ({ page }) => {
      await page.goto(inst.url);
      await page.evaluate(() => localStorage.clear());
    });

    // ---- panel (P11.1)

    test("every control is on the panel with its role, label, range and section", async ({ page }) => {
      await page.setViewportSize({ width: 1440, height: 900 });
      await page.goto(inst.url);
      for (const c of inst.controls) {
        const el = page.locator(`[data-control="${c.id}"]`);
        await expect(el, c.id).toHaveCount(1);
        // The computed role: a native <button> (momentary buttons, J6) has no attribute.
        await expect(el, c.id).toHaveRole(ROLE[c.kind] as "button" | "slider");
        expect(await el.getAttribute("aria-label"), c.id).toContain(c.label);
        if (c.kind === "switch" || c.kind === "pedal") {
          expect(await el.getAttribute("aria-pressed"), c.id).toBe(String(!!c.default));
        }
        if (c.kind === "knob" || c.kind === "wheel") {
          expect(Number(await el.getAttribute("aria-valuemin")), c.id).toBe(c.min);
          expect(Number(await el.getAttribute("aria-valuemax")), c.id).toBe(c.max);
          expect(Number(await el.getAttribute("aria-valuenow")), c.id).toBe(c.default);
        }
        expect(await el.evaluate((e) => e.closest("[data-section]")?.getAttribute("data-section")), c.id).toBe(c.section);
      }
      await expect(page.locator("[data-control]")).toHaveCount(inst.controls.length);
      const ids = await page.locator("[data-section]").evaluateAll((els) => els.map((e) => e.getAttribute("data-section")));
      expect(ids).toEqual(inst.sections.map((s) => s.id));
    });

    test("titled with its name; no protected names in the UI text", async ({ page }) => {
      expect(await page.title()).toBe(inst.name);
      const text = (await page.locator("body").innerText()).toLowerCase();
      for (const w of PROTECTED) expect(text).not.toContain(w);
    });

    for (const vp of VIEWPORTS) {
      test(`axe: no violations at ${vp.width}x${vp.height}; screenshot`, async ({ page }, info) => {
        await page.setViewportSize(vp);
        await page.goto(inst.url);
        await expect(page.locator(`[data-section="${inst.sections[0].id}"]`)).toBeVisible();
        expect(await violations(page)).toEqual([]);
        await page.screenshot({ path: info.outputPath(`${inst.id}-${vp.width}x${vp.height}.png`), fullPage: true });
      });
    }

    // ---- accessibility (P11.6)

    test("axe: no violations with the settings sheet open or extended features on", async ({ page }) => {
      await page.getByRole("button", { name: "Settings" }).click();
      expect(await violations(page)).toEqual([]);
      if (hasExtended) {
        await open(page, inst, true);
        await expect(page.locator(".panel-section.extended").first()).toBeVisible();
        expect(await violations(page)).toEqual([]);
      }
    });

    test("Tab reaches every panel control in panel order; values and states are announced", async ({ page }) => {
      await page.setViewportSize({ width: 1440, height: 900 });
      await open(page, inst, true);
      const order = await page.locator(".panel [data-control]").evaluateAll((els) => els.map((e) => (e as HTMLElement).dataset.control!));
      await page.locator(`[data-control="${order[0]}"]`).focus();
      const seen: string[] = [];
      for (let i = 0; i < inst.controls.length + 5; i++) {
        const id = await page.evaluate(() => (document.activeElement as HTMLElement | null)?.dataset.control);
        if (id && !seen.includes(id)) seen.push(id);
        await page.keyboard.press("Tab");
      }
      expect(seen).toEqual(order);
      expect([...seen].sort()).toEqual(inst.controls.map((c) => c.id).sort());
      for (const c of inst.controls) {
        const el = page.locator(`[data-control="${c.id}"]`);
        if (c.kind === "knob" || c.kind === "wheel") await expect(el, c.id).toHaveAttribute("aria-valuetext", /\S/);
        if (c.kind === "switch") await expect(el, c.id).toHaveAttribute("aria-pressed", /true|false/);
      }
      // Keyboard focus shows a ring.
      const knob = inst.controls.find((c) => c.kind === "knob")!;
      await page.locator(`[data-control="${knob.id}"]`).focus();
      await page.keyboard.press("ArrowDown");
      expect(await page.locator(`[data-control="${knob.id}"]`).evaluate((el) => getComputedStyle(el).boxShadow)).not.toBe("none");
    });

    // ---- settings sheet (P11.4)

    test("settings: a change persists across a reload; Reset restores it", async ({ page }) => {
      await page.reload();
      const sheet = page.getByRole("dialog", { name: "Settings" });
      await page.getByRole("button", { name: "Settings" }).click();
      await expect(sheet).toBeVisible();
      const select = sheet.locator(".settings-fields select").first();
      const before = await select.inputValue();
      const other = (await select.locator("option").evaluateAll((os) => os.map((o) => (o as HTMLOptionElement).value))).find((v) => v !== before)!;
      await select.selectOption(other);
      await page.reload();
      await page.getByRole("button", { name: "Settings" }).click();
      await expect(sheet.locator(".settings-fields select").first()).toHaveValue(other);
      await sheet.getByRole("button", { name: "Reset to defaults" }).click();
      await expect(sheet.locator(".settings-fields select").first()).toHaveValue(before);
      await page.keyboard.press("Escape");
      await expect(sheet).toBeHidden();
    });

    // ---- programs (P11.3)

    test("programs: save as persists; export writes the instrument's patch format; bad files are refused", async ({ page }) => {
      test.skip(!patchKnob, "no programmable knob");
      await page.setViewportSize({ width: 1440, height: 900 });
      await page.reload();
      const knob = page.locator(`[data-control="${patchKnob!.id}"]`);
      await knob.focus();
      await page.keyboard.press("ArrowUp");
      const value = await knob.getAttribute("aria-valuenow");
      await openPrograms(page);
      await page.getByLabel("Program name").fill("Kit test");
      await page.getByRole("button", { name: "Save as" }).click();
      await expect(page.locator("#program-name")).toHaveText("Kit test");
      await page.reload();
      await openPrograms(page);
      await page.locator("#programs [role=option]").filter({ hasText: /^Kit test/ }).first().click();
      // Stored values are rounded to 4 decimals (the patch format).
      expect(Number(await knob.getAttribute("aria-valuenow"))).toBeCloseTo(Number(value), 4);

      await openPrograms(page);
      const [download] = await Promise.all([page.waitForEvent("download"), page.getByRole("button", { name: "Export" }).click()]);
      const data = JSON.parse(readFileSync(await download.path(), "utf-8"));
      expect(data.format).toBe(`${inst.id}-patch`);
      expect(data.name).toBe("Kit test");
      expect(Object.keys(data.params).sort()).toEqual(inst.controls.filter((c) => c.scope === "patch").map((c) => c.id).sort());

      await page.locator("#program-import").setInputFiles({
        name: "bad.json",
        mimeType: "application/json",
        buffer: Buffer.from(JSON.stringify({ format: `${inst.id}-patch`, version: 1, params: { no_such_knob: 1 } })),
      });
      await expect(page.locator("#program-status")).toContainText("unknown control ids no_such_knob");
    });

    // ---- mobile (P11.5)

    for (const vp of MOBILE) {
      test.describe(`${vp.name} ${vp.width}x${vp.height}`, () => {
        test.use({ viewport: { width: vp.width, height: vp.height }, hasTouch: true });

        for (const extended of hasExtended ? [false, true] : [false]) {
          const ext = extended ? " (extended features on)" : "";

          test(`sections are swipe pages with a section strip${ext}`, async ({ page }) => {
            await open(page, inst, extended);
            const panel = page.locator(".panel");
            await expect(panel).toHaveCSS("scroll-snap-type", /x mandatory/);
            const tabs = page.getByRole("navigation", { name: "Panel sections" }).getByRole("button");
            const sections = page.locator(".panel-section:visible");
            const shown = inst.sections.filter((s) => extended || !s.extended);
            await expect(sections).toHaveCount(shown.length);
            await expect(tabs.filter({ visible: true })).toHaveCount(shown.length);
            const pw = (await panel.boundingBox())!.width;
            for (const s of await sections.all()) expect(Math.abs((await s.boundingBox())!.width - pw)).toBeLessThan(2);
            // Jump to the last page with its tab; swipe back to the first.
            const last = shown[shown.length - 1];
            await tabs.filter({ hasText: last.label }).click();
            const lastSec = page.locator(`.panel-section[data-section="${last.id}"]`);
            await expect.poll(async () => Math.round((await lastSec.boundingBox())!.x - (await panel.boundingBox())!.x)).toBe(0);
            await expect(tabs.filter({ hasText: last.label })).toHaveAttribute("aria-current", "true");
            await panel.evaluate((el) => el.scrollTo({ left: 0, behavior: "instant" }));
            await expect(tabs.filter({ hasText: shown[0].label })).toHaveAttribute("aria-current", "true");
          });

          test(`every touch target is at least 44 px${ext}`, async ({ page }) => {
            await open(page, inst, extended);
            const bad = new Set<string>();
            for (const s of await page.locator(".panel-section:visible").all()) {
              await s.evaluate((el) => el.scrollIntoView({ inline: "start", block: "nearest", behavior: "instant" }));
              for (const b of await smallTargets(page)) bad.add(b);
            }
            expect([...bad]).toEqual([]);
          });
        }

        test("keyboard strip: octave shift, keys at least 44 px wide", async ({ page }) => {
          test.skip(!inst.keyboard, "no on-screen keyboard on this page");
          await page.goto(inst.url);
          const keys = page.locator(".osk-key");
          const first = Number(await keys.first().getAttribute("data-note"));
          expect(first % 12).toBe(0);
          expect(await keys.count()).toBeGreaterThanOrEqual(12);
          await page.getByRole("button", { name: "Octave up" }).click();
          expect(Number(await keys.first().getAttribute("data-note"))).toBe(first + 12);
          for (let i = 0; i < 2; i++) await page.getByRole("button", { name: "Octave down" }).click();
          expect(Number(await keys.first().getAttribute("data-note"))).toBe(first - 12);
          for (const k of await keys.all()) expect((await k.boundingBox())!.width).toBeGreaterThanOrEqual(43.5);
        });

        if (vp.name === "landscape") {
          test("the panel page and the keyboard fit on one screen", async ({ page }) => {
            test.skip(!inst.keyboard, "no on-screen keyboard on this page");
            await page.goto(inst.url);
            const panel = (await page.locator(".panel").boundingBox())!;
            const kb = (await page.locator(".osk").boundingBox())!;
            expect(panel.y).toBeGreaterThanOrEqual(0);
            expect(kb.y + kb.height).toBeLessThanOrEqual(vp.height + 0.5);
            expect(kb.y).toBeGreaterThanOrEqual(panel.y + panel.height - 0.5);
          });
        }
      });
    }
  });
}
