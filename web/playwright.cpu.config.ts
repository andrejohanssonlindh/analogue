import { defineConfig, devices } from "@playwright/test";

// The WASM real-time factor alone: one worker, one test, its own invocation, after the
// main suite (check.py step web-cpu). Inside the main run it read about 20 % lower even
// when scheduled last (D-055).
const devPort = 5173;

export default defineConfig({
  testDir: "./bench",
  workers: 1,
  retries: 0,
  reporter: [["list"]],
  projects: [
    {
      name: "chromium-cpu",
      use: { ...devices["Desktop Chrome"], baseURL: `http://localhost:${devPort}/` },
    },
  ],
  webServer: {
    command: `npx vite --port ${devPort} --strictPort`,
    url: `http://localhost:${devPort}/`,
    reuseExistingServer: !process.env.CI,
    timeout: 60_000,
  },
});
