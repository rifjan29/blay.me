import { fireEvent, render, screen } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";
import {
  DEFAULT_COMPANION_CONFIG,
  type CompanionController,
} from "../../hooks/useCompanion";
import type { CompanionStateDto } from "../../lib/ipc/types";
import { CompanionPanel, type CompanionTabId } from "./CompanionPanel";

function makeController(
  overrides: Partial<CompanionStateDto> = {},
): CompanionController {
  const baseState: CompanionStateDto = {
    config: structuredClone(DEFAULT_COMPANION_CONFIG),
    pomodoro: {
      phase: "idle",
      workMin: 25,
      breakMin: 5,
      autoBreakReminder: true,
      startedAt: null,
      targetSeconds: 1500,
      elapsedSeconds: 0,
      remainingSeconds: 1500,
      completedCycles: 2,
    },
    weather: {
      locationName: "Jakarta, Indonesia",
      latitude: -6.2088,
      longitude: 106.8456,
      currentTempC: 30,
      feelsLikeC: 33,
      humidityPct: 72,
      windKmh: 14,
      weatherCode: 61,
      conditionKey: "rain",
      isDay: true,
      isRainingNow: true,
      rainApproaching: false,
      nextRainProbPct: 80,
      extremeAlert: null,
      hourly: [
        { time: "2026-12-22T14:00", tempC: 29, precipProbPct: 80, weatherCode: 61 },
      ],
      daily: [
        {
          date: "2026-12-22",
          tempMaxC: 31,
          tempMinC: 25,
          precipProbMaxPct: 80,
          weatherCode: 61,
        },
      ],
      fetchedAt: 1766230000,
      fromCache: true,
      source: "Open-Meteo",
    },
    weatherError: null,
    prayer: {
      enabled: false,
      dateGregorian: "2026-12-22",
      locationName: "Jakarta, Indonesia",
      timezoneOffsetMin: 420,
      hijri: {
        day: 12,
        month: 7,
        monthName: "Rajab",
        year: 1448,
        isRamadan: false,
        formatted: "12 Rajab 1448 H",
      },
      imsak: { id: "imsak", hhmm: "04:05", minutesFromMidnight: 245 },
      prayers: [
        { id: "fajr", hhmm: "04:15", minutesFromMidnight: 255 },
        { id: "dhuhr", hhmm: "11:52", minutesFromMidnight: 712 },
        { id: "asr", hhmm: "15:18", minutesFromMidnight: 918 },
        { id: "maghrib", hhmm: "18:06", minutesFromMidnight: 1086 },
        { id: "isha", hhmm: "19:21", minutesFromMidnight: 1161 },
      ],
      nextPrayer: {
        id: "dhuhr",
        hhmm: "11:52",
        remainingSeconds: 1800,
        isTomorrow: false,
      },
      isMondayOrThursday: false,
      sunnahFastingNote: false,
      upcomingAlert: null,
    },
    reminders: [
      {
        id: "builtin_water",
        kind: "water",
        title: "Minum air putih",
        enabled: true,
        scheduleType: "interval",
        intervalMin: 60,
        timeHhmm: null,
        daysMask: 127,
        soundEnabled: true,
        snoozedUntil: null,
        lastTriggeredAt: null,
      },
    ],
    developer: {
      enabled: true,
      docker: {
        available: true,
        error: null,
        runningCount: 1,
        containers: [
          {
            id: "a1b2c3d4e5f6",
            shortId: "a1b2c3d4e5f6",
            name: "postgres-dev",
            image: "postgres:16",
            state: "running",
            statusText: "Up 10 hours",
            uptimeHours: 10,
            cpuPct: 1.5,
            ramMb: 640,
            warningLongRunning: true,
            warningHighRam: true,
          },
        ],
        diskUsage: {
          imagesMb: 2048,
          containersMb: 128,
          volumesMb: 512,
          totalMb: 2688,
        },
      },
      workspaces: [
        {
          id: "ws-1",
          name: "blay.me",
          path: "/workspace/blay.me",
          exists: true,
          isGitRepo: true,
          branch: "develop",
          detachedHead: false,
          mergeOrRebase: false,
          lastActivityUnix: 1766230000,
        },
      ],
      devServers: [{ port: 5173, label: "Vite", listening: true }],
      recommendations: [],
      sampledAt: 1766230000,
    },
    blaySense: {
      mood: "rainy",
      suggestions: [
        {
          ruleId: "sense_weather_rain_now",
          dedupKey: "sense_weather_rain_now",
          kind: "weather",
          priority: "normal",
          mood: "rainy",
          titleId: "Hujan mulai turun di luar",
          bodyId: "Cocok buat ditemani kopi hangat!",
          titleEn: "It is raining outside",
          bodyEn: "Great weather for coffee.",
          targetTab: "weather",
          allowSound: false,
        },
      ],
    },
    notifications: [],
    ...overrides,
  };

  return {
    state: baseState,
    pomodoroRemainingSecs: 1500,
    busy: false,
    error: null,
    clearError: vi.fn(),
    setMode: vi.fn().mockResolvedValue(undefined),
    startPomodoro: vi.fn().mockResolvedValue(undefined),
    stopPomodoro: vi.fn().mockResolvedValue(undefined),
    saveConfig: vi.fn().mockResolvedValue(undefined),
    doRefreshWeather: vi.fn().mockResolvedValue(undefined),
    searchLocations: vi.fn().mockResolvedValue([]),
    detectLocation: vi.fn().mockResolvedValue(undefined),
    saveReminder: vi.fn().mockResolvedValue(undefined),
    removeReminder: vi.fn().mockResolvedValue(undefined),
    snoozeReminder: vi.fn().mockResolvedValue(undefined),
    dismissSense: vi.fn().mockResolvedValue(undefined),
    doRefreshDeveloper: vi.fn().mockResolvedValue(undefined),
    doStopContainer: vi.fn().mockResolvedValue(undefined),
    saveWorkspace: vi.fn().mockResolvedValue(undefined),
    removeWorkspace: vi.fn().mockResolvedValue(undefined),
  };
}

