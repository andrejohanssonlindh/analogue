// P10.8: cross-origin isolation for static hosting that cannot set headers (GitHub Pages).
// Adds COOP/COEP (and CORP) to every response this worker serves, so the page becomes
// crossOriginIsolated and the audio engine can use shared memory. Registered by
// src/app/coi.ts, which reloads the page once so the document itself gets the headers.
// All our resources are same-origin, so COEP require-corp blocks nothing we load.

self.addEventListener("install", () => self.skipWaiting());
self.addEventListener("activate", (e) => e.waitUntil(self.clients.claim()));

self.addEventListener("fetch", (e) => {
  const req = e.request;
  // Requests the worker may not re-issue (DevTools quirk); let the browser handle them.
  if (req.cache === "only-if-cached" && req.mode !== "same-origin") return;
  e.respondWith(
    fetch(req).then((res) => {
      if (res.status === 0) return res; // opaque: headers cannot be read or set
      const headers = new Headers(res.headers);
      headers.set("Cross-Origin-Opener-Policy", "same-origin");
      headers.set("Cross-Origin-Embedder-Policy", "require-corp");
      headers.set("Cross-Origin-Resource-Policy", "same-origin");
      return new Response(res.body, { status: res.status, statusText: res.statusText, headers });
    }),
  );
});
