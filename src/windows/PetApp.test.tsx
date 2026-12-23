import { act, fireEvent, render, screen, waitFor } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type {
  MonitorDto,
  PetCursorEvent,
  PetGeometryDto,
  PetMoveResultDto,
  SettingsDto,
  WindowStateEvent,
} from "../lib/ipc/types";
import { DEFAULT_SETTINGS, DEFAULT_WELLBEING } from "../test/fixtures";
import { PetApp } from "./PetApp";

const mocks = vi.hoisted(() => ({
  fetchCompanionState: vi.fn(),
  petGetState: vi.fn(),
  petMove: vi.fn(),
  petResetPosition: vi.fn(),
  petSetPointerCapture: vi.fn(),
  petSetResting: vi.fn(),
  windowCommand: vi.fn(),
  listenSettingsChanged: vi.fn(),
  listenWindowState: vi.fn(),
  listenWellbeingUpdate: vi.fn(),
  listenTelemetryUpdate: vi.fn(),
  listenCompanionUpdate: vi.fn(),
  listenCompanionAlert: vi.fn(),
  listenPetCursor: vi.fn(),
}));

vi.mock("../lib/ipc/commands", async (importOriginal) => {
  const actual = await importOriginal<typeof import("../lib/ipc/commands")>();
  return {
    ...actual,
    fetchCompanionState: mocks.fetchCompanionState,
    petGetState: mocks.petGetState,
    petMove: mocks.petMove,
    petResetPosition: mocks.petResetPosition,
    petSetPointerCapture: mocks.petSetPointerCapture,
    petSetResting: mocks.petSetResting,
    windowCommand: mocks.windowCommand,
  };
});

vi.mock("../lib/ipc/events", () => ({
  listenSettingsChanged: mocks.listenSettingsChanged,
  listenWindowState: mocks.listenWindowState,
  listenWellbeingUpdate: mocks.listenWellbeingUpdate,
  listenTelemetryUpdate: mocks.listenTelemetryUpdate,
  listenCompanionUpdate: mocks.listenCompanionUpdate,
  listenCompanionAlert: mocks.listenCompanionAlert,
  listenPetCursor: mocks.listenPetCursor,
}));

const MONITORS: MonitorDto[] = [
  {
    name: "eDP-1",
    x: 0,
    y: 0,
    width: 1920,
    height: 1080,
    scaleFactor: 1,
    isPrimary: true,
  },
];

const GEOMETRY: PetGeometryDto = {
  x: 500,
  y: 400,
  width: 128,
  height: 128,
  scaleFactor: 1,
  monitorName: "eDP-1",
  monitors: MONITORS,
  positioningSupported: true,
  cursorTrackingSupported: true,
};

const MOVE_RESULT: PetMoveResultDto = {
  x: 540,
  y: 410,
  width: 128,
  height: 128,
  scaleFactor: 1,
  monitorName: "eDP-1",
  clampedX: false,
  clampedY: false,
};

let settingsHandler: ((settings: SettingsDto) => void) | null = null;
let windowHandler: ((state: WindowStateEvent) => void) | null = null;
let cursorHandler: ((event: PetCursorEvent) => void) | null = null;

