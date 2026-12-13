// C5.2: Colander's listening page (web/colander/listen/): the kit listening page over its
// factory bank, renders in web/public/audition/colander/.

import "./instrument"; // registers Colander: first
import type { AudioRuntime } from "../../kit/audio/runtime";
import { listeningPage } from "../../kit/audition/listening";
import type { NoteRouter } from "../../kit/input/notes";

declare global {
  interface Window {
    colanderAudition: { runtime: AudioRuntime; router: NoteRouter };
  }
}
window.colanderAudition = listeningPage("colander");
