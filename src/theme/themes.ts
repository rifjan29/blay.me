export const COLOR_THEMES = [
  {
    id: "dark",
    label: "Dark",
    description: "Charcoal canvas with a natural emerald accent.",
  },
  {
    id: "light",
    label: "Light",
    description: "Soft off-white canvas with a fresh emerald accent.",
  },
  {
    id: "neon",
    label: "Neon",
    description: "Deep graphite canvas with a precise neon accent.",
  },
  {
    id: "mono",
    label: "Mono",
    description: "Minimalist monochrome black and white.",
  },
  {
    id: "soft",
    label: "Soft",
    description: "Warm, gentle, and playful paper-clay tones.",
  },
  {
    id: "terminal",
    label: "Terminal",
    description: "Crisp developer console aesthetic.",
  },
] as const;

export const SURFACE_STYLES = [
  {
    id: "glass",
    label: "Glass",
    description: "Translucent blur with a fine specular border.",
  },
  {
    id: "flat",
    label: "Flat",
    description: "Opaque surfaces, crisp borders, and no elevation.",
  },
  {
    id: "clay",
    label: "Clay",
    description: "Soft matte depth with pillowy radii and bevels.",
  },
] as const;

export type ColorTheme = (typeof COLOR_THEMES)[number]["id"];
export type SurfaceStyle = (typeof SURFACE_STYLES)[number]["id"];

export interface ThemeSelection {
  id: string;
  color: ColorTheme;
  surface: SurfaceStyle;
  name: string;
}

export const DEFAULT_THEME_ID = "dark:glass";

const BUILTIN_SPECS: ReadonlyArray<readonly [ColorTheme, SurfaceStyle, string]> = [
  ["dark", "glass", "Dark Glass"],
  ["dark", "flat", "Dark Flat"],
  ["dark", "clay", "Dark Clay"],
  ["light", "glass", "Light Glass"],
  ["light", "flat", "Light Flat"],
  ["light", "clay", "Light Clay"],
  ["neon", "glass", "Neon Accent"],
  ["neon", "flat", "Neon Flat"],
  ["neon", "clay", "Neon Clay"],
  ["mono", "flat", "Mono"],
  ["soft", "clay", "Soft"],
  ["terminal", "flat", "Terminal"],
];

const NAMES = new Map<string, string>(
  BUILTIN_SPECS.map(([c, s, name]) => [`${c}:${s}`, name]),
);

export const ALL_THEMES: readonly ThemeSelection[] = BUILTIN_SPECS.map(
  ([color, surface, name]) => ({
    id: `${color}:${surface}`,
    color,
    surface,
    name,
  }),
);

export const SIGNATURE_THEMES: readonly ThemeSelection[] = [
  "mono:flat",
  "soft:clay",
  "terminal:flat",
].map((id) => {
  const theme = ALL_THEMES.find((candidate) => candidate.id === id);
  if (!theme) {
    throw new Error(`Missing built-in signature theme: ${id}`);
  }
  return theme;
});

export const PRESET_THEMES: readonly ThemeSelection[] = [
  "dark:glass",
  "light:glass",
  "neon:glass",
  "mono:flat",
  "soft:clay",
  "terminal:flat",
].map((id) => {
  const theme = ALL_THEMES.find((candidate) => candidate.id === id);
  if (!theme) {
    throw new Error(`Missing built-in theme preset: ${id}`);
  }
  return theme;
});

export function isColorTheme(value: string): value is ColorTheme {
  return COLOR_THEMES.some((theme) => theme.id === value);
}

export function isSurfaceStyle(value: string): value is SurfaceStyle {
  return SURFACE_STYLES.some((surface) => surface.id === value);
}

export function themeFromId(id: string): ThemeSelection | null {
  const [color, surface, ...rest] = id.split(":");
  if (rest.length > 0 || !color || !surface) return null;
  if (!isColorTheme(color) || !isSurfaceStyle(surface)) return null;
  const name = NAMES.get(id);
  if (!name) return null;
  return {
    id,
    color,
    surface,
    name,
  };
}

export function themeId(color: ColorTheme, surface: SurfaceStyle): string {
  return `${color}:${surface}`;
}

export const THEME_CACHE_KEY = "blay.theme.v1";
export const FOLLOW_SYSTEM_CACHE_KEY = "blay.followSystem.v1";

/** System mode maps the OS color scheme onto the two glass surfaces. */
export function systemThemeFor(prefersDark: boolean): ThemeSelection {
  const id = prefersDark ? "dark:glass" : "light:glass";
  const theme = themeFromId(id);
  if (!theme) {
    throw new Error(`Missing built-in system theme: ${id}`);
  }
  return theme;
}
