// W0.6: the random seed setting. Engines draw every random value (start phases, noise,
// random steps) from streams of one 64-bit seed, given when the engine is created, so a
// render with the same seed and events is identical. The page keeps the seed in its
// settings as hex; "New seed" draws one from crypto.getRandomValues (the only unseeded
// value, and it is stored); Reset restores the default. A new seed applies when audio
// next starts (the engine is created with it).

/** The engines' default seed (the kit host's, kit/audio/synth.ts). */
export const SEED_DEFAULT = "5eedf1e5";

/** A seed as 1–16 lowercase hex digits; anything else is the default. */
export function cleanSeed(s: unknown): string {
  const t = typeof s === "string" ? s.trim().toLowerCase().replace(/^0x/, "") : "";
  return /^[0-9a-f]{1,16}$/.test(t) ? t : SEED_DEFAULT;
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

/** The settings-sheet field: a text input named `name` and a "New seed" button. Use its
 * `html` inside an instrument's SettingsForm, `read`/`show` in its read/show, and `wire`
 * in its `wire`. */
export function seedField(name = "seed") {
  const input = (f: HTMLFormElement) => f.elements.namedItem(name) as HTMLInputElement;
  return {
    html: `
    <label>Random seed <span class="seed-row"><input type="text" name="${name}" inputmode="latin" spellcheck="false"
      autocomplete="off" maxlength="18" pattern="(0x)?[0-9a-fA-F]{1,16}" />
      <button type="button" data-act="new-seed">New seed</button></span>
      <small>Hex. Every random value the engine draws follows from it; applies when audio next starts.</small></label>`,
    read: (f: HTMLFormElement) => cleanSeed(input(f).value),
    show: (f: HTMLFormElement, seed: string) => {
      input(f).value = cleanSeed(seed);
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
