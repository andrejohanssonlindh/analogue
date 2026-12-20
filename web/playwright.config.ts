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
    // The WASM real-time factor runs alone: web/bench, playwright.cpu.config.ts (D-055).
    // Playwright's WebKit on Windows has no Web Audio (no AudioContext or
    // OfflineAudioContext), so locally the audio tests run in Chromium. The webkit-audio
    // project runs them in WebKit on Linux, in CI (.github/workflows/web-audio.yml).
    // D-045.
    {
      name: "webkit",
      testIgnore: [/pages\.spec\.ts/, /engine\.spec\.ts/, /lifecycle\.spec\.ts/, /(^|[\\/])input\.spec\.ts$/, /cpu\.spec\.ts/, /fallback\.spec\.ts/, /settings-audio\.spec\.ts/, /wiring\.spec\.ts/, /listening-live\.spec\.ts/, /arp-audio\.spec\.ts/, /kettle-audio\.spec\.ts/, /desk-audio\.spec\.ts/, /host-audio\.spec\.ts/, /desk-host\.spec\.ts/, /desk-transport\.spec\.ts/, /desk-cables-audio\.spec\.ts/, /desk-output-audio\.spec\.ts/, /desk-input\.spec\.ts/, /desk-listen\.spec\.ts/, /desk-fray-audio\.spec\.ts/, /desk-samples-audio\.spec\.ts/, /desk-tempo\.spec\.ts/, /desk-tape-audio\.spec\.ts/, /desk-tangle-audio\.spec\.ts/, /desk-spool-audio\.spec\.ts/, /desk-reel-audio\.spec\.ts/, /desk-crumb-audio\.spec\.ts/, /desk-clock-audio\.spec\.ts/, /desk-seq-audio\.spec\.ts/, /desk-recipe-audio\.spec\.ts/, /desk-ferment-audio\.spec\.ts/, /desk-timer-audio\.spec\.ts/, /desk-midi-out\.spec\.ts/, /desk-device\.spec\.ts/, /desk-hook-audio\.spec\.ts/, /desk-song-audio\.spec\.ts/, /desk-supper-audio\.spec\.ts/, /skillet-page\.spec\.ts/, /skillet-memory\.spec\.ts/, /colander-page\.spec\.ts/, /whisk-page\.spec\.ts/, /curdle-page\.spec\.ts/],
      use: { ...devices["Desktop Safari"], baseURL: `http://localhost:${devPort}/` },
    },
    // Audio tests in WebKit: Linux only (CI). The CPU threshold is for desktop Chromium.
    ...(process.platform === "linux"
      ? [
          {
            name: "webkit-audio",
            testMatch: [/engine\.spec\.ts/, /lifecycle\.spec\.ts/, /(^|[\\/])input\.spec\.ts$/, /fallback\.spec\.ts/, /settings-audio\.spec\.ts/, /wiring\.spec\.ts/, /listening-live\.spec\.ts/, /arp-audio\.spec\.ts/, /kettle-audio\.spec\.ts/, /desk-audio\.spec\.ts/, /host-audio\.spec\.ts/, /desk-host\.spec\.ts/, /desk-transport\.spec\.ts/, /desk-cables-audio\.spec\.ts/, /desk-output-audio\.spec\.ts/, /desk-fray-audio\.spec\.ts/, /desk-samples-audio\.spec\.ts/, /desk-tempo\.spec\.ts/, /desk-tape-audio\.spec\.ts/, /desk-tangle-audio\.spec\.ts/, /desk-spool-audio\.spec\.ts/, /desk-reel-audio\.spec\.ts/, /desk-crumb-audio\.spec\.ts/, /desk-clock-audio\.spec\.ts/, /desk-seq-audio\.spec\.ts/, /desk-recipe-audio\.spec\.ts/, /desk-ferment-audio\.spec\.ts/, /desk-timer-audio\.spec\.ts/, /desk-midi-out\.spec\.ts/, /desk-device\.spec\.ts/, /desk-hook-audio\.spec\.ts/, /desk-song-audio\.spec\.ts/, /desk-supper-audio\.spec\.ts/, /skillet-page\.spec\.ts/, /skillet-memory\.spec\.ts/, /colander-page\.spec\.ts/, /whisk-page\.spec\.ts/, /curdle-page\.spec\.ts/],
            use: { ...devices["Desktop Safari"], baseURL: `http://localhost:${devPort}/` },
          },
        ]
      : []),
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
