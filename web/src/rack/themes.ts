// R4: rack themes. Each theme is a set of the kit's panel and patch bay CSS variables
// (D-075), applied inline to a slot's panel and bay, so a slot may differ from the rack.
// "black" is the rack's stylesheet as it stands (no inline values).

export interface Theme {
  id: string;
  name: string;
  /** Panel variables (kit/ui/panel.css). */
  panel: Record<string, string>;
  /** Patch bay variables (kit/ui/patchbay.css). */
  bay: Record<string, string>;
}

export const THEMES: readonly Theme[] = [
  { id: "black", name: "Black", panel: {}, bay: {} },
  {
    id: "silver",
    name: "Silver",
    panel: {
      "--panel-bg": "#c9c8c3",
      "--panel-edge": "#9a9993",
      "--legend": "#141414",
      "--legend-dim": "#383835",
      "--accent": "#b3261e",
      "--knob": "#111",
      "--scale-mark": "#161616",
      "--knob-skirt": "#1a1a1a",
      "--knob-rim": "#4d4d4a",
      "--knob-cap": "#262626",
      "--knob-line": "#f4f1ea",
      "--lever-metal": "#efefeb",
      "--lever-nut": "#5f5f5a",
    },
    bay: {
      "--pb-bg": "#bebdb7",
      "--pb-edge": "#8f8e88",
      "--pb-legend": "#141414",
      "--pb-dim": "#33332f",
      "--pb-accent": "#b3261e",
      "--pb-socket": "#0a0a0a",
    },
  },
  {
    id: "navy",
    name: "Navy",
    panel: {
      "--panel-bg": "#1d2a33",
      "--panel-edge": "#2c3e4a",
      "--legend": "#efe6d2",
      "--legend-dim": "#a9b4b9",
      "--accent": "#e0a23a",
      "--knob": "#10171c",
      "--scale-mark": "#e6dfcf",
      "--knob-skirt": "#10171c",
      "--knob-rim": "#3a4d59",
      "--knob-cap": "#1a252d",
      "--knob-line": "#f4ecd9",
    },
    bay: {
      "--pb-bg": "#1a262e",
      "--pb-edge": "#2c3e4a",
      "--pb-legend": "#efe6d2",
      "--pb-dim": "#a9b4b9",
      "--pb-accent": "#e0a23a",
      "--pb-socket": "#070b0e",
    },
  },
  {
    id: "cream",
    name: "Cream",
    panel: {
      "--panel-bg": "#e8e1cf",
      "--panel-edge": "#b9ae94",
      "--legend": "#2a2118",
      "--legend-dim": "#54442f",
      "--accent": "#8a3b12",
      "--knob": "#1c1712",
      "--scale-mark": "#2a2118",
      "--knob-skirt": "#1f1a14",
      "--knob-rim": "#5c5040",
      "--knob-cap": "#2c251d",
      "--knob-line": "#f3ead6",
      "--lever-metal": "#f6f2e8",
      "--lever-nut": "#6a5d4a",
    },
    bay: {
      "--pb-bg": "#ddd5c0",
      "--pb-edge": "#ada288",
      "--pb-legend": "#2a2118",
      "--pb-dim": "#4c3d2a",
      "--pb-accent": "#8a3b12",
      "--pb-socket": "#120e0a",
    },
  },
  {
    id: "graphite",
    name: "Graphite",
    panel: {
      "--panel-bg": "#2b2b2e",
      "--panel-edge": "#45454a",
      "--legend": "#f0eee8",
      "--legend-dim": "#bebcb4",
      "--accent": "#ff8a3d",
      "--knob": "#141416",
      "--scale-mark": "#ecebe6",
      "--knob-skirt": "#18181b",
      "--knob-rim": "#55555b",
      "--knob-cap": "#202024",
      "--knob-line": "#ff8a3d",
    },
    bay: {
      "--pb-bg": "#262629",
      "--pb-edge": "#45454a",
      "--pb-legend": "#f0eee8",
      "--pb-dim": "#bebcb4",
      "--pb-accent": "#ff8a3d",
      "--pb-socket": "#09090a",
    },
  },
];

const ALL_VARS = [...new Set(THEMES.flatMap((t) => [...Object.keys(t.panel), ...Object.keys(t.bay)]))];

export const themeById = (id: string): Theme | undefined => THEMES.find((t) => t.id === id);

/** Put `theme` on a slot's panel and bay elements (clearing any earlier theme). */
export function applyTheme(theme: Theme, panel: HTMLElement, bay?: HTMLElement): void {
  for (const el of [panel, bay]) for (const v of ALL_VARS) el?.style.removeProperty(v);
  for (const [k, v] of Object.entries(theme.panel)) panel.style.setProperty(k, v);
  for (const [k, v] of Object.entries(theme.bay)) bay?.style.setProperty(k, v);
}
