// App entry. The panel UI (P11) mounts here; for now: start audio, status, a test tone.

import { AudioRuntime, type RuntimeState } from "../audio/runtime";

const app = document.querySelector<HTMLElement>("#app");
if (!app) throw new Error("#app missing");

const heading = document.createElement("h1");
heading.textContent = "Fivefold";
const statusLine = document.createElement("p");
statusLine.textContent = globalThis.crossOriginIsolated
  ? "Cross-origin isolated: shared-memory audio path available."
  : "Not cross-origin isolated: message-port audio path will be used.";

const start = document.createElement("button");
start.type = "button";
start.textContent = "Start audio";
const audioStatus = document.createElement("p");
audioStatus.id = "audio-status";
audioStatus.textContent = "Audio: off";

// Tests may force a rate: ?rate=44100 (P10.3).
const forced = Number(new URLSearchParams(location.search).get("rate")) || undefined;
const labels: Record<RuntimeState, string> = {
  idle: "off",
  starting: "starting…",
  running: "running",
  suspended: "suspended (tap to resume)",
  interrupted: "interrupted (tap to resume)",
  closed: "stopped",
  error: "error",
};
const runtime = new AudioRuntime({
  sampleRate: forced,
  onState: (s, detail) => {
    const ctx = runtime.ctx;
    const extra = ctx && s === "running" ? ` · ${ctx.sampleRate / 1000} kHz · ${runtime.synth?.mode ?? ""}` : "";
    audioStatus.textContent = `Audio: ${labels[s]}${extra}${detail ? ` (${detail})` : ""}`;
    audioStatus.dataset.state = s;
  },
});
start.addEventListener("click", () => void runtime.start());

app.append(heading, statusLine, start, audioStatus);

declare global {
  interface Window {
    fivefoldRuntime: AudioRuntime;
  }
}
window.fivefoldRuntime = runtime;

export {};
