#!/usr/bin/env node
/**
 * Fails when a literal colour appears outside src/theme.
 *
 * Allowed:
 *   - src/theme/tokens.css (the single source of design tokens)
 *   - src/theme/themes.ts  (metadata only; even there literals are disallowed)
 *   - test files and src/test (fixtures/assertions are not shipped UI)
 *
 * Not allowed in components or styles:
 *   #rgb, #rrggbb, #rrggbbaa, rgb(...), rgba(...), hsl(...), hsla(...)
 */
import { readdirSync, readFileSync, statSync } from "node:fs";
import { join, relative, sep } from "node:path";

const ROOT = process.cwd();
const SRC = join(ROOT, "src");
const ALLOWED_DIR = join("src", "theme") + sep;
const COLOR_LITERAL = /(#[0-9a-fA-F]{3,8}\b|\brgba?\s*\(|\bhsla?\s*\()/g;
const SCAN_EXTENSIONS = new Set([".ts", ".tsx", ".css", ".js", ".jsx"]);

function walk(dir) {
  return readdirSync(dir, { withFileTypes: true }).flatMap((entry) => {
    const path = join(dir, entry.name);
    if (entry.isDirectory()) return walk(path);
    return statSync(path).isFile() ? [path] : [];
  });
}

const violations = [];

for (const file of walk(SRC)) {
  const relativePath = relative(ROOT, file);
  const extension = relativePath.slice(relativePath.lastIndexOf("."));
  if (!SCAN_EXTENSIONS.has(extension)) continue;
  if (relativePath.endsWith(".test.ts") || relativePath.endsWith(".test.tsx")) {
    continue;
  }
  if (relativePath.startsWith(join("src", "test") + sep)) continue;
  if (relativePath.startsWith(ALLOWED_DIR)) continue;

  const lines = readFileSync(file, "utf8").split("\n");
  lines.forEach((line, index) => {
    const matches = [...line.matchAll(COLOR_LITERAL)];
    if (matches.length > 0) {
      violations.push({
        file: relativePath,
        line: index + 1,
        text: line.trim().slice(0, 120),
      });
    }
  });
}

if (violations.length > 0) {
  console.error("Hardcoded colour literals found outside src/theme:\n");
  for (const violation of violations) {
    console.error(`  ${violation.file}:${violation.line}  ${violation.text}`);
  }
  console.error(
    "\nUse a semantic token from src/theme/tokens.css instead of a literal colour.",
  );
  process.exit(1);
}

console.log("Hardcoded colour check passed (tokens are centralized).");
