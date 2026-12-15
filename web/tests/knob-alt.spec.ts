// S3.8: a knob's second functions (ControlDef `alt`). On Skillet's panel (on the desk),
// SHIFT held turns the TEMPO knob into Swing and back, KB held into the clock division,
// and a page flag (a step being edited) into the step's gate length; the TEMPO value
// itself is left alone (no chase in the browser, D-099).
import { expect, test } from "@playwright/test";
import { deskJson } from "./support/desk";

test("SHIFT held turns the TEMPO knob into swing and back", async ({ page }) => {
  await page.setViewportSize({ width: 1800, height: 1000 });
  await page.goto("./desk/");
  await page.evaluate((v) => localStorage.setItem("desk.v1", v), deskJson(["skillet", null, null, null]));
  await page.reload();
  const slot = page.locator('.slot[data-slot="0"]');
  const tempo = slot.locator('[data-control="tempo"]');
  const shift = slot.locator('[data-control="shift"]');
  const kb = slot.locator('[data-control="kb"]');
  await expect(tempo.locator(".ctl-label")).toHaveText("Tempo / Gate");
  const tempoText = await tempo.getAttribute("aria-valuetext");

  // SHIFT held (keyboard: Space held on the button).
  await shift.focus();
  await page.keyboard.down(" ");
  await expect(tempo.locator(".ctl-label")).toHaveText("Swing");
  await expect(tempo).toHaveAttribute("data-alt", "swing_amount");
  await expect(tempo).toHaveAttribute("aria-valuetext", /%/);
  await expect(tempo).toHaveAttribute("aria-label", /Swing/);
  await expect(tempo.locator(".ctl-label")).toHaveAttribute("data-legend", "Swing");
  // Turn it (the wheel, while SHIFT stays held): swing moves, tempo does not.
  const box = (await tempo.boundingBox())!;
  await page.mouse.move(box.x + box.width / 2, box.y + box.height / 2);
  await page.mouse.wheel(0, -100);
  await page.mouse.wheel(0, -100);
  await expect(tempo).toHaveAttribute("aria-valuenow", "8");
  await page.keyboard.up(" ");
  await expect(tempo.locator(".ctl-label")).toHaveText("Tempo / Gate");
  await expect(tempo).not.toHaveAttribute("data-alt", /.+/);
  await expect(tempo).toHaveAttribute("aria-valuetext", tempoText!);
  // The swing control kept its new value.
  await shift.focus();
  await page.keyboard.down(" ");
  await expect(tempo).toHaveAttribute("aria-valuenow", "8");
  await page.keyboard.up(" ");

  // KB held: the clock division.
  await kb.focus();
  await page.keyboard.down(" ");
  await expect(tempo).toHaveAttribute("data-alt", "clock_division");
  await expect(tempo).toHaveAttribute("aria-valuetext", "1/16");
  await page.keyboard.up(" ");
  await expect(tempo.locator(".ctl-label")).toHaveText("Tempo / Gate");
});

test("a page flag turns a knob into its flagged function", async ({ page }) => {
  await page.goto("./desk/");
  const r = await page.evaluate(async () => {
    // Paths in variables: the browser loads them from the dev server, tsc does not resolve them.
    const paths = ["/src/kit/ui/panel.ts", "/src/instruments/skillet/controls.generated.ts"];
    const { Panel } = await import(paths[0]);
    const t = await import(paths[1]);
    const panel = new Panel({ def: { sections: t.SECTIONS, controls: t.CONTROLS } });
    document.body.append(panel.root);
    const knob = panel.root.querySelector('[data-control="glide"]') as HTMLElement;
    const before = knob.dataset.alt ?? "";
    panel.setFlag("editing", true);
    const editing = knob.dataset.alt ?? "";
    knob.dispatchEvent(new KeyboardEvent("keydown", { key: "End" }));
    const on = panel.get("step_glide");
    const glide = panel.get("glide");
    // SHIFT outranks the flag: the ratchet.
    panel.set("shift", 1);
    const shifted = knob.dataset.alt ?? "";
    panel.set("shift", 0);
    panel.setFlag("editing", false);
    return { before, editing, on, glide, shifted, after: knob.dataset.alt ?? "" };
  });
  expect(r).toEqual({ before: "", editing: "step_glide", on: 10, glide: 0, shifted: "live_ratchet", after: "" });
});
