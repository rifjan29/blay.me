import { act, fireEvent, render, screen, waitFor } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { ThemeProvider } from "./ThemeProvider";
import { themeFromId } from "./themes";
import { useTheme } from "./useTheme";

const mocks = vi.hoisted(() => ({
  setThemeSelection: vi.fn(),
  listenThemeSelectionChanged: vi.fn(),
}));

vi.mock("../lib/ipc/commands", () => ({
  setThemeSelection: mocks.setThemeSelection,
}));

vi.mock("../lib/ipc/events", () => ({
  listenThemeSelectionChanged: mocks.listenThemeSelectionChanged,
}));

function ThemeProbe() {
  const { theme, followSystem, setTheme, setFollowSystem, isSaving, error } =
    useTheme();
  return (
    <div>
      <span data-testid="active-theme">{theme.id}</span>
      <span data-testid="follow-system">{followSystem ? "on" : "off"}</span>
      <span data-testid="saving">{isSaving ? "saving" : "idle"}</span>
      {error ? <span role="alert">{error}</span> : null}
      <button type="button" onClick={() => void setTheme("light:glass")}>
        Switch to light
      </button>
      <button type="button" onClick={() => void setFollowSystem(true)}>
        Follow system
      </button>
    </div>
  );
}

function mockMatchMedia(initialDark: boolean) {
  let matches = initialDark;
  const listeners = new Set<(event: MediaQueryListEvent) => void>();
  const query = {
    get matches() {
      return matches;
    },
    media: "(prefers-color-scheme: dark)",
    onchange: null,
    addEventListener: (_type: string, listener: (event: MediaQueryListEvent) => void) => {
      listeners.add(listener);
    },
    removeEventListener: (_type: string, listener: (event: MediaQueryListEvent) => void) => {
      listeners.delete(listener);
    },
    addListener: () => {},
    removeListener: () => {},
    dispatchEvent: () => true,
  };
  vi.stubGlobal(
    "matchMedia",
    vi.fn(() => query as unknown as MediaQueryList),
  );
  return {
    setDark(next: boolean) {
      matches = next;
      act(() => {
        listeners.forEach((listener) =>
          listener({ matches: next } as MediaQueryListEvent),
        );
      });
    },
  };
}

describe("ThemeProvider", () => {
  beforeEach(() => {
    mocks.listenThemeSelectionChanged.mockReset();
    mocks.listenThemeSelectionChanged.mockResolvedValue(() => {});
    mocks.setThemeSelection.mockReset();
  });

  afterEach(() => {
    vi.unstubAllGlobals();
  });

  it("applies the initial theme and switches live through the IPC command", async () => {
    mocks.setThemeSelection.mockResolvedValue({
      themeId: "light:glass",
      name: "Light Glass",
      colorTheme: "light",
      surfaceStyle: "glass",
      followsSystem: false,
    });

    render(
      <ThemeProvider initialTheme={themeFromId("dark:glass")!}>
        <ThemeProbe />
      </ThemeProvider>,
    );

    expect(screen.getByTestId("active-theme")).toHaveTextContent("dark:glass");
    expect(document.documentElement.dataset.color).toBe("dark");
    expect(document.documentElement.dataset.surface).toBe("glass");

    fireEvent.click(screen.getByRole("button", { name: "Switch to light" }));

    await waitFor(() => {
      expect(screen.getByTestId("active-theme")).toHaveTextContent("light:glass");
    });
    expect(mocks.setThemeSelection).toHaveBeenCalledWith("light:glass", false);
    expect(document.documentElement.dataset.color).toBe("light");
    expect(document.documentElement.style.colorScheme).toBe("light");
    expect(window.localStorage.getItem("blay.theme.v1")).toBe("light:glass");
    expect(window.localStorage.getItem("blay.followSystem.v1")).toBe("false");
  });

  it("keeps the previous theme and surfaces an error when persistence fails", async () => {
    mocks.setThemeSelection.mockRejectedValue({
      code: "Storage",
      message: "Local data could not be read or written.",
    });

    render(
      <ThemeProvider initialTheme={themeFromId("neon:flat")!}>
        <ThemeProbe />
      </ThemeProvider>,
    );

    fireEvent.click(screen.getByRole("button", { name: "Switch to light" }));

    expect(await screen.findByRole("alert")).toHaveTextContent(
      "Local data could not be read or written.",
    );
    expect(screen.getByTestId("active-theme")).toHaveTextContent("neon:flat");
    expect(document.documentElement.dataset.color).toBe("neon");
    expect(document.documentElement.dataset.surface).toBe("flat");
  });

  it("does not call the backend when persistence is disabled", async () => {
    render(
      <ThemeProvider initialTheme={themeFromId("dark:glass")!} persist={false}>
        <ThemeProbe />
      </ThemeProvider>,
    );

    fireEvent.click(screen.getByRole("button", { name: "Switch to light" }));

    await waitFor(() => {
      expect(screen.getByTestId("active-theme")).toHaveTextContent("light:glass");
    });
    expect(mocks.setThemeSelection).not.toHaveBeenCalled();
    expect(mocks.listenThemeSelectionChanged).not.toHaveBeenCalled();
  });

  it("follows the OS color preference live in System mode", async () => {
    const media = mockMatchMedia(true);
    render(
      <ThemeProvider
        initialTheme={themeFromId("light:flat")!}
        initialFollowSystem
        persist={false}
      >
        <ThemeProbe />
      </ThemeProvider>,
    );

    expect(screen.getByTestId("follow-system")).toHaveTextContent("on");
    expect(screen.getByTestId("active-theme")).toHaveTextContent("dark:glass");
    expect(document.documentElement.dataset.color).toBe("dark");

    media.setDark(false);
    await waitFor(() => {
      expect(screen.getByTestId("active-theme")).toHaveTextContent("light:glass");
    });
    expect(document.documentElement.dataset.color).toBe("light");
    expect(document.documentElement.dataset.surface).toBe("glass");
  });

  it("persists System mode through set_theme_selection", async () => {
    mockMatchMedia(false);
    mocks.setThemeSelection.mockResolvedValue({
      themeId: "light:glass",
      name: "Light Glass",
      colorTheme: "light",
      surfaceStyle: "glass",
      followsSystem: true,
    });

    render(
      <ThemeProvider initialTheme={themeFromId("dark:clay")!}>
        <ThemeProbe />
      </ThemeProvider>,
    );

    fireEvent.click(screen.getByRole("button", { name: "Follow system" }));

    await waitFor(() => {
      expect(mocks.setThemeSelection).toHaveBeenCalledWith("light:glass", true);
    });
    await waitFor(() => {
      expect(screen.getByTestId("active-theme")).toHaveTextContent("light:glass");
      expect(screen.getByTestId("follow-system")).toHaveTextContent("on");
    });
  });
});
