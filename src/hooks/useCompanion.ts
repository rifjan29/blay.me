import { useCallback, useEffect, useState } from "react";
import {
  deleteDailyReminder,
  deleteDeveloperWorkspace,
  detectWeatherLocation,
  dismissBlaySense,
  fetchCompanionState,
  isTauriRuntime,
  pomodoroStart,
  pomodoroStop,
  refreshDeveloperSnapshot,
  refreshWeather,
  searchWeatherLocations,
  setActivityMode,
  snoozeDailyReminder,
  stopDockerContainer,
  updateCompanionConfig,
  upsertDailyReminder,
  upsertDeveloperWorkspace,
} from "../lib/ipc/commands";
import { errorMessage } from "../lib/ipc/errors";
import {
  listenCompanionAlert,
  listenCompanionUpdate,
} from "../lib/ipc/events";
import type {
  ActivityMode,
  CompanionAlertEvent,
  CompanionConfig,
  CompanionStateDto,
  DailyReminder,
  DeveloperWorkspace,
  LocationCandidate,
} from "../lib/ipc/types";

export const DEFAULT_COMPANION_CONFIG: CompanionConfig = {
  activityMode: "santai",
  pomodoro: {
    workMin: 25,
    breakMin: 5,
    autoBreakReminder: true,
  },
  modules: {
    life: true,
    prayer: true,
    weather: true,
    focus: true,
    developer: false,
  },
  notifications: {
    dndEnabled: false,
    quietHoursEnabled: false,
    quietStartHhmm: "22:30",
    quietEndHhmm: "06:30",
    cooldownMinutes: 15,
    soundEnabled: true,
    mascotFrequency: "balanced",
    allowImportantInFocus: true,
  },
  weather: {
    enabled: true,
    locationName: "Jakarta, Indonesia",
    latitude: -6.2088,
    longitude: 106.8456,
    autoLocationConsent: false,
    rainAlertsEnabled: true,
    extremeAlertsEnabled: true,
    refreshIntervalMin: 30,
  },
  prayer: {
    enabled: false,
    locationName: "Jakarta, Indonesia",
    latitude: -6.2088,
    longitude: 106.8456,
    timezoneOffsetMin: null,
    method: "kemenag",
    madhab: "shafi",
    offsets: { fajr: 0, dhuhr: 0, asr: 0, maghrib: 0, isha: 0 },
    imsakBeforeFajrMin: 10,
    reminderBeforeMin: 10,
    azanSoundEnabled: false,
    sahurReminderEnabled: true,
    iftarReminderEnabled: true,
    mondayThursdayFasting: false,
    hijriDayAdjustment: 0,
  },
  developer: {
    enabled: false,
    dockerEnabled: false,
    devPorts: [3000, 5173, 8000, 8080, 1420, 5432, 3306, 6379],
    longRunningHoursThreshold: 8,
    highRamMbThreshold: 512,
  },
};

export interface CompanionController {
  state: CompanionStateDto | null;
  pomodoroRemainingSecs: number;
  busy: boolean;
  error: string | null;
  clearError: () => void;
  setMode: (mode: ActivityMode) => Promise<void>;
  startPomodoro: (workMin?: number, breakMin?: number) => Promise<void>;
  stopPomodoro: () => Promise<void>;
  saveConfig: (next: CompanionConfig) => Promise<void>;
  doRefreshWeather: () => Promise<void>;
  searchLocations: (query: string) => Promise<LocationCandidate[]>;
  detectLocation: (consent: boolean) => Promise<void>;
  saveReminder: (reminder: DailyReminder) => Promise<void>;
  removeReminder: (id: string) => Promise<void>;
  snoozeReminder: (id: string, minutes: number) => Promise<void>;
  dismissSense: (ruleId: string) => Promise<void>;
  doRefreshDeveloper: () => Promise<void>;
  doStopContainer: (containerId: string, confirmed: boolean) => Promise<void>;
  saveWorkspace: (ws: DeveloperWorkspace) => Promise<void>;
  removeWorkspace: (id: string) => Promise<void>;
}

