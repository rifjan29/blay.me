import { readFileSync, readdirSync, statSync } from "node:fs";
import { join } from "node:path";
import { describe, expect, it } from "vitest";

function readJson<T>(relativePath: string): T {
  return JSON.parse(
    readFileSync(join(process.cwd(), relativePath), "utf8"),
  ) as T;
}

function collectFiles(
  relativeDirectory: string,
  extensions: string[],
  skipDirectories: string[] = [],
): string[] {
  const root = join(process.cwd(), relativeDirectory);
  const files: string[] = [];
  const visit = (directory: string) => {
    for (const entry of readdirSync(directory)) {
      const absolute = join(directory, entry);
      if (statSync(absolute).isDirectory()) {
        if (skipDirectories.includes(entry)) continue;
        visit(absolute);
      } else if (extensions.some((extension) => entry.endsWith(extension))) {
        files.push(absolute);
      }
    }
  };
  visit(root);
  return files;
}

interface TauriConfig {
  identifier: string;
  app: {
    windows: Array<{ label: string }>;
    security: { csp: string; devCsp: string };
  };
}

interface Capability {
  identifier: string;
  windows: string[];
  permissions: string[];
}

const CONFIG = readJson<TauriConfig>("src-tauri/tauri.conf.json");
const CAPABILITY_FILES = ["main.json", "widget.json", "relax.json", "pet.json"];

describe("desktop security contract", () => {
  it("uses the agreed bundle identifier and creates windows lazily from Rust", () => {
    expect(CONFIG.identifier).toBe("me.blay.desktop");
    expect(CONFIG.app.windows.map((window) => window.label)).toEqual([]);
  });

  it("keeps production CSP free of remote scripts, network sources, and eval", () => {
    const csp = CONFIG.app.security.csp;

    expect(csp).toContain("default-src 'self'");
    expect(csp).toContain("script-src 'self'");
    expect(csp).toContain("connect-src 'self' ipc: http://ipc.localhost");
    expect(csp).toContain("media-src 'none'");
    expect(csp).toContain("object-src 'none'");
    expect(csp).toContain("frame-src 'none'");
    expect(csp).not.toContain("unsafe-eval");
    expect(csp).not.toMatch(/connect-src[^;]*\*/);
    expect(csp).not.toMatch(/script-src[^;]*unsafe-inline/);
    expect(csp).not.toContain("http://localhost");
    expect(csp).not.toContain("ws://");
  });

  it("limits dev CSP differences to Vite HMR on localhost", () => {
    const devCsp = CONFIG.app.security.devCsp;

    expect(devCsp).toContain("http://localhost:1420");
    expect(devCsp).toContain("ws://localhost:1420");
    expect(devCsp).not.toContain("unsafe-eval");
    expect(devCsp).not.toMatch(/\*/);
  });

  it.each(CAPABILITY_FILES)(
    "keeps %s restricted to event subscription permissions",
    (file) => {
      const capability = readJson<Capability>(
        `src-tauri/capabilities/${file}`,
      );

      expect(capability.permissions.length).toBeGreaterThan(0);
      for (const permission of capability.permissions) {
        expect([
          "core:event:allow-listen",
          "core:event:allow-unlisten",
        ]).toContain(permission);
      }
      for (const forbidden of [
        "fs",
        "shell",
        "http",
        "process",
        "clipboard",
        "window:",
      ]) {
        expect(capability.permissions.join(" ")).not.toContain(forbidden);
      }
      expect(capability.windows.length).toBeGreaterThan(0);
    },
  );

  it("does not depend on Tauri filesystem, shell, HTTP, or process plugins", () => {
    const manifest = readJson<{
      dependencies: Record<string, string>;
      devDependencies: Record<string, string>;
    }>("package.json");
    const frontendPackages = Object.keys({
      ...manifest.dependencies,
      ...manifest.devDependencies,
    });

    for (const forbidden of [
      "@tauri-apps/plugin-fs",
      "@tauri-apps/plugin-shell",
      "@tauri-apps/plugin-http",
      "@tauri-apps/plugin-process",
      "@tauri-apps/plugin-clipboard-manager",
    ]) {
      expect(frontendPackages).not.toContain(forbidden);
    }
  });

  it("never spawns external processes from production Rust code (AC-SEC-06)", () => {
    const rustFiles = [
      ...collectFiles("crates", [".rs"], ["tests"]),
      ...collectFiles("src-tauri/src", [".rs"]),
    ];
    expect(rustFiles.length).toBeGreaterThan(0);

    const commandPattern =
      /\bCommand\s*::\s*(?:new|output|spawn|status)\b|\bstd\s*::\s*process\s*::\s*Command\b|\btokio\s*::\s*process\s*::\s*Command\b/;
    const offenders = rustFiles.flatMap((file) =>
      readFileSync(file, "utf8")
        .split("\n")
        .map((line, index) => ({ file, line: index + 1, source: line.trim() }))
        .filter(({ source }) => commandPattern.test(source)),
    );
    expect(offenders).toEqual([]);
  });

  it("never uses browser network APIs or dynamic HTML injection in frontend sources (AC-SEC-01/05)", () => {
    const sourceFiles = collectFiles("src", [".ts", ".tsx"], ["test"]).filter(
      (file) => !/\.test\.(?:ts|tsx)$/.test(file),
    );
    expect(sourceFiles.length).toBeGreaterThan(0);

    const forbiddenPattern =
      /\bfetch\s*\(|\bnew\s+(?:XMLHttpRequest|WebSocket|EventSource|Function)\b|\bXMLHttpRequest\s*\(|\bWebSocket\s*\(|\bEventSource\s*\(|\bnavigator\s*\.\s*sendBeacon\s*\(|\bdangerouslySetInnerHTML\b|\beval\s*\(/;
    const offenders = sourceFiles.flatMap((file) =>
      readFileSync(file, "utf8")
        .split("\n")
        .map((line, index) => ({ file, line: index + 1, source: line.trim() }))
        .filter(({ source }) => forbiddenPattern.test(source)),
    );
    expect(offenders).toEqual([]);
  });
});
