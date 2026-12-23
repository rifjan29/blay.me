import { fireEvent, render, screen, waitFor } from "@testing-library/react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import App from "./App";
import {
  EMPTY_TELEMETRY,
  READY_PAYLOAD,
  SAMPLE_HEALTH,
  SAMPLE_TELEMETRY,
} from "./test/fixtures";
import type { BootstrapPayload } from "./lib/ipc/types";

const mocks = vi.hoisted(() => ({
  fetchBootstrap: vi.fn(),
  fetchTelemetry: vi.fn(),
  fetchSettings: vi.fn(),
  updateSetting: vi.fn(),
  setTheme: vi.fn(),
  setThemeSelection: vi.fn(),
  fetchThemeFollowsSystem: vi.fn(),
  windowCommand: vi.fn(),
  widgetSetGeometry: vi.fn(),
  testNotification: vi.fn(),
  fetchWellbeingState: vi.fn(),
  startBreak: vi.fn(),
  snoozeBreak: vi.fn(),
  dismissBreak: vi.fn(),
  deleteWellbeingHistory: vi.fn(),
  focusStart: vi.fn(),
  focusStop: vi.fn(),
  relaxSessionStart: vi.fn(),
  relaxSessionFinish: vi.fn(),
  relaxSetVolume: vi.fn(),
  fetchHealthEvaluation: vi.fn(),
  deleteMetricsHistory: vi.fn(),
  deleteNotificationHistory: vi.fn(),
  deleteAllHistory: vi.fn(),
  createBackup: vi.fn(),
  listBackups: vi.fn(),
  restoreBackup: vi.fn(),
  listenSettingsChanged: vi.fn(),
  listenThemeSelectionChanged: vi.fn(),
  listenTelemetryUpdate: vi.fn(),
  listenWindowState: vi.fn(),
  listenNavigate: vi.fn(),
  listenWellbeingUpdate: vi.fn(),
  listenAppToast: vi.fn(),
  listenHealthUpdate: vi.fn(),
  listenCompanionUpdate: vi.fn(),
  listenCompanionAlert: vi.fn(),
  fetchCompanionState: vi.fn(),
  widgetSetExpanded: vi.fn(),
}));

vi.mock("./lib/ipc/commands", async (importOriginal) => {
  const actual = await importOriginal<typeof import("./lib/ipc/commands")>();
  return {
    ...actual,
    isTauriRuntime: () => true,
    fetchBootstrap: mocks.fetchBootstrap,
    fetchTelemetry: mocks.fetchTelemetry,
    fetchSettings: mocks.fetchSettings,
    updateSetting: mocks.updateSetting,
    setTheme: mocks.setTheme,
    setThemeSelection: mocks.setThemeSelection,
    fetchThemeFollowsSystem: mocks.fetchThemeFollowsSystem,
    windowCommand: mocks.windowCommand,
    widgetSetGeometry: mocks.widgetSetGeometry,
    widgetSetExpanded: mocks.widgetSetExpanded,
    testNotification: mocks.testNotification,
    fetchWellbeingState: mocks.fetchWellbeingState,
    startBreak: mocks.startBreak,
    snoozeBreak: mocks.snoozeBreak,
    dismissBreak: mocks.dismissBreak,
    deleteWellbeingHistory: mocks.deleteWellbeingHistory,
    focusStart: mocks.focusStart,
    focusStop: mocks.focusStop,
    relaxSessionStart: mocks.relaxSessionStart,
    relaxSessionFinish: mocks.relaxSessionFinish,
    relaxSetVolume: mocks.relaxSetVolume,
    fetchHealthEvaluation: mocks.fetchHealthEvaluation,
    deleteMetricsHistory: mocks.deleteMetricsHistory,
    deleteNotificationHistory: mocks.deleteNotificationHistory,
    deleteAllHistory: mocks.deleteAllHistory,
    createBackup: mocks.createBackup,
    listBackups: mocks.listBackups,
    restoreBackup: mocks.restoreBackup,
    fetchCompanionState: mocks.fetchCompanionState,
  };
});

vi.mock("./lib/ipc/events", () => ({
  listenSettingsChanged: mocks.listenSettingsChanged,
  listenThemeSelectionChanged: mocks.listenThemeSelectionChanged,
  listenTelemetryUpdate: mocks.listenTelemetryUpdate,
  listenWindowState: mocks.listenWindowState,
  listenNavigate: mocks.listenNavigate,
  listenWellbeingUpdate: mocks.listenWellbeingUpdate,
  listenAppToast: mocks.listenAppToast,
  listenHealthUpdate: mocks.listenHealthUpdate,
  listenCompanionUpdate: mocks.listenCompanionUpdate,
  listenCompanionAlert: mocks.listenCompanionAlert,
}));

function resetMocks() {
  for (const mock of Object.values(mocks)) {
    mock.mockReset();
  }
  for (const mock of [
    mocks.listenSettingsChanged,
    mocks.listenThemeSelectionChanged,
    mocks.listenTelemetryUpdate,
    mocks.listenWindowState,
    mocks.listenNavigate,
    mocks.listenWellbeingUpdate,
    mocks.listenAppToast,
    mocks.listenHealthUpdate,
    mocks.listenCompanionUpdate,
    mocks.listenCompanionAlert,
  ]) {
    mock.mockResolvedValue(() => {});
  }
  mocks.fetchCompanionState.mockRejectedValue(new Error("test-no-companion"));
  mocks.widgetSetExpanded.mockResolvedValue(true);
  mocks.fetchTelemetry.mockResolvedValue(EMPTY_TELEMETRY);
  mocks.fetchHealthEvaluation.mockResolvedValue(SAMPLE_HEALTH);
  mocks.listBackups.mockResolvedValue([]);
  mocks.relaxSessionFinish.mockResolvedValue(READY_PAYLOAD.initialWellbeing);
  mocks.relaxSetVolume.mockResolvedValue(READY_PAYLOAD.settings);
}

