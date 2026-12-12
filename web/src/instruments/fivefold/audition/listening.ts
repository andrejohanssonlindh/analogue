// P14.1: Fivefold's listening page (web/audition/index.html): the kit listening page
// over its factory bank, renders in web/public/audition/presets/.

import "../instrument"; // registers Fivefold: first
import type { AudioRuntime } from "../../../kit/audio/runtime";
import { listeningPage } from "../../../kit/audition/listening";
import type { NoteRouter } from "../../../kit/input/notes";

declare global {
  interface Window {
    fivefoldAudition: { runtime: AudioRuntime; router: NoteRouter };
  }
}
window.fivefoldAudition = listeningPage("presets");
