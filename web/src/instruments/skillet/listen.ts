// S5.4: Skillet's listening page (web/skillet/listen/): the kit listening page over its
// factory bank, renders in web/public/audition/skillet/.

import "./instrument"; // registers Skillet: first
import type { AudioRuntime } from "../../kit/audio/runtime";
import { listeningPage } from "../../kit/audition/listening";
import type { NoteRouter } from "../../kit/input/notes";

declare global {
  interface Window {
    skilletAudition: { runtime: AudioRuntime; router: NoteRouter };
  }
}
window.skilletAudition = listeningPage("skillet");
