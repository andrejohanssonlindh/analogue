// DK3.5: the WASM real-time factor of the plan's full desk (the four costliest
// instruments playing into the five pedals, one engine host) in desktop Chromium. A
// throughput measurement: it runs alone, in the web-cpu invocation (playwright.cpu.
// config.ts, D-055). Also logged: each piece alone, every instrument with the pedals, the
// CPU fallback settings and Fivefold's stress patch. With FIVEFOLD_WRITE_METRICS=1 the
// factor goes to reports/metrics/cpu_desk_wasm.json (machine-dependent: the dev PC).
//
// No budget is enforced yet: the plan's 3x is not met (2.56x on the dev PC, BLOCKERS.md
// DK3.5) and the budget is the user's decision. This checks only that the desk plays.
import { writeFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { expect, test, type Page } from "@playwright/test";
import type { Desk } from "../src/desk/dev/bench";

const root = fileURLToPath(new URL("../../", import.meta.url));

async function measure(page: Page, desk: Desk, seconds: number, runs: number) {
  await page.goto("./dev/desk-bench.html");
  await expect(page.locator("#ready")).toHaveText("ready");
  return page.evaluate(([d, s, r]) => window.deskMeasure(d as Desk, s as number, r as number), [desk, seconds, runs] as const);
}

test("the plan's desk (four instruments, five pedals): its real-time factor", async ({ page }) => {
  test.setTimeout(300_000);
  await page.goto("./dev/desk-bench.html");
  await expect(page.locator("#ready")).toHaveText("ready");
  const ids = await page.evaluate(() => window.deskInstruments);
  const alone: { i: number; factor: number; rms: number }[] = [];
  for (const i of ids.keys()) {
    const m = await measure(page, { instruments: [i], pedals: false }, 2, 1);
    expect(m.rms, `${ids[i]} sounds`).toBeGreaterThan(0.005);
    alone.push({ i, factor: m.factor, rms: m.rms });
  }
  const pedals = await measure(page, { instruments: [], pedals: true }, 2, 1);
  const four = [...alone].sort((a, b) => a.factor - b.factor).slice(0, 4).map((a) => a.i);
  const all = [...ids.keys()];
  const lower = await measure(page, { instruments: four, pedals: true, lower: true }, 3, 2);
  const every = await measure(page, { instruments: all, pedals: true }, 3, 2);
  const stress = await measure(page, { instruments: four, pedals: true, stress: true }, 3, 2);
  const desk = await measure(page, { instruments: four, pedals: true }, 5, 3);
  console.log(
    [
      `desk wasm realtime factor ${desk.factor.toFixed(2)} (${four.map((i) => ids[i]).join(", ")} + 5 pedals; wall ${desk.walls.map((w) => w.toFixed(3)).join(", ")} s)`,
      `alone: ${alone.map((a) => `${ids[a.i]} ${a.factor.toFixed(1)}x`).join(", ")}; pedals ${pedals.factor.toFixed(1)}x`,
      `on fallback settings ${lower.factor.toFixed(2)}x; every instrument ${every.factor.toFixed(2)}x; Fivefold's stress patch ${stress.factor.toFixed(2)}x`,
    ].join("\n"),
  );
  expect(desk.rms).toBeGreaterThan(0.01);
  if (process.env.FIVEFOLD_WRITE_METRICS === "1") {
    writeFileSync(
      `${root}reports/metrics/cpu_desk_wasm.json`,
      `${JSON.stringify({ "cpu.wasm_desk_realtime_factor": Number(desk.factor.toFixed(2)) })}\n`,
    );
  }
});
