import { act, fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { LocaleProvider } from "../i18n/LocaleProvider";
import {
  ALERT_HEALTH,
  DEFAULT_SETTINGS,
  DEFAULT_WELLBEING,
  EMPTY_TELEMETRY,
  INSUFFICIENT_HEALTH,
  READY_PAYLOAD,
  SAMPLE_HEALTH,
  SAMPLE_TELEMETRY,
  UNAVAILABLE_HEALTH,
} from "../test/fixtures";
import type {
  BootstrapPayload,
  HealthEvaluationDto,
  SettingsDto,
  TelemetryUpdateDto,
  WellbeingStateDto,
} from "../lib/ipc/types";
import { ThemeProvider } from "../theme/ThemeProvider";
import { themeFromId } from "../theme/themes";
import { DashboardApp } from "./DashboardApp";

const mocks = vi.hoisted(() => ({
  fetchTelemetry: vi.fn(),
  updateSetting: vi.fn(),
  setTheme: vi.fn(),
  setThemeSelection: vi.fn(),
  windowCommand: vi.fn(),
  widgetSetGeometry: vi.fn(),
  testNotification: vi.fn(),
  petResetPosition: vi.fn(),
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
}));

vi.mock("../lib/ipc/commands", () => ({
  isTauriRuntime: () => true,
  fetchTelemetry: mocks.fetchTelemetry,
  updateSetting: mocks.updateSetting,
  setTheme: mocks.setTheme,
  setThemeSelection: mocks.setThemeSelection,
  windowCommand: mocks.windowCommand,
  widgetSetGeometry: mocks.widgetSetGeometry,
  testNotification: mocks.testNotification,
  petResetPosition: mocks.petResetPosition,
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
}));

vi.mock("../lib/ipc/events", () => ({
  listenSettingsChanged: mocks.listenSettingsChanged,
  listenThemeSelectionChanged: mocks.listenThemeSelectionChanged,
  listenTelemetryUpdate: mocks.listenTelemetryUpdate,
  listenWindowState: mocks.listenWindowState,
  listenNavigate: mocks.listenNavigate,
  listenWellbeingUpdate: mocks.listenWellbeingUpdate,
  listenAppToast: mocks.listenAppToast,
  listenHealthUpdate: mocks.listenHealthUpdate,
}));

function renderDashboard(payload: BootstrapPayload = READY_PAYLOAD) {
  return render(
    <LocaleProvider initialLanguage={payload.settings.language}>
      <ThemeProvider
        initialTheme={themeFromId(payload.activeTheme.id)!}
        initialFollowSystem={payload.themeFollowsSystem}
      >
        <DashboardApp payload={payload} />
      </ThemeProvider>
    </LocaleProvider>,
  );
}

describe("DashboardApp", () => {
  beforeEach(() => {
    window.history.replaceState({}, "", "/");
    for (const mock of Object.values(mocks)) mock.mockReset();
    for (const mock of [
      mocks.listenSettingsChanged,
      mocks.listenThemeSelectionChanged,
      mocks.listenTelemetryUpdate,
      mocks.listenWindowState,
      mocks.listenNavigate,
      mocks.listenWellbeingUpdate,
      mocks.listenAppToast,
      mocks.listenHealthUpdate,
    ]) {
      mock.mockResolvedValue(() => {});
    }
    mocks.fetchTelemetry.mockResolvedValue(SAMPLE_TELEMETRY);
    mocks.fetchHealthEvaluation.mockResolvedValue(SAMPLE_HEALTH);
    mocks.listBackups.mockResolvedValue([]);
    mocks.widgetSetGeometry.mockResolvedValue({
      widthLogical: 475,
      opacity: 0.94,
      alwaysOnTop: false,
    });
    mocks.fetchWellbeingState.mockResolvedValue(DEFAULT_WELLBEING);
    mocks.startBreak.mockResolvedValue({
      sessionId: 1,
      startedAt: 1766230000,
      plannedSeconds: 300,
      source: "manual",
    });
    mocks.snoozeBreak.mockResolvedValue(DEFAULT_WELLBEING);
    mocks.dismissBreak.mockResolvedValue(DEFAULT_WELLBEING);
    mocks.deleteWellbeingHistory.mockResolvedValue({
      ...DEFAULT_WELLBEING,
      notifications: [],
    });
    mocks.focusStart.mockResolvedValue({
      ...DEFAULT_WELLBEING,
      focus: { active: true, startedAt: 1766230000, activeSeconds: 0 },
    });
    mocks.focusStop.mockResolvedValue(DEFAULT_WELLBEING);
  });

  it("renders real readings and distinguishes pending from unavailable", () => {
    mocks.fetchTelemetry.mockResolvedValue(EMPTY_TELEMETRY);
    renderDashboard({
      ...READY_PAYLOAD,
      initialTelemetry: EMPTY_TELEMETRY,
    });

    expect(
      screen.getByRole("heading", { name: "Kondisi laptop saat ini" }),
    ).toBeInTheDocument();
    const cpu = document.querySelector('[data-metric="cpu"]')!;
    expect(cpu.getAttribute("data-status")).toBe("pending");
    expect(cpu).toHaveTextContent("Menunggu");
    expect(cpu).not.toHaveTextContent("N/A");
  });

  it("switches language live between Indonesian and English from the header", async () => {
    let settingsListener: ((next: SettingsDto) => void) | undefined;
    mocks.listenSettingsChanged.mockImplementation(
      (handler: (next: SettingsDto) => void) => {
        settingsListener = handler;
        return Promise.resolve(() => {});
      },
    );
    mocks.updateSetting.mockImplementation(
      async (key: string, value: unknown) => {
        const next: SettingsDto = {
          ...DEFAULT_SETTINGS,
          ...(key === "language"
            ? { language: value as SettingsDto["language"] }
            : {}),
        };
        settingsListener?.(next);
        return next;
      },
    );

    renderDashboard();
    expect(
      screen.getByRole("heading", { name: "Kondisi laptop saat ini" }),
    ).toBeInTheDocument();

    const langGroup = screen.getByRole("group", { name: "Bahasa" });
    fireEvent.click(within(langGroup).getByRole("button", { name: "en" }));

    await waitFor(() => {
      expect(mocks.updateSetting).toHaveBeenCalledWith("language", "en");
    });
    expect(
      await screen.findByRole("heading", { name: "Your laptop right now" }),
    ).toBeInTheDocument();
  });

  it("shows available values, N/A reasons, and series charts", () => {
    renderDashboard();

    const cpu = document.querySelector('[data-metric="cpu"]')!;
    expect(cpu.getAttribute("data-status")).toBe("available");
    expect(cpu).toHaveTextContent("37.5%");
    expect(
      within(cpu as HTMLElement).getByRole("img", {
        name: "CPU Grafik pemakaian",
      }),
    ).toBeInTheDocument();

    const battery = document.querySelector('[data-metric="battery"]')!;
    expect(battery.getAttribute("data-status")).toBe("unavailable");
    expect(battery).toHaveTextContent("N/A");
    expect(battery).toHaveTextContent("Tidak ada hardware");

    const network = document.querySelector('[data-metric="network"]')!;
    expect(network).toHaveTextContent("125.0 KB/s");
    expect(network).toHaveTextContent("23.4 KB/s");

    const processes = document.querySelector('[data-metric="processes"]')!;
    expect(processes).toHaveAttribute("data-status", "pending");
    expect(processes).toHaveTextContent("Menunggu");
  });

  it("renders real top processes as escaped text and N/A with a reason", () => {
    const withProcesses: TelemetryUpdateDto = {
      ...SAMPLE_TELEMETRY,
      snapshot: {
        ...SAMPLE_TELEMETRY.snapshot,
        processes: {
          status: "available",
          value: [
            {
              pid: 42,
              name: "<b>busy</b>",
              cpuPct: 12.5,
              memoryBytes: 3 * 1024 * 1024,
            },
            {
              pid: 7,
              name: "idle-worker",
              cpuPct: 0.5,
              memoryBytes: 512 * 1024,
            },
          ],
        },
      },
    };
    mocks.fetchTelemetry.mockResolvedValue(withProcesses);
    renderDashboard({ ...READY_PAYLOAD, initialTelemetry: withProcesses });

    const card = document.querySelector('[data-metric="processes"]')!;
    expect(card).toHaveAttribute("data-status", "available");
    expect(card).toHaveTextContent("<b>busy</b>");
    expect(card).toHaveTextContent("12.5%");
    expect(card).toHaveTextContent("3.0 MB");
    expect(card.querySelector("b")).toBeNull();

    const unavailable: TelemetryUpdateDto = {
      ...SAMPLE_TELEMETRY,
      snapshot: {
        ...SAMPLE_TELEMETRY.snapshot,
        processes: { status: "unavailable", value: "permission_denied" },
      },
    };
    mocks.fetchTelemetry.mockResolvedValue(unavailable);
    const view = renderDashboard({
      ...READY_PAYLOAD,
      initialTelemetry: unavailable,
    });
    const unavailableCard = view.container.querySelector(
      '[data-metric="processes"]',
    )!;
    expect(unavailableCard).toHaveAttribute("data-status", "unavailable");
    expect(unavailableCard).toHaveTextContent("N/A");
    expect(unavailableCard).toHaveTextContent("Izin ditolak");
  });

  it("opens directly on the view requested by a lazy tray open", () => {
    window.history.replaceState({}, "", "/?window=main&view=settings");
    renderDashboard();
    expect(
      screen.getByRole("region", { name: "Tampilan" }),
    ).toBeInTheDocument();
    expect(
      screen.queryByRole("heading", { name: "Kondisi laptop saat ini" }),
    ).not.toBeInTheDocument();
  });

  it("surfaces window command failures and applies minimize_to_widget", async () => {
    mocks.windowCommand.mockResolvedValueOnce(undefined);
    renderDashboard();
    fireEvent.click(screen.getByRole("button", { name: "Kecilkan ke widget" }));
    await waitFor(() => {
      expect(mocks.windowCommand).toHaveBeenCalledWith("minimize_to_widget");
    });

    mocks.windowCommand.mockRejectedValueOnce({
      code: "Internal",
      message: "The window operation could not be completed.",
    });
    fireEvent.click(screen.getByRole("button", { name: "Mode Santai" }));
    expect(await screen.findByRole("alert")).toHaveTextContent(
      "The window operation could not be completed.",
    );
  });

  it("offers Quit from Settings when the tray is unavailable", async () => {
    renderDashboard();
    fireEvent.click(screen.getAllByRole("button", { name: "Pengaturan" })[0]);
    fireEvent.click(screen.getByRole("button", { name: "Keluar blay.me" }));
    await waitFor(() => {
      expect(mocks.windowCommand).toHaveBeenCalledWith("quit");
    });
  });

  it("switches live to any of the twelve built-in themes", async () => {
    mocks.setThemeSelection.mockImplementation(
      async (themeId: string) => ({
        themeId,
        name: "Selected",
        colorTheme: themeId.split(":")[0],
        surfaceStyle: themeId.split(":")[1],
        followsSystem: false,
      }),
    );

    renderDashboard();
    fireEvent.click(screen.getAllByRole("button", { name: "Pengaturan" })[0]);

    const appearance = screen.getByRole("region", { name: "Tampilan" });
    const presets = within(appearance).getByRole("group", { name: "Tampilan" });
    const all = within(appearance).getByRole("group", {
      name: "Semua 12 tema · warna × gaya",
    });
    expect(within(presets).getAllByRole("button")).toHaveLength(6);
    expect(within(all).getAllByRole("button")).toHaveLength(12);

    fireEvent.click(within(all).getByRole("button", { name: /Neon Clay/i }));

    await waitFor(() => {
      expect(document.documentElement.dataset.color).toBe("neon");
      expect(document.documentElement.dataset.surface).toBe("clay");
    });
    expect(mocks.setThemeSelection).toHaveBeenCalledWith("neon:clay", false);
  });

  it("persists display mode and validates polling values through update_setting", async () => {
    mocks.updateSetting.mockImplementation(
      async (key: string, value: unknown) => {
        const next: SettingsDto = structuredClone(DEFAULT_SETTINGS);
        if (key === "displayMode") next.displayMode = value as SettingsDto["displayMode"];
        if (key === "monitorCpuRamSec") {
          next.polling.cpuRamSec = value as number;
        }
        return next;
      },
    );

    renderDashboard();
    fireEvent.click(screen.getAllByRole("button", { name: "Pengaturan" })[0]);

    fireEvent.click(screen.getByRole("radio", { name: /Auto-sembunyi/i }));
    await waitFor(() => {
      expect(mocks.updateSetting).toHaveBeenCalledWith("displayMode", "auto_hide");
    });

    const cpuInterval = screen.getByLabelText("CPU dan memori");
    fireEvent.change(cpuInterval, { target: { value: "15" } });
    fireEvent.blur(cpuInterval);
    await waitFor(() => {
      expect(mocks.updateSetting).toHaveBeenCalledWith("monitorCpuRamSec", 15);
    });
  });

  it("applies widget geometry through widget_set_geometry", async () => {
    renderDashboard();
    fireEvent.click(screen.getAllByRole("button", { name: "Pengaturan" })[0]);

    const opacity = screen.getByRole("slider", { name: "Transparansi widget" });
    fireEvent.change(opacity, { target: { value: "80" } });
    await waitFor(() => {
      expect(mocks.widgetSetGeometry).toHaveBeenCalledWith({ opacity: 0.8 });
    });
  });

  it("sends a local test notification and reports success", async () => {
    mocks.testNotification.mockResolvedValue(undefined);
    renderDashboard();
    fireEvent.click(screen.getAllByRole("button", { name: "Pengaturan" })[0]);

    fireEvent.click(screen.getByRole("button", { name: "Kirim tes notifikasi" }));

    await waitFor(() => {
      expect(mocks.testNotification).toHaveBeenCalledWith(
        "Tes dari blay.me",
        "Mantap, notifikasi lokal berjalan normal di laptop ini.",
      );
    });
    expect(await screen.findByText("Notifikasi tes terkirim.")).toBeInTheDocument();
  });

  it("lists capabilities and session notes honestly", () => {
    renderDashboard();
    fireEvent.click(screen.getAllByRole("button", { name: "Pengaturan" })[0]);

    expect(screen.getByText("Kemampuan perangkat ini")).toBeInTheDocument();
    expect(screen.getByText("Sensor suhu")).toBeInTheDocument();
    expect(screen.getAllByText(/N\/A · Izin ditolak/).length).toBeGreaterThan(0);
    expect(screen.getByText("Linux session detected.")).toBeInTheDocument();
    expect(screen.getByText(/Pengaturan posisi jendela: didukung/)).toBeInTheDocument();
  });

  it("renders the wellbeing dashboard with screen time, charts, and history", () => {
    renderDashboard();
    fireEvent.click(screen.getAllByRole("button", { name: "Keseimbangan" })[0]);

    expect(
      screen.getByRole("heading", { name: "Ritme kerjamu hari ini" }),
    ).toBeInTheDocument();
    expect(
      screen.getByRole("heading", { name: "Waktu layar hari ini" }),
    ).toBeInTheDocument();
    expect(document.querySelector('[data-wellbeing-state="active"]')).not.toBeNull();
    expect(
      screen.getByRole("img", { name: "Grafik aktivitas per jam hari ini" }),
    ).toBeInTheDocument();
    expect(
      screen.getByRole("img", { name: "7 hari terakhir" }),
    ).toBeInTheDocument();
    expect(screen.getByText("Ditunda")).toBeInTheDocument();
    expect(screen.getByText("Ditampilkan")).toBeInTheDocument();
  });

  it("saves the daily active target from the wellbeing tab", async () => {
    mocks.updateSetting.mockImplementation(async (key: string, value: unknown) => {
      const next: SettingsDto = structuredClone(DEFAULT_SETTINGS);
      if (key === "wellbeingDailyTargetMin") {
        next.wellbeing.dailyTargetMin = value as number;
      }
      return next;
    });
    renderDashboard();
    fireEvent.click(screen.getAllByRole("button", { name: "Keseimbangan" })[0]);

    const target = screen.getByLabelText("Target aktif harian");
    fireEvent.change(target, { target: { value: "600" } });
    fireEvent.blur(target);

    await waitFor(() => {
      expect(mocks.updateSetting).toHaveBeenCalledWith(
        "wellbeingDailyTargetMin",
        600,
      );
    });
  });

  it("starts and stops focus sessions", async () => {
    renderDashboard();
    fireEvent.click(screen.getAllByRole("button", { name: "Keseimbangan" })[0]);

    fireEvent.click(screen.getByRole("button", { name: "Mulai fokus" }));
    await waitFor(() => expect(mocks.focusStart).toHaveBeenCalledTimes(1));
    const stop = await screen.findByRole("button", { name: "Selesai fokus" });
    fireEvent.click(stop);
    await waitFor(() => expect(mocks.focusStop).toHaveBeenCalledTimes(1));
  });

  it("starts a break and refreshes persisted wellbeing state", async () => {
    renderDashboard();
    fireEvent.click(screen.getAllByRole("button", { name: "Keseimbangan" })[0]);

    fireEvent.click(screen.getAllByRole("button", { name: "Mulai rehat" })[0]);
    await waitFor(() => expect(mocks.startBreak).toHaveBeenCalledTimes(1));
    await waitFor(() => expect(mocks.fetchWellbeingState).toHaveBeenCalledTimes(1));
  });

  it("handles a pending break reminder with snooze and dismiss", async () => {
    const pending: WellbeingStateDto = {
      ...DEFAULT_WELLBEING,
      breakSchedule: {
        ...DEFAULT_WELLBEING.breakSchedule,
        activeSinceResetSecs: 3000,
        reminderPending: true,
      },
    };
    mocks.snoozeBreak.mockResolvedValue(pending);
    mocks.dismissBreak.mockResolvedValue(pending);
    renderDashboard({ ...READY_PAYLOAD, initialWellbeing: pending });
    fireEvent.click(screen.getAllByRole("button", { name: "Keseimbangan" })[0]);

    expect(screen.getByText("Waktunya rehat")).toBeInTheDocument();
    fireEvent.click(screen.getByRole("button", { name: /Tunda bentar/ }));
    await waitFor(() => expect(mocks.snoozeBreak).toHaveBeenCalledTimes(1));

    fireEvent.click(screen.getByRole("button", { name: "Lewati" }));
    await waitFor(() => expect(mocks.dismissBreak).toHaveBeenCalledTimes(1));
  });

  it("deletes wellbeing history only after confirmation", async () => {
    renderDashboard();
    fireEvent.click(screen.getAllByRole("button", { name: "Keseimbangan" })[0]);

    fireEvent.click(
      screen.getByRole("button", { name: "Hapus riwayat layar" }),
    );
    expect(mocks.deleteWellbeingHistory).not.toHaveBeenCalled();
    fireEvent.click(screen.getByRole("button", { name: "Ya, hapus riwayat" }));

    await waitFor(() =>
      expect(mocks.deleteWellbeingHistory).toHaveBeenCalledTimes(1),
    );
    expect(
      await screen.findByText(/Belum ada riwayat pengingat/),
    ).toBeInTheDocument();
  });

  it("edits wellbeing settings through update_setting", async () => {
    mocks.updateSetting.mockImplementation(async (key: string, value: unknown) => {
      const next: SettingsDto = structuredClone(DEFAULT_SETTINGS);
      if (key === "trackingActivityEnabled") {
        next.wellbeing.trackingEnabled = value as boolean;
      }
      if (key === "wellbeingBreakNotifications") {
        next.wellbeing.breakNotificationsEnabled = value as boolean;
      }
      if (key === "wellbeingIdleThresholdSec") {
        next.wellbeing.idleThresholdSec = value as number;
      }
      if (key === "relaxVolume") {
        next.wellbeing.relaxVolume = value as number;
      }
      return next;
    });
    renderDashboard();
    fireEvent.click(screen.getAllByRole("button", { name: "Pengaturan" })[0]);

    const region = screen.getByRole("region", { name: "Istirahat & fokus" });
    fireEvent.click(
      within(region).getByRole("switch", { name: "Catat waktu layar" }),
    );
    await waitFor(() =>
      expect(mocks.updateSetting).toHaveBeenCalledWith(
        "trackingActivityEnabled",
        false,
      ),
    );

    const idle = within(region).getByLabelText("Batas dianggap diam");
    fireEvent.change(idle, { target: { value: "90" } });
    fireEvent.blur(idle);
    await waitFor(() =>
      expect(mocks.updateSetting).toHaveBeenCalledWith(
        "wellbeingIdleThresholdSec",
        90,
      ),
    );

    fireEvent.click(
      within(region).getByRole("switch", { name: "Pengingat istirahat" }),
    );
    await waitFor(() => {
      const calls = mocks.updateSetting.mock.calls;
      expect(calls).toContainEqual(["wellbeingBreakNotifications", false]);
    });

    const volume = within(region).getByRole("slider", {
      name: "Volume suara Mode Santai",
    });
    fireEvent.change(volume, { target: { value: "80" } });
    await waitFor(() =>
      expect(mocks.updateSetting).toHaveBeenCalledWith("relaxVolume", 0.8),
    );
  });

  it("edits desktop pet settings and resets mascot position", async () => {
    mocks.petResetPosition.mockResolvedValue({
      x: 1760,
      y: 920,
      width: 128,
      height: 128,
      scaleFactor: 1,
      monitorName: "eDP-1",
      monitors: [],
      positioningSupported: true,
      cursorTrackingSupported: true,
    });
    mocks.updateSetting.mockImplementation(async (key: string, value: unknown) => {
      const next: SettingsDto = structuredClone(DEFAULT_SETTINGS);
      if (key === "desktopPetEnabled") {
        next.desktopPet.enabled = Boolean(value);
      }
      if (key === "petRoamingSpeed") {
        next.desktopPet.roamingSpeed = Number(value);
      }
      if (key === "petQuietHoursStartMin") {
        next.desktopPet.quietHoursStartMin = Number(value);
      }
      return next;
    });
    renderDashboard();
    fireEvent.click(screen.getAllByRole("button", { name: "Pengaturan" })[0]);

    const region = screen.getByRole("region", { name: "Maskot desktop" });
    fireEvent.click(
      within(region).getByRole("switch", { name: "Aktifkan maskot desktop" }),
    );
    await waitFor(() =>
      expect(mocks.updateSetting).toHaveBeenCalledWith(
        "desktopPetEnabled",
        false,
      ),
    );

    const speed = within(region).getByRole("slider", {
      name: "Kecepatan jalan-jalan",
    });
    fireEvent.change(speed, { target: { value: "1.5" } });
    await waitFor(() =>
      expect(mocks.updateSetting).toHaveBeenCalledWith("petRoamingSpeed", 1.5),
    );

    const start = within(region).getByLabelText("Mulai");
    fireEvent.change(start, { target: { value: "23:00" } });
    await waitFor(() =>
      expect(mocks.updateSetting).toHaveBeenCalledWith(
        "petQuietHoursStartMin",
        1380,
      ),
    );

    fireEvent.click(
      within(region).getByRole("button", { name: "Reset posisi maskot" }),
    );
    await waitFor(() => expect(mocks.petResetPosition).toHaveBeenCalled());
    expect(
      await within(region).findByText("Posisi maskot dikembalikan."),
    ).toBeInTheDocument();
  });

  it("renders health score, per-dimension breakdown, coverage, and disclaimer", async () => {
    renderDashboard();

    expect(
      await screen.findByRole("img", { name: "Kesehatan perangkat 88 / 100" }),
    ).toBeInTheDocument();
    expect(
      screen.getByText("Sekadar gambaran — bukan alat diagnosis teknisi"),
    ).toBeInTheDocument();
    expect(screen.getByText(/Cakupan sensor 100% · aturan v1/)).toBeInTheDocument();

    const breakdown = screen.getByRole("list", {
      name: "Rincian skor kesehatan",
    });
    expect(within(breakdown).getAllByRole("listitem")).toHaveLength(6);
    const cpu = breakdown.querySelector('[data-dimension="cpu"]')!;
    expect(cpu).toHaveTextContent("CPU");
    expect(cpu).toHaveTextContent("Sehat");
    expect(cpu).toHaveTextContent("35.2%");
    expect(cpu).toHaveTextContent("Nilai 88.0");
    expect(cpu).toHaveTextContent("Bobot 20 dari 20");
    expect(cpu).toHaveTextContent("Kontribusi 17.6");
    expect(cpu).toHaveTextContent("5-minute CPU average 35.2%");
    const thermal = breakdown.querySelector('[data-dimension="thermal"]')!;
    expect(thermal).toHaveTextContent("58.0 °C");
  });

  it("renders recommendation cards as escaped text with no automatic actions", async () => {
    mocks.fetchHealthEvaluation.mockResolvedValue(ALERT_HEALTH);
    renderDashboard();

    expect(
      await screen.findByRole("img", { name: "Kesehatan perangkat 49 / 100" }),
    ).toBeInTheDocument();
    expect(
      screen.getByText(/Ada indikator yang perlu perhatian serius/),
    ).toBeInTheDocument();
    expect(document.querySelectorAll("[data-recommendation]")).toHaveLength(5);

    const card = document.querySelector(
      '[data-recommendation="ram_dominant_process"]',
    )!;
    expect(card).toHaveTextContent("RAM mulai sesak napas");
    expect(card).toHaveTextContent(
      'Process "<img src=x onerror=alert(1)>" uses 42.0% of used memory',
    );
    expect(card.querySelector("img")).toBeNull();
    expect(within(card as HTMLElement).queryAllByRole("button")).toHaveLength(0);
    expect(
      screen.getByText(/Tidak ada aplikasi atau pengaturan yang ditutup otomatis/),
    ).toBeInTheDocument();
    expect(screen.queryByText(/Hapus riwayat/)).toBeNull();
  });

  it("withholds the score for insufficient coverage and all-unavailable sensors", async () => {
    mocks.fetchHealthEvaluation.mockResolvedValue(INSUFFICIENT_HEALTH);
    const first = renderDashboard();

    expect(
      await screen.findByText(/Baru 45% indikator yang terbaca/),
    ).toBeInTheDocument();
    const insufficient = document.querySelector(
      '[data-health-status="insufficient"]',
    )!;
    expect(insufficient).toHaveTextContent("Data belum cukup");
    expect(
      screen.queryByRole("img", { name: /Kesehatan perangkat/ }),
    ).toBeNull();
    const ram = insufficient.querySelector('[data-dimension="ram"]')!;
    expect(ram).toHaveTextContent("Tidak terbaca");
    expect(ram).toHaveTextContent("N/A");
    expect(ram).toHaveTextContent("Tidak tersedia: Izin ditolak");
    expect(
      screen.getByText("Sekadar gambaran — bukan alat diagnosis teknisi"),
    ).toBeInTheDocument();
    first.unmount();

    mocks.fetchHealthEvaluation.mockResolvedValue(UNAVAILABLE_HEALTH);
    renderDashboard();
    expect(
      await screen.findByText(/Belum ada sensor yang terbaca/),
    ).toBeInTheDocument();
    const unavailable = document.querySelector(
      '[data-health-status="unavailable"]',
    )!;
    expect(unavailable).toHaveTextContent("Tidak terbaca");
    expect(
      screen.queryByRole("img", { name: /Kesehatan perangkat/ }),
    ).toBeNull();
    const firstDimension = unavailable.querySelector(
      '[data-dimension="cpu"]',
    )!;
    expect(firstDimension).toHaveTextContent("N/A");
    expect(firstDimension).toHaveTextContent("Tidak tersedia: Tidak ada hardware");
  });

  it("shows a loading state and retries a failed health evaluation", async () => {
    mocks.fetchHealthEvaluation.mockReturnValueOnce(new Promise(() => {}));
    const first = renderDashboard();

    expect(
      await screen.findByText(/Menilai kondisi sensor/),
    ).toBeInTheDocument();
    expect(
      document.querySelector('[data-health-status="loading"]'),
    ).not.toBeNull();
    first.unmount();

    mocks.fetchHealthEvaluation
      .mockRejectedValueOnce(new Error("Engine offline"))
      .mockResolvedValueOnce(SAMPLE_HEALTH);
    renderDashboard();

    expect(await screen.findByRole("alert")).toHaveTextContent("Engine offline");
    fireEvent.click(screen.getByRole("button", { name: "Coba cek lagi" }));
    expect(
      await screen.findByRole("img", { name: "Kesehatan perangkat 88 / 100" }),
    ).toBeInTheDocument();
  });

  it("applies newer health:update broadcasts and ignores stale ones", async () => {
    let handler: ((health: HealthEvaluationDto) => void) | undefined;
    mocks.listenHealthUpdate.mockImplementation(
      (next: (health: HealthEvaluationDto) => void) => {
        handler = next;
        return Promise.resolve(() => {});
      },
    );
    renderDashboard();

    expect(
      await screen.findByRole("img", { name: "Kesehatan perangkat 88 / 100" }),
    ).toBeInTheDocument();
    await waitFor(() => expect(handler).toBeDefined());
    act(() => handler?.(ALERT_HEALTH));
    expect(
      await screen.findByRole("img", { name: "Kesehatan perangkat 49 / 100" }),
    ).toBeInTheDocument();
    act(() => handler?.(SAMPLE_HEALTH));
    expect(
      screen.getByRole("img", { name: "Kesehatan perangkat 49 / 100" }),
    ).toBeInTheDocument();
  });

  it("shows wellbeing-only insight cards on the Wellbeing tab", async () => {
    mocks.fetchHealthEvaluation.mockResolvedValue(ALERT_HEALTH);
    renderDashboard();

    await screen.findByRole("img", { name: "Kesehatan perangkat 49 / 100" });
    fireEvent.click(screen.getAllByRole("button", { name: "Keseimbangan" })[0]);

    const insight = screen.getByRole("region", { name: "Catatan keseimbangan" });
    expect(within(insight).getByText("Mata butuh istirahat")).toBeInTheDocument();
    expect(
      within(insight).getByText(/Buka Mode Santai bentar/),
    ).toBeInTheDocument();
    expect(
      within(insight).queryByText("Penyimpanan hampir luber"),
    ).toBeNull();
  });

  it("exposes notification and activity retention settings", () => {
    renderDashboard();
    fireEvent.click(screen.getAllByRole("button", { name: "Pengaturan" })[0]);

    expect(screen.getByLabelText("Riwayat notifikasi")).toHaveValue(90);
    expect(screen.getByLabelText("Sesi aktivitas")).toHaveValue(365);
  });

  it("deletes each history scope only after inline confirmation", async () => {
    mocks.deleteMetricsHistory.mockResolvedValue({
      snapshots: 3,
      hourly: 2,
      daily: 0,
      activitySessions: 0,
      breakSessions: 0,
      focusSessions: 0,
      notifications: 0,
    });
    mocks.deleteNotificationHistory.mockResolvedValue({
      snapshots: 0,
      hourly: 0,
      daily: 0,
      activitySessions: 0,
      breakSessions: 0,
      focusSessions: 0,
      notifications: 4,
    });
    mocks.deleteAllHistory.mockResolvedValue({
      snapshots: 1,
      hourly: 1,
      daily: 1,
      activitySessions: 2,
      breakSessions: 3,
      focusSessions: 4,
      notifications: 5,
    });
    renderDashboard();
    fireEvent.click(screen.getAllByRole("button", { name: "Pengaturan" })[0]);
    const dataControls = await screen.findByTestId("data-controls");

    fireEvent.click(
      within(dataControls).getByRole("button", { name: "Hapus riwayat performa" }),
    );
    expect(mocks.deleteMetricsHistory).not.toHaveBeenCalled();
    fireEvent.click(
      within(dataControls).getByRole("button", {
        name: "Konfirmasi hapus performa",
      }),
    );
    await waitFor(() =>
      expect(mocks.deleteMetricsHistory).toHaveBeenCalledTimes(1),
    );
    expect(
      await within(dataControls).findByText(/Riwayat performa: 5 \(3 \/ 2\)/),
    ).toBeInTheDocument();

    fireEvent.click(
      within(dataControls).getByRole("button", {
        name: "Hapus riwayat notifikasi",
      }),
    );
    expect(mocks.deleteNotificationHistory).not.toHaveBeenCalled();
    fireEvent.click(
      within(dataControls).getByRole("button", {
        name: "Konfirmasi hapus notifikasi",
      }),
    );
    await waitFor(() =>
      expect(mocks.deleteNotificationHistory).toHaveBeenCalledTimes(1),
    );
    expect(
      await within(dataControls).findByText(/Riwayat notifikasi: 4/),
    ).toBeInTheDocument();

    fireEvent.click(
      within(dataControls).getByRole("button", { name: "Hapus semua riwayat" }),
    );
    expect(mocks.deleteAllHistory).not.toHaveBeenCalled();
    fireEvent.click(
      within(dataControls).getByRole("button", { name: "Konfirmasi hapus semua" }),
    );
    await waitFor(() => expect(mocks.deleteAllHistory).toHaveBeenCalledTimes(1));
    expect(
      await within(dataControls).findByText(/Semua riwayat lokal: 17/),
    ).toBeInTheDocument();
  });

  it("creates, lists, and restores a backup after confirmation", async () => {
    const existing = {
      fileName: "blay-backup-1700000000.db",
      createdAt: 1_700_000_000,
      sizeBytes: 20_480,
    };
    const created = {
      fileName: "blay-backup-1700000500.db",
      createdAt: 1_700_000_500,
      sizeBytes: 24_576,
    };
    mocks.listBackups
      .mockResolvedValueOnce([])
      .mockResolvedValueOnce([created, existing]);
    mocks.createBackup.mockResolvedValue(created);
    mocks.restoreBackup.mockResolvedValue({
      settings: { ...DEFAULT_SETTINGS, notificationsEnabled: false },
      theme: {
        themeId: "dark:glass",
        name: "Dark Glass",
        colorTheme: "dark",
        surfaceStyle: "glass",
        followsSystem: false,
      },
    });
    renderDashboard();
    fireEvent.click(screen.getAllByRole("button", { name: "Pengaturan" })[0]);
    const dataControls = await screen.findByTestId("data-controls");

    expect(
      await within(dataControls).findByText(/Belum ada backup lokal/),
    ).toBeInTheDocument();
    fireEvent.click(
      within(dataControls).getByRole("button", { name: "Buat backup sekarang" }),
    );
    await waitFor(() => expect(mocks.createBackup).toHaveBeenCalledTimes(1));
    expect(
      await within(dataControls).findByText(
        "Backup dibuat: blay-backup-1700000500.db",
      ),
    ).toBeInTheDocument();

    const restoreButton = await within(dataControls).findByRole("button", {
      name: `Pulihkan ${created.fileName}`,
    });
    fireEvent.click(restoreButton);
    expect(mocks.restoreBackup).not.toHaveBeenCalled();
    expect(
      within(dataControls).getByText(/ganti data lokal saat ini/),
    ).toBeInTheDocument();
    fireEvent.click(
      within(dataControls).getByRole("button", { name: "Ya, pulihkan backup ini" }),
    );
    await waitFor(() =>
      expect(mocks.restoreBackup).toHaveBeenCalledWith(created.fileName),
    );
    expect(
      await within(dataControls).findByText(
        /blay-backup-1700000500\.db berhasil dipulihkan/,
      ),
    ).toBeInTheDocument();
    await waitFor(() =>
      expect(
        screen.getByRole("switch", { name: "Notifikasi desktop" }),
      ).toHaveAttribute("aria-checked", "false"),
    );
  });

  it("shows recovery and degraded storage notices honestly and lets the user dismiss them", () => {
    const recovered = renderDashboard({
      ...READY_PAYLOAD,
      storageStatus: {
        status: "recovered_from_corruption",
        detail: "blay.db.corrupt-1767225600",
      },
    });
    let notice = document.querySelector('[data-storage-status]');
    expect(notice).toHaveTextContent(/diamankan sebagai blay\.db\.corrupt-1767225600/);
    expect(notice).toHaveTextContent(/Database baru yang bersih sudah dibuat/);
    fireEvent.click(screen.getByRole("button", { name: "Tutup info penyimpanan" }));
    expect(document.querySelector('[data-storage-status]')).toBeNull();
    recovered.unmount();

    const degraded = renderDashboard({
      ...READY_PAYLOAD,
      storageStatus: {
        status: "degraded_in_memory",
        detail: "disk full or read-only",
      },
    });
    notice = document.querySelector('[data-storage-status]');
    expect(notice).toHaveTextContent(/memori saja/);
    expect(notice).toHaveTextContent(/disk full or read-only/);
    degraded.unmount();

    renderDashboard();
    expect(document.querySelector('[data-storage-status]')).toBeNull();
  });

  it("surfaces data-control errors and lets the user retry the backup list", async () => {
    mocks.listBackups
      .mockRejectedValueOnce(new Error("Backup folder unavailable"))
      .mockResolvedValueOnce([
        {
          fileName: "blay-backup-1700000000.db",
          createdAt: 1_700_000_000,
          sizeBytes: 20_480,
        },
      ]);
    mocks.deleteAllHistory.mockRejectedValueOnce({
      code: "Storage",
      message: "History could not be deleted.",
    });
    renderDashboard();
    fireEvent.click(screen.getAllByRole("button", { name: "Pengaturan" })[0]);
    const dataControls = await screen.findByTestId("data-controls");

    expect(await within(dataControls).findByRole("alert")).toHaveTextContent(
      "Backup folder unavailable",
    );
    fireEvent.click(
      within(dataControls).getByRole("button", { name: "Muat ulang daftar backup" }),
    );
    expect(
      await within(dataControls).findByText("blay-backup-1700000000.db"),
    ).toBeInTheDocument();

    fireEvent.click(
      within(dataControls).getByRole("button", { name: "Hapus semua riwayat" }),
    );
    fireEvent.click(
      within(dataControls).getByRole("button", { name: "Konfirmasi hapus semua" }),
    );
    expect(await within(dataControls).findByRole("alert")).toHaveTextContent(
      "History could not be deleted.",
    );
  });
});
