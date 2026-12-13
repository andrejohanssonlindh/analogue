// W0.6: the random seed setting. Engines draw every random value (start phases, noise,
// random steps) from streams of one 64-bit seed, given when the engine is created, so a
// render with the same seed and events is identical. The page keeps the seed in its
// settings as hex; "New seed" draws one from crypto.getRandomValues (the only unseeded
// value, and it is stored); Reset restores the default. The engine is created with the
// seed when the page starts its audio, so a new seed applies then: with audio already
// on, after a reload (W0.8, D-123). A typed seed that is not hex keeps the last valid one.

/** The engines' default seed (the kit host's, kit/audio/synth.ts). */
export const SEED_DEFAULT = "5eedf1e5";

/** A seed as 1–16 lowercase hex digits; anything else is `fallback` (the default). */
export function cleanSeed(s: unknown, fallback: string = SEED_DEFAULT): string {
  const t = typeof s === "string" ? s.trim().toLowerCase().replace(/^0x/, "") : "";
  return /^[0-9a-f]{1,16}$/.test(t) ? t : fallback;
}

/** The seed for the engine (kit/audio/synth.ts `seed`). */
export function seedValue(s: string): bigint {
  return BigInt(`0x${cleanSeed(s)}`);
}

/** A fresh seed: 16 hex digits from the browser's random source. */
export function newSeed(rand: (a: Uint32Array<ArrayBuffer>) => void = (a) => crypto.getRandomValues(a)): string {
  const w = new Uint32Array(2);
  rand(w);
  return Array.from(w, (x) => x.toString(16).padStart(8, "0")).join("");
}

/** The settings-sheet field: a text input named `name` and, beside its label, a "New
 * seed" button. Use its `html` inside an instrument's SettingsForm, `read`/`show` in its
 * read/show, and `wire` in its `wire`. */
export function seedField(name = "seed") {
  const input = (f: HTMLFormElement) => f.elements.namedItem(name) as HTMLInputElement;
  // The last valid seed shown or read: what an invalid entry falls back to.
  let last = SEED_DEFAULT;
  return {
    html: `
    <div class="seed-field"><label>Random seed <input type="text" name="${name}" inputmode="latin" spellcheck="false"
      autocomplete="off" maxlength="18" pattern="(0x)?[0-9a-fA-F]{1,16}" />
      <small>Hex. Every random value the engine draws follows from it. Applies when audio starts; with audio on, reload the page.</small></label>
      <button type="button" data-act="new-seed">New seed</button></div>`,
    /** The typed seed, cleaned; an invalid one is replaced by the last valid one. */
    read: (f: HTMLFormElement) => {
      last = cleanSeed(input(f).value, last);
      input(f).value = last;
      return last;
    },
    show: (f: HTMLFormElement, seed: string) => {
      last = cleanSeed(seed, last);
      input(f).value = last;
    },
    /** The button sets a fresh seed and commits it like an edit. */
    wire: (f: HTMLFormElement) => {
      f.querySelector('[data-act="new-seed"]')!.addEventListener("click", () => {
        input(f).value = newSeed();
        input(f).dispatchEvent(new Event("change", { bubbles: true }));
      });
    },
  };
}
