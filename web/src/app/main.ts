// App entry. The panel UI (P11) and audio runtime (P10) mount here.

const app = document.querySelector<HTMLElement>("#app");
if (!app) throw new Error("#app missing");

const heading = document.createElement("h1");
heading.textContent = "Fivefold";
const statusLine = document.createElement("p");
statusLine.textContent = globalThis.crossOriginIsolated
  ? "Cross-origin isolated: shared-memory audio path available."
  : "Not cross-origin isolated: message-port audio path will be used.";
app.append(heading, statusLine);

export {};
