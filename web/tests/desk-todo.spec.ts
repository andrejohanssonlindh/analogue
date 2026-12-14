// U1.1: a temporary "To check" dropdown on the desk. It lists the open [HUMAN] tasks of
// TASKS.md (read when the page is built), each with a tick and a note kept in the
// browser, and copies them as text to paste back to Claude.
import { readFileSync } from "node:fs";
import { expect, test } from "@playwright/test";

const open = readFileSync(new URL("../../TASKS.md", import.meta.url), "utf8")
  .split("\n")
  .filter((l) => l.startsWith("- [ ] ") && /(\)\s*\[HUMAN\])|(\[HUMAN\]\s*\(deps)/.test(l))
  .map((l) => l.split(" ")[3]);

test("the open HUMAN tasks, ticked and noted, kept, copied", async ({ page }) => {
  // The copied text, caught on its way to the clipboard (WebKit grants no clipboard here).
  await page.addInitScript(() => {
    Object.defineProperty(navigator, "clipboard", {
      value: { writeText: async (t: string) => void ((window as unknown as { copied: string }).copied = t) },
    });
  });
  await page.setViewportSize({ width: 1600, height: 1000 });
  await page.goto("./desk/");
  await page.evaluate(() => localStorage.clear());
  await page.reload();
  const todo = page.locator(".desk-todo");
  await expect(todo.locator("summary")).toHaveText(`To check: ${open.length}`);
  await todo.locator("summary").click();
  const list = page.getByRole("list", { name: "Things to check" });
  expect(open.length).toBeGreaterThan(5);
  await expect(list.locator("> li")).toHaveCount(open.length);
  expect(await list.locator("> li").evaluateAll((ls) => ls.map((l) => (l as HTMLElement).dataset.id))).toEqual(open);
  // A how-to with a link to its page.
  const reel = list.locator('li[data-id="DK7.5"]');
  await expect(reel.getByRole("checkbox", { name: /^DK7\.5 Record parts on REEL/ })).not.toBeChecked();
  await expect(reel.getByRole("link", { name: "/desk/" }).first()).toHaveAttribute("href", "/desk/");
  // Tick one, note another: kept over a reload.
  await reel.getByRole("checkbox").check();
  await list.locator('li[data-id="DK8.10"]').getByRole("textbox", { name: "Note for DK8.10" }).fill("grid ok, zoom a bit slow");
  await expect(todo.locator("summary")).toHaveText(`To check: ${open.length - 1}`);
  await page.reload();
  await todo.locator("summary").click();
  await expect(page.locator('li[data-id="DK7.5"]').getByRole("checkbox")).toBeChecked();
  await expect(page.getByRole("textbox", { name: "Note for DK8.10" })).toHaveValue("grid ok, zoom a bit slow");
  // Copy for Claude: the ticked ones and every note.
  await page.getByRole("button", { name: "Copy for Claude" }).click();
  await expect(page.locator(".desk-todo-msg")).toHaveText("Copied: paste it to Claude.");
  const text = await page.evaluate(() => (window as unknown as { copied: string }).copied);
  expect(text).toContain("Done: DK7.5 Record parts on REEL");
  expect(text).toContain("DK8.10 Check the desk and panel notes: grid ok, zoom a bit slow");
  await expect(page.locator(".desk-todo-msg")).toHaveText("Copied: paste it to Claude.");
});