describe("PetApp", () => {
  beforeEach(() => {
    for (const mock of Object.values(mocks)) mock.mockReset();
    settingsHandler = null;
    windowHandler = null;
    cursorHandler = null;

    mocks.fetchCompanionState.mockRejectedValue(new Error("no companion"));
    mocks.petGetState.mockResolvedValue(GEOMETRY);
    mocks.petMove.mockResolvedValue(MOVE_RESULT);
    mocks.petSetPointerCapture.mockResolvedValue(undefined);
    mocks.petSetResting.mockResolvedValue(undefined);
    mocks.windowCommand.mockResolvedValue(undefined);
    mocks.listenSettingsChanged.mockImplementation(
      (handler: (settings: SettingsDto) => void) => {
        settingsHandler = handler;
        return Promise.resolve(() => {});
      },
    );
    mocks.listenWindowState.mockImplementation(
      (handler: (state: WindowStateEvent) => void) => {
        windowHandler = handler;
        return Promise.resolve(() => {});
      },
    );
    mocks.listenPetCursor.mockImplementation(
      (handler: (event: PetCursorEvent) => void) => {
        cursorHandler = handler;
        return Promise.resolve(() => {});
      },
    );
    for (const mock of [
      mocks.listenWellbeingUpdate,
      mocks.listenTelemetryUpdate,
      mocks.listenCompanionUpdate,
      mocks.listenCompanionAlert,
    ]) {
      mock.mockResolvedValue(() => {});
    }
  });

  afterEach(() => {
    vi.useRealTimers();
    vi.restoreAllMocks();
  });

  function renderPet(settings: SettingsDto = DEFAULT_SETTINGS) {
    return render(
      <PetApp
        settings={settings}
        initialWellbeing={DEFAULT_WELLBEING}
        monitors={MONITORS}
      />,
    );
  }

  async function waitForGeometry() {
    await waitFor(() => expect(mocks.petGetState).toHaveBeenCalled());
    await act(async () => {
      await Promise.resolve();
      await Promise.resolve();
    });
  }

  it("renders an independent active pet and handles click + double-click dashboard open", async () => {
    const view = renderPet();
    await waitForGeometry();

    const root = screen.getByTestId("pet-window");
    const mascot = screen.getByTestId("pet-mascot");
    expect(root).toHaveAttribute("data-active", "true");
    expect(mascot).toHaveAttribute("data-state", "IDLE");
    expect(mascot).toHaveAttribute("data-reduced-motion", "false");
    expect(view.container.querySelector('[data-peek="false"]')).not.toBeNull();

    // Two quick clicks: first bounces, second becomes a double-click and opens
    // the main dashboard.
    fireEvent.pointerDown(root, { button: 0, clientX: 20, clientY: 20, pointerId: 1 });
    fireEvent.pointerUp(root, { button: 0, clientX: 20, clientY: 20, pointerId: 1 });
    await waitFor(() =>
      expect(mascot).toHaveAttribute("data-state", "HAPPY"),
    );

    fireEvent.pointerDown(root, { button: 0, clientX: 21, clientY: 20, pointerId: 1 });
    fireEvent.pointerUp(root, { button: 0, clientX: 21, clientY: 20, pointerId: 1 });
    await waitFor(() =>
      expect(mascot).toHaveAttribute("data-state", "EXCITED"),
    );
    expect(mocks.windowCommand).toHaveBeenCalledWith("open_dashboard");
    expect(mocks.petSetPointerCapture).toHaveBeenCalledWith(true);
    expect(mocks.petSetPointerCapture).toHaveBeenCalledWith(false);
  });

  it("drags the native window with pointer capture and clamps movement", async () => {
    const view = renderPet();
    await waitForGeometry();
    const root = screen.getByTestId("pet-window");

    fireEvent.pointerDown(root, { button: 0, clientX: 20, clientY: 20, pointerId: 1 });
    fireEvent.pointerMove(root, { clientX: 60, clientY: 30, pointerId: 1 });
    expect(screen.getByTestId("pet-mascot")).toHaveAttribute(
      "data-dragging",
      "true",
    );
    await waitFor(() =>
      expect(mocks.petMove).toHaveBeenCalledWith(540, 410, false),
    );
    fireEvent.pointerUp(root, { button: 0, clientX: 60, clientY: 30, pointerId: 1 });
    expect(screen.getByTestId("pet-mascot")).toHaveAttribute(
      "data-dragging",
      "false",
    );
    expect(view.container).toBeTruthy();
  });

  it("supports hold-to-pet and shy recovery", async () => {
    vi.useFakeTimers();
    renderPet();
    await act(async () => {
      await Promise.resolve();
      await Promise.resolve();
      await Promise.resolve();
    });
    const root = screen.getByTestId("pet-window");
    const mascot = screen.getByTestId("pet-mascot");

    fireEvent.pointerDown(root, { button: 0, clientX: 20, clientY: 20, pointerId: 1 });
    act(() => {
      vi.advanceTimersByTime(500);
    });
    expect(mascot).toHaveAttribute("data-petting", "true");
    expect(mascot).toHaveAttribute("data-prop", "heart");

    fireEvent.pointerUp(root, { button: 0, clientX: 20, clientY: 20, pointerId: 1 });
    expect(mascot).toHaveAttribute("data-state", "SHY");
    expect(mascot).toHaveAttribute("data-petting", "false");
  });

  it("pauses when the widget hides the pet, resumes on restore, and follows setting toggles", async () => {
    renderPet();
    await waitForGeometry();
    const root = screen.getByTestId("pet-window");
    const mascot = screen.getByTestId("pet-mascot");

    act(() => {
      windowHandler?.({
        displayMode: "floating",
        widget: {
          widthLogical: 380,
          opacity: 0.94,
          alwaysOnTop: true,
        },
        widgetHiddenReasons: [],
        widgetVisible: true,
        widgetCollapsed: false,
        mainVisible: false,
        relaxVisible: false,
        petVisible: false,
        petHiddenReasons: ["fullscreen"],
      });
    });
    expect(root).toHaveAttribute("data-active", "false");
    expect(mascot).toHaveAttribute("data-active", "false");

    act(() => {
      windowHandler?.({
        displayMode: "floating",
        widget: {
          widthLogical: 380,
          opacity: 0.94,
          alwaysOnTop: true,
        },
        widgetHiddenReasons: [],
        widgetVisible: true,
        widgetCollapsed: false,
        mainVisible: false,
        relaxVisible: false,
        petVisible: true,
        petHiddenReasons: [],
      });
    });
    expect(root).toHaveAttribute("data-active", "true");
    expect(mascot).toHaveAttribute("data-active", "true");

    act(() => {
      settingsHandler?.({
        ...DEFAULT_SETTINGS,
        desktopPet: { ...DEFAULT_SETTINGS.desktopPet, enabled: false },
      });
    });
    expect(root).toHaveAttribute("data-active", "false");

    act(() => {
      settingsHandler?.(DEFAULT_SETTINGS);
    });
    expect(root).toHaveAttribute("data-active", "true");
  });

  it("tracks the cursor for looks and dodges fast cursor movement", async () => {
    let now = 1_700_000_000_000;
    vi.spyOn(Date, "now").mockImplementation(() => now);
    renderPet();
    await waitForGeometry();
    const mascot = screen.getByTestId("pet-mascot");

    const centerX = GEOMETRY.x + GEOMETRY.width / 2;
    const centerY = GEOMETRY.y + GEOMETRY.height / 2;
    act(() => {
      cursorHandler?.({
        x: centerX + 10,
        y: centerY,
        over: true,
        inside: true,
        windowX: 64,
        windowY: 64,
        width: 128,
        height: 128,
      });
    });
    expect(mascot).toHaveAttribute("data-state", "CURIOUS");
    expect(mascot).toHaveAttribute("data-activity", "look_cursor");

    now += 20;
    act(() => {
      cursorHandler?.({
        x: centerX + 90,
        y: centerY + 50,
        over: true,
        inside: true,
        windowX: 120,
        windowY: 110,
        width: 128,
        height: 128,
      });
    });
    expect(mascot).toHaveAttribute("data-state", "SURPRISED");
    expect(mascot).toHaveAttribute("data-activity", "dodge");
  });

  it("honours reduced motion by stopping ambient animations and motion loops", async () => {
    const originalMatchMedia = window.matchMedia;
    const listeners: Array<() => void> = [];
    window.matchMedia = vi.fn().mockReturnValue({
      matches: true,
      media: "(prefers-reduced-motion: reduce)",
      addEventListener: (_type: string, cb: () => void) => listeners.push(cb),
      removeEventListener: vi.fn(),
      addListener: vi.fn(),
      removeListener: vi.fn(),
      dispatchEvent: vi.fn(),
      onchange: null,
    }) as unknown as typeof window.matchMedia;

    try {
      renderPet();
      await waitForGeometry();
      const root = screen.getByTestId("pet-window");
      const mascot = screen.getByTestId("pet-mascot");
      expect(root).toHaveAttribute("data-reduced-motion", "true");
      expect(mascot).toHaveAttribute("data-reduced-motion", "true");
      expect(mascot).toHaveAttribute("data-active", "false");
      expect(mocks.petMove).not.toHaveBeenCalled();
    } finally {
      window.matchMedia = originalMatchMedia;
    }
  });

  it("walks in, greets briefly, walks out, and hides the window between visits (including Wayland runway)", async () => {
    vi.useFakeTimers();
    mocks.petGetState.mockResolvedValue({
      ...GEOMETRY,
      width: 340,
      height: 132,
      positioningSupported: false,
      cursorTrackingSupported: false,
    });

    renderPet();
    await act(async () => {
      await Promise.resolve();
      await Promise.resolve();
      await Promise.resolve();
    });

    const root = screen.getByTestId("pet-window");
    expect(root).toHaveAttribute("data-runway", "true");
    expect(root).toHaveAttribute("data-visit-phase", "enter");
    expect(root).toHaveAttribute("data-visit-dir", "ltr");

    // Finish the 1650ms walk-in -> enters "present" and greets with a wave.
    act(() => {
      vi.advanceTimersByTime(1700);
    });
    expect(root).toHaveAttribute("data-visit-phase", "present");
    expect(screen.getByTestId("pet-mascot")).toHaveAttribute(
      "data-activity",
      "wave",
    );

    // Finish the 4800ms visit -> transitions to "exit" walk-out.
    act(() => {
      vi.advanceTimersByTime(4850);
    });
    expect(root).toHaveAttribute("data-visit-phase", "exit");

    // Finish the 1650ms walk-out -> hides native window via petSetResting(true, 75000).
    act(() => {
      vi.advanceTimersByTime(1700);
    });
    expect(root).toHaveAttribute("data-visit-phase", "resting");
    expect(mocks.petSetResting).toHaveBeenCalledWith(true, 75_000);
    expect(mocks.petMove).not.toHaveBeenCalled();

    // When the native shell hides and later wakes the window, the next visit
    // walks in from the opposite side.
    act(() => {
      windowHandler?.({
        displayMode: "floating",
        widget: { widthLogical: 380, opacity: 0.94, alwaysOnTop: true },
        widgetHiddenReasons: [],
        widgetVisible: true,
        widgetCollapsed: false,
        mainVisible: false,
        relaxVisible: false,
        petVisible: false,
        petHiddenReasons: ["resting"],
      });
    });
    expect(root).toHaveAttribute("data-active", "false");

    act(() => {
      windowHandler?.({
        displayMode: "floating",
        widget: { widthLogical: 380, opacity: 0.94, alwaysOnTop: true },
        widgetHiddenReasons: [],
        widgetVisible: true,
        widgetCollapsed: false,
        mainVisible: false,
        relaxVisible: false,
        petVisible: true,
        petHiddenReasons: [],
      });
    });
    expect(root).toHaveAttribute("data-active", "true");
    expect(root).toHaveAttribute("data-visit-phase", "enter");
    expect(root).toHaveAttribute("data-visit-dir", "rtl");
  });
});