export function useCompanion(
  onAlert?: (alert: CompanionAlertEvent) => void,
): CompanionController {
  const [state, setState] = useState<CompanionStateDto | null>(null);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [tickNow, setTickNow] = useState(() => Math.floor(Date.now() / 1000));

  useEffect(() => {
    let active = true;
    let stopUpdate: (() => void) | undefined;
    let stopAlert: (() => void) | undefined;

    if (isTauriRuntime() && typeof fetchCompanionState === "function") {
      fetchCompanionState()
        .then((next) => {
          if (active) setState(next);
        })
        .catch(() => {
          /* Ignore in unit-test or non-companion harness environments. */
        });
    }

    if (typeof listenCompanionUpdate === "function") {
      listenCompanionUpdate((next) => {
        if (active) setState(next);
      })
        .then((stop) => {
          if (active) stopUpdate = stop;
          else stop();
        })
        .catch(() => {});
    }

    if (typeof listenCompanionAlert === "function") {
      listenCompanionAlert((alert) => {
        if (active) onAlert?.(alert);
      })
        .then((stop) => {
          if (active) stopAlert = stop;
          else stop();
        })
        .catch(() => {});
    }

    return () => {
      active = false;
      stopUpdate?.();
      stopAlert?.();
    };
  }, [onAlert]);

  // Run a 1-second local countdown timer ONLY while Pomodoro is actively running
  // so CPU usage stays zero while idle.
  const isPomodoroRunning =
    state !== null &&
    state.pomodoro.phase !== "idle" &&
    state.pomodoro.startedAt !== null;

  useEffect(() => {
    if (!isPomodoroRunning) return;
    setTickNow(Math.floor(Date.now() / 1000));
    const id = window.setInterval(() => {
      setTickNow(Math.floor(Date.now() / 1000));
    }, 1000);
    return () => window.clearInterval(id);
  }, [isPomodoroRunning]);

  const pomodoroRemainingSecs = (() => {
    if (!state) return 25 * 60;
    const p = state.pomodoro;
    if (p.phase === "idle" || p.startedAt === null) {
      return p.workMin * 60;
    }
    const elapsed = Math.max(0, tickNow - p.startedAt);
    return Math.max(0, p.targetSeconds - elapsed);
  })();

  const runMutation = useCallback(
    async (op: () => Promise<CompanionStateDto>) => {
      setBusy(true);
      setError(null);
      try {
        const next = await op();
        setState(next);
      } catch (cause) {
        setError(errorMessage(cause));
      } finally {
        setBusy(false);
      }
    },
    [],
  );

  return {
    state,
    pomodoroRemainingSecs,
    busy,
    error,
    clearError: () => setError(null),
    setMode: (mode) => runMutation(() => setActivityMode(mode)),
    startPomodoro: (workMin, breakMin) =>
      runMutation(() => pomodoroStart(workMin, breakMin)),
    stopPomodoro: () => runMutation(() => pomodoroStop()),
    saveConfig: (next) => runMutation(() => updateCompanionConfig(next)),
    doRefreshWeather: () => runMutation(() => refreshWeather()),
    searchLocations: async (query) => {
      setError(null);
      try {
        return await searchWeatherLocations(query);
      } catch (cause) {
        setError(errorMessage(cause));
        return [];
      }
    },
    detectLocation: (consent) =>
      runMutation(() => detectWeatherLocation(consent)),
    saveReminder: (reminder) =>
      runMutation(() => upsertDailyReminder(reminder)),
    removeReminder: (id) => runMutation(() => deleteDailyReminder(id)),
    snoozeReminder: (id, minutes) =>
      runMutation(() => snoozeDailyReminder(id, minutes)),
    dismissSense: (ruleId) => runMutation(() => dismissBlaySense(ruleId)),
    doRefreshDeveloper: () => runMutation(() => refreshDeveloperSnapshot()),
    doStopContainer: (containerId, confirmed) =>
      runMutation(() => stopDockerContainer(containerId, confirmed)),
    saveWorkspace: (ws) => runMutation(() => upsertDeveloperWorkspace(ws)),
    removeWorkspace: (id) => runMutation(() => deleteDeveloperWorkspace(id)),
  };
}
