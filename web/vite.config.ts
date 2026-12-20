import { fileURLToPath } from "node:url";
import { defineConfig } from "vite";

// SharedArrayBuffer (parameter ring buffer) needs cross-origin isolation.
// Dev and preview servers send the headers; GitHub Pages cannot (see task P10.8).
const isolationHeaders = {
  "Cross-Origin-Opener-Policy": "same-origin",
  "Cross-Origin-Embedder-Policy": "require-corp",
};

export default defineConfig({
  // Pages serves the site under /<repo>/; set VITE_BASE=/analogue/ for that build (P0.5a).
  base: process.env.VITE_BASE ?? "/",
  server: {
    headers: isolationHeaders,
    port: 5173,
    strictPort: true,
    // The factory programs are read from ../presets (P11.3).
    fs: { allow: [fileURLToPath(new URL("..", import.meta.url))] },
  },
  preview: { headers: isolationHeaders, port: 4173, strictPort: true },
  build: {
    target: "es2022",
    // Multi-page: the lander, one page per instrument, the audition and dev pages.
    rollupOptions: {
      input: {
        lander: fileURLToPath(new URL("./index.html", import.meta.url)),
        fivefold: fileURLToPath(new URL("./fivefold/index.html", import.meta.url)),
        kettle: fileURLToPath(new URL("./kettle/index.html", import.meta.url)),
        "kettle-listen": fileURLToPath(new URL("./kettle/listen/index.html", import.meta.url)),
        "skillet-listen": fileURLToPath(new URL("./skillet/listen/index.html", import.meta.url)),
        skillet: fileURLToPath(new URL("./skillet/index.html", import.meta.url)),
        colander: fileURLToPath(new URL("./colander/index.html", import.meta.url)),
        "colander-listen": fileURLToPath(new URL("./colander/listen/index.html", import.meta.url)),
        whisk: fileURLToPath(new URL("./whisk/index.html", import.meta.url)),
        "whisk-listen": fileURLToPath(new URL("./whisk/listen/index.html", import.meta.url)),
        curdle: fileURLToPath(new URL("./curdle/index.html", import.meta.url)),
        "curdle-listen": fileURLToPath(new URL("./curdle/listen/index.html", import.meta.url)),
        desk: fileURLToPath(new URL("./desk/index.html", import.meta.url)),
        manual: fileURLToPath(new URL("./manual/index.html", import.meta.url)),
        "desk-listen": fileURLToPath(new URL("./desk/listen/index.html", import.meta.url)),
        filter: fileURLToPath(new URL("./audition/filter.html", import.meta.url)),
        guide: fileURLToPath(new URL("./audition/guide.html", import.meta.url)),
        listening: fileURLToPath(new URL("./audition/index.html", import.meta.url)),
        harness: fileURLToPath(new URL("./dev/synth.html", import.meta.url)),
      },
    },
  },
});
