// P10.8: make the page cross-origin isolated where the host cannot send COOP/COEP
// (GitHub Pages). Registers public/coi-sw.js and reloads once, so the document is served
// with the headers. If service workers are unavailable or the browser still does not
// isolate the page, nothing more happens: the audio engine uses the message-port path.

const RELOADED = "kit-coi-reloaded"; // sessionStorage: one reload per tab

export function ensureIsolation(): void {
  if (globalThis.crossOriginIsolated) {
    sessionStorage.removeItem(RELOADED);
    return;
  }
  if (!("serviceWorker" in navigator) || !window.isSecureContext) return;
  navigator.serviceWorker
    .register(`${import.meta.env.BASE_URL}coi-sw.js`)
    .then(async () => {
      // Already served through the worker but not isolated: the browser does not honour
      // the headers. Stay on the fallback.
      if (navigator.serviceWorker.controller) return;
      await navigator.serviceWorker.ready;
      // One reload per tab session, so a browser that never isolates cannot loop.
      if (sessionStorage.getItem(RELOADED)) return;
      sessionStorage.setItem(RELOADED, "1");
      location.reload();
    })
    .catch(() => {
      // Registration refused (private mode, policy): message-port fallback.
    });
}
