import { defineConfig, devices } from "@playwright/test";

const devPort = 5173;
const pagesPort = 4174;
const pagesBase = "/analogue/";

export default defineConfig({
  testDir: "./tests",
  fullyParallel: true,
  forbidOnly: !!process.env.CI,
  retries: 0,
  reporter: [["list"]],
  projects: [
    // Dev server with COOP/COEP.
    {
      name: "chromium",
      testIgnore: /pages\.spec\.ts/,
      use: { ...devices["Desktop Chrome"], baseURL: `http://localhost:${devPort}/` },
    },
    // Playwright's WebKit on Windows has no Web Audio (no AudioContext or
    // OfflineAudioContext), so the audio tests run in Chromium only; Safari is checked on
    // the user's devices (H3). D-045.
    {
      name: "webkit",
      testIgnore: [/pages\.spec\.ts/, /engine\.spec\.ts/, /lifecycle\.spec\.ts/, /input\.spec\.ts/],
      use: { ...devices["Desktop Safari"], baseURL: `http://localhost:${devPort}/` },
    },
    // Production build as GitHub Pages serves it: base path, no isolation headers.
    {
      name: "pages-chromium",
      testMatch: /pages\.spec\.ts/,
      use: { ...devices["Desktop Chrome"], baseURL: `http://localhost:${pagesPort}${pagesBase}` },
    },
  ],
  webServer: [
    {
      command: `npx vite --port ${devPort} --strictPort`,
      url: `http://localhost:${devPort}/`,
      reuseExistingServer: !process.env.CI,
      timeout: 60_000,
    },
    {
      command: `npx vite build --outDir dist-pages --emptyOutDir && node tests/support/static-server.mjs dist-pages ${pagesPort} ${pagesBase}`,
      url: `http://localhost:${pagesPort}${pagesBase}`,
      env: { VITE_BASE: pagesBase },
      reuseExistingServer: false,
      timeout: 120_000,
    },
  ],
});
