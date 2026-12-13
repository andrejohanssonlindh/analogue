// W5.3: Whisk's listening page (web/whisk/listen/): the kit listening page over its
// factory bank, renders in web/public/audition/whisk/.

import "./instrument"; // registers Whisk: first
import type { AudioRuntime } from "../../kit/audio/runtime";
import { listeningPage } from "../../kit/audition/listening";
import type { NoteRouter } from "../../kit/input/notes";

declare global {
  interface Window {
    whiskAudition: { runtime: AudioRuntime; router: NoteRouter };
  }
}
window.whiskAudition = listeningPage("whisk");