describe("CompanionPanel", () => {
  it("renders Blay Sense suggestions in Overview and hides Developer tab when module disabled", () => {
    const ctrl = makeController();
    render(
      <CompanionPanel
        companion={ctrl}
        language="id"
        activeTab="overview"
        onSelectTab={vi.fn()}
        onClose={vi.fn()}
        onOpenRelax={vi.fn()}
      />,
    );

    expect(screen.getByText("Hujan mulai turun di luar")).toBeInTheDocument();
    expect(screen.queryByRole("tab", { name: "Dev" })).toBeNull();
  });

  it("keeps Prayer module optional until enabled and Azan OFF by default", () => {
    const ctrl = makeController();
    render(
      <CompanionPanel
        companion={ctrl}
        language="id"
        activeTab="prayer"
        onSelectTab={vi.fn()}
        onClose={vi.fn()}
        onOpenRelax={vi.fn()}
      />,
    );

    const enableBtn = screen.getByRole("button", {
      name: "Aktifkan Jadwal Salat",
    });
    fireEvent.click(enableBtn);
    expect(ctrl.saveConfig).toHaveBeenCalledWith(
      expect.objectContaining({
        prayer: expect.objectContaining({
          enabled: true,
          azanSoundEnabled: false,
        }),
      }),
    );
  });

  it("requires explicit confirmation before stopping a Docker container", () => {
    const ctrl = makeController();
    ctrl.state!.config.modules.developer = true;
    ctrl.state!.config.developer.enabled = true;
    ctrl.state!.config.developer.dockerEnabled = true;

    render(
      <CompanionPanel
        companion={ctrl}
        language="id"
        activeTab={"developer" as CompanionTabId}
        onSelectTab={vi.fn()}
        onClose={vi.fn()}
        onOpenRelax={vi.fn()}
      />,
    );

    expect(screen.getByText("postgres-dev")).toBeInTheDocument();
    expect(screen.getByText("develop")).toBeInTheDocument();

    fireEvent.click(screen.getByRole("button", { name: "Stop" }));
    expect(ctrl.doStopContainer).not.toHaveBeenCalled();

    fireEvent.click(screen.getByRole("button", { name: "Ya, Stop" }));
    expect(ctrl.doStopContainer).toHaveBeenCalledWith("a1b2c3d4e5f6", true);
  });

  it("requires explicit user consent before auto-detecting weather location", () => {
    const ctrl = makeController();
    render(
      <CompanionPanel
        companion={ctrl}
        language="id"
        activeTab="weather"
        onSelectTab={vi.fn()}
        onClose={vi.fn()}
        onOpenRelax={vi.fn()}
      />,
    );

    fireEvent.click(screen.getByRole("button", { name: /Deteksi otomatis/i }));
    expect(ctrl.detectLocation).not.toHaveBeenCalled();

    fireEvent.click(screen.getByRole("button", { name: "Izinkan" }));
    expect(ctrl.detectLocation).toHaveBeenCalledWith(true);
  });
});
