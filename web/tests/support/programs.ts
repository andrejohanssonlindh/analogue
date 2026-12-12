// Programs view helpers: in dropdown mode (ProgramsOptions.dropdown) the list and the
// actions are inside a closed dropdown until its head button is pressed.
import type { Page } from "@playwright/test";

/** Open the programs dropdown if the page has one and it is closed. */
export async function openPrograms(page: Page): Promise<void> {
  const t = page.locator("#program-toggle");
  if ((await t.count()) && (await t.getAttribute("aria-expanded")) !== "true") await t.click();
}
