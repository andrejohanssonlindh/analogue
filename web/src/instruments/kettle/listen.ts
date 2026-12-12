// K5.2: Kettle's listening page (web/kettle/listen/): the kit listening page over its
// factory bank, renders in web/public/audition/kettle/.

import "./instrument"; // registers Kettle: first
import type { AudioRuntime } from "../../kit/audio/runtime";
import { listeningPage } from "../../kit/audition/listening";
import type { NoteRouter } from "../../kit/input/notes";

declare global {
  interface Window {
    kettleAudition: { runtime: AudioRuntime; router: NoteRouter };
  }
}
window.kettleAudition = listeningPage("kettle");
