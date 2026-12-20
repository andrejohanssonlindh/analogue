// CU1.6: Curdle's listening page (web/curdle/listen/): the kit listening page over its
// factory bank, renders in web/public/audition/curdle/.

import "./instrument"; // registers Curdle: first
import type { AudioRuntime } from "../../kit/audio/runtime";
import { listeningPage } from "../../kit/audition/listening";
import type { NoteRouter } from "../../kit/input/notes";

declare global {
  interface Window {
    curdleAudition: { runtime: AudioRuntime; router: NoteRouter };
  }
}
window.curdleAudition = listeningPage("curdle");