describe("App bootstrap flow", () => {
  beforeEach(() => {
    window.history.replaceState({}, "", "/");
    resetMocks();
  });

  it("shows a loading state while bootstrap is pending", () => {
    mocks.fetchBootstrap.mockReturnValue(new Promise(() => {}));

    render(<App />);

    expect(screen.getByRole("status")).toHaveTextContent(
      "Menyalakan pemantau lokal",
    );
    expect(screen.getByText(/tidak ada koneksi ke mana-mana/i)).toBeInTheDocument();
  });

  it("renders the dashboard with live bootstrap telemetry in Indonesian by default", async () => {
    mocks.fetchBootstrap.mockResolvedValue({
      ...READY_PAYLOAD,
      initialTelemetry: SAMPLE_TELEMETRY,
    } satisfies BootstrapPayload);

    render(<App />);

    expect(
      await screen.findByRole("heading", {
        name: "Kondisi laptop saat ini",
      }),
    ).toBeInTheDocument();
    expect(screen.getByText("Pembacaan sensor langsung")).toBeInTheDocument();
    expect(
      document.querySelector('[data-metric="cpu"][data-status="available"]'),
    ).toHaveTextContent("37.5%");
    await waitFor(() => {
      expect(mocks.listenThemeSelectionChanged).toHaveBeenCalledTimes(1);
    });
  });

  it("renders the widget window from the query parameter", async () => {
    window.history.replaceState({}, "", "/?window=widget");
    mocks.fetchBootstrap.mockResolvedValue(READY_PAYLOAD);

    render(<App />);

    const widget = await screen.findByRole("region", { name: "Widget blay.me" });
    expect(widget).toBeInTheDocument();
    expect(
      document.querySelector('[data-metric="cpu"][data-status="available"]'),
    ).toHaveTextContent("38%");
    expect(screen.getByRole("button", { name: "Geser widget" })).toBeInTheDocument();
  });

  it("passes initial wellbeing and compositor capability into the widget window", async () => {
    window.history.replaceState({}, "", "/?window=widget");
    mocks.fetchBootstrap.mockResolvedValue({
      ...READY_PAYLOAD,
      transparencySupported: false,
    });

    render(<App />);

    const widget = await screen.findByRole("region", { name: "Widget blay.me" });
    expect(widget).toHaveAttribute("data-composited", "false");
    expect(document.querySelector('[data-metric="screen"]')).toHaveTextContent(
      "2j 0m",
    );
  });

  it("renders the Relax window with scenes, soundscapes, and a break timer", async () => {
    window.history.replaceState({}, "", "/?window=relax");
    mocks.fetchBootstrap.mockResolvedValue(READY_PAYLOAD);
    mocks.relaxSessionStart.mockResolvedValue({
      ...READY_PAYLOAD.initialWellbeing,
      relax: {
        active: true,
        sessionId: 1,
        startedAt: Math.floor(Date.now() / 1000),
        plannedSeconds: 300,
        source: "manual",
      },
    });

    render(<App />);

    expect(
      await screen.findByRole("heading", { name: "Rebahan mata sebentar" }),
    ).toBeInTheDocument();
    expect(screen.getByText("Mode Santai")).toBeInTheDocument();
    expect(
      await screen.findByRole("timer", { name: "Mode Santai" }),
    ).toBeInTheDocument();
    expect(screen.getByRole("group", { name: "Pemandangan" })).toBeInTheDocument();
    expect(screen.getByRole("group", { name: "Suara latar" })).toBeInTheDocument();
    expect(mocks.relaxSessionStart).toHaveBeenCalledWith({
      source: "manual",
      plannedSeconds: 300,
    });
  });

  it("shows an actionable error and retries bootstrap", async () => {
    mocks.fetchBootstrap
      .mockRejectedValueOnce(new Error("Local data could not be opened."))
      .mockResolvedValueOnce(READY_PAYLOAD);

    render(<App />);

    expect(
      await screen.findByRole("heading", {
        name: "Ruang kerja lokal belum siap",
      }),
    ).toBeInTheDocument();
    expect(
      screen.getByText("Local data could not be opened."),
    ).toBeInTheDocument();

    fireEvent.click(screen.getByRole("button", { name: "Coba lagi" }));

    expect(
      await screen.findByRole("heading", {
        name: "Kondisi laptop saat ini",
      }),
    ).toBeInTheDocument();
    expect(mocks.fetchBootstrap).toHaveBeenCalledTimes(2);
  });

  it("rejects an unknown persisted theme instead of inventing a fallback", async () => {
    mocks.fetchBootstrap.mockResolvedValue({
      ...READY_PAYLOAD,
      activeTheme: {
        id: "bogus:theme",
        name: "Bogus",
        colorTheme: "dark",
        surfaceStyle: "glass",
      } as unknown as BootstrapPayload["activeTheme"],
    });

    render(<App />);

    await waitFor(() => {
      expect(
        screen.getByRole("heading", { name: "Data tema tidak valid" }),
      ).toBeInTheDocument();
    });
    expect(
      screen.getByText(/tidak cocok dengan tema bawaan/i),
    ).toBeInTheDocument();
  });
});
