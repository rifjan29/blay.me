import { readFileSync } from "node:fs";
import { join } from "node:path";
import { execFileSync } from "node:child_process";
import { describe, expect, it } from "vitest";
import {
  ALL_THEMES,
  COLOR_THEMES,
  DEFAULT_THEME_ID,
  PRESET_THEMES,
  SURFACE_STYLES,
  themeFromId,
  themeId,
} from "./themes";

const tokensCss = readFileSync(
  join(process.cwd(), "src", "theme", "tokens.css"),
  "utf8",
);

const EXPECTED_TOKENS = [
  "--surface-base",
  "--surface-window",
  "--surface-sidebar",
  "--surface-card",
  "--surface-elevated",
  "--surface-widget",
  "--surface-track",
  "--surface-tile",
  "--surface-tile-hover",
  "--surface-glass-sheen",
  "--border-color",
  "--border-strong-color",
  "--border",
  "--border-strong",
  "--shadow-window",
  "--shadow-card",
  "--shadow-widget",
  "--shadow-button",
  "--shadow-track",
  "--radius-window",
  "--radius-card",
  "--radius-button",
  "--radius-badge",
  "--radius-widget",
  "--backdrop-filter",
  "--accent",
  "--accent-bright",
  "--accent-text",
  "--accent-soft",
  "--accent-border",
  "--secondary",
  "--tertiary",
  "--warn",
  "--warn-soft",
  "--danger",
  "--danger-soft",
  "--text-primary",
  "--text-secondary",
  "--text-muted",
  "--text-inverse",
  "--chart-glow",
  "--wallpaper",
] as const;

interface TokenBlock {
  color: string;
  surface: string;
  tokens: Map<string, string>;
}

function parseTokenBlocks(css: string): TokenBlock[] {
  const blockPattern =
    /\[data-color="([a-z]+)"\]\[data-surface="([a-z]+)"\]\s*\{([^}]*)\}/g;
  const blocks: TokenBlock[] = [];
  for (const match of css.matchAll(blockPattern)) {
    const tokens = new Map<string, string>();
    for (const line of match[3].split("\n")) {
      const declaration = line.match(/^\s*(--[a-z0-9-]+):\s*(.+);\s*$/);
      if (declaration) tokens.set(declaration[1], declaration[2].trim());
    }
    blocks.push({ color: match[1], surface: match[2], tokens });
  }
  return blocks;
}

function luminance(hex: string): number {
  const value = hex.replace("#", "");
  const channels = [0, 2, 4].map((offset) =>
    parseInt(value.slice(offset, offset + 2), 16),
  );
  const [r, g, b] = channels.map((channel) => {
    const normalized = channel / 255;
    return normalized <= 0.03928
      ? normalized / 12.92
      : Math.pow((normalized + 0.055) / 1.055, 2.4);
  });
  return 0.2126 * r + 0.7152 * g + 0.0722 * b;
}

function contrast(foreground: string, background: string): number {
  const lighter = Math.max(luminance(foreground), luminance(background));
  const darker = Math.min(luminance(foreground), luminance(background));
  return (lighter + 0.05) / (darker + 0.05);
}

describe("theme token system", () => {
  const blocks = parseTokenBlocks(tokensCss);

  it("defines exactly the twelve built-in themes", () => {
    expect(blocks).toHaveLength(12);
    const ids = blocks.map((block) => themeId(block.color as never, block.surface as never));
    expect(ids.sort()).toEqual(ALL_THEMES.map((theme) => theme.id).sort());
  });

  it.each(parseTokenBlocks(tokensCss).map((block) => [`${block.color}:${block.surface}`, block] as const))(
    "%s defines the complete token set",
    (_id, block) => {
      const keys = [...block.tokens.keys()].sort();
      expect(keys).toEqual([...EXPECTED_TOKENS].sort());
      for (const token of EXPECTED_TOKENS) {
        expect(block.tokens.get(token), `${token} must not be empty`).toBeTruthy();
      }
    },
  );

  it.each(parseTokenBlocks(tokensCss).map((block) => [`${block.color}:${block.surface}`, block] as const))(
    "%s keeps text and accent contrast at WCAG AA or better",
    (_id, block) => {
      const base = block.tokens.get("--surface-base")!;
      const primary = block.tokens.get("--text-primary")!;
      const secondary = block.tokens.get("--text-secondary")!;
      const muted = block.tokens.get("--text-muted")!;
      const accent = block.tokens.get("--accent")!;
      const accentText = block.tokens.get("--accent-text")!;

      expect(contrast(primary, base), "text-primary on surface-base").toBeGreaterThanOrEqual(4.5);
      expect(contrast(secondary, base), "text-secondary on surface-base").toBeGreaterThanOrEqual(4.5);
      expect(contrast(muted, base), "text-muted on surface-base").toBeGreaterThanOrEqual(4.5);
      expect(contrast(accentText, accent), "accent-text on accent").toBeGreaterThanOrEqual(4.5);
    },
  );

  it("has one metadata entry per built-in theme and six presets", () => {
    expect(COLOR_THEMES).toHaveLength(6);
    expect(SURFACE_STYLES).toHaveLength(3);
    expect(ALL_THEMES).toHaveLength(12);
    expect(PRESET_THEMES.map((theme) => theme.id)).toEqual([
      "dark:glass",
      "light:glass",
      "neon:glass",
      "mono:flat",
      "soft:clay",
      "terminal:flat",
    ]);
    expect(ALL_THEMES.find((theme) => theme.id === DEFAULT_THEME_ID)?.name).toBe(
      "Dark Glass",
    );
  });

  it("parses only complete, known theme ids", () => {
    expect(themeFromId("neon:clay")).toMatchObject({
      id: "neon:clay",
      color: "neon",
      surface: "clay",
      name: "Neon Clay",
    });
    expect(themeFromId("dark")).toBeNull();
    expect(themeFromId("dark:glass:extra")).toBeNull();
    expect(themeFromId("purple:glass")).toBeNull();
    expect(themeFromId("dark:plastic")).toBeNull();
  });

  it("forbids hardcoded colour literals outside src/theme", () => {
    const output = execFileSync(
      process.execPath,
      ["scripts/check-hardcoded-colors.mjs"],
      { cwd: process.cwd(), encoding: "utf8" },
    );
    expect(output).toContain("Hardcoded colour check passed");
  });
});
