import type {
  CompanionAlertEvent,
  CompanionMascotMood,
  NotificationPriority,
  TelemetryUpdateDto,
  WellbeingStateDto,
} from "../../lib/ipc/types";
import type { PetExpression, PetProp, PetReactionRequest } from "./engine";

export interface TelemetrySample {
  cpuPct: number | null;
  ramPct: number | null;
  batteryPct: number | null;
  batteryCharging: boolean;
}

const CPU_HIGH = 85;
const RAM_HIGH = 88;
const BATTERY_LOW = 15;
const STREAK_REQUIRED = 2;

const COOLDOWNS_MS: Record<string, number> = {
  high_cpu: 90_000,
  high_ram: 90_000,
  low_battery: 180_000,
  rainy: 300_000,
  system_normal: 60_000,
  focus_complete: 30_000,
  break: 60_000,
  prayer: 120_000,
  alert: 45_000,
};

export function extractTelemetrySample(
  update: TelemetryUpdateDto | null,
): TelemetrySample {
  if (!update) {
    return {
      cpuPct: null,
      ramPct: null,
      batteryPct: null,
      batteryCharging: false,
    };
  }
  const snapshot = update.snapshot;
  const cpuPct =
    snapshot.cpu?.usagePct.status === "available"
      ? snapshot.cpu.usagePct.value
      : null;
  let ramPct: number | null = null;
  if (
    snapshot.memory?.usedBytes.status === "available" &&
    snapshot.memory.totalBytes.status === "available" &&
    snapshot.memory.totalBytes.value > 0
  ) {
    ramPct =
      (snapshot.memory.usedBytes.value / snapshot.memory.totalBytes.value) *
      100;
  }
  const batteryPct =
    snapshot.battery?.percent.status === "available"
      ? snapshot.battery.percent.value
      : null;
  const batteryState =
    snapshot.battery?.state.status === "available"
      ? snapshot.battery.state.value
      : "unknown";
  return {
    cpuPct,
    ramPct,
    batteryPct,
    batteryCharging:
      batteryState === "charging" || batteryState === "full",
  };
}

function priorityFromAlert(priority: NotificationPriority): {
  important: boolean;
  rank: number;
} {
  switch (priority) {
    case "critical":
      return { important: true, rank: 68 };
    case "important":
      return { important: true, rank: 62 };
    case "normal":
      return { important: false, rank: 48 };
    default:
      return { important: false, rank: 36 };
  }
}

const MOOD_EXPRESSION: Partial<Record<CompanionMascotMood, PetExpression>> = {
  happy: "happy",
  sleepy: "sleepy",
  focus: "focused",
  relaxed: "relaxed",
  concerned: "concerned",
  excited: "excited",
  celebrating: "excited",
  rainy: "rainy",
  low_battery: "low_battery",
  high_cpu: "high_cpu",
  high_ram: "high_ram",
  break_time: "stretch",
};

/**
 * Maps one companion alert into a pet reaction request. Important/critical
 * alerts are marked so the engine lets them through Focus mode, quiet hours,
 * and DND.
 */
export function mapCompanionAlert(
  alert: CompanionAlertEvent,
): PetReactionRequest {
  const { important, rank } = priorityFromAlert(alert.priority);
  const key = `alert:${alert.kind}:${alert.ruleId}`;
  const base = {
    key,
    important,
    label: alert.title,
    expression: MOOD_EXPRESSION[alert.mood] ?? "happy",
    prop: null as PetProp,
  };
  switch (alert.kind) {
    case "break":
      return {
        ...base,
        state: "STRETCHING",
        activity: "break",
        expression: "stretch",
        prop: null,
        durationMs: 3200,
        priority: Math.max(rank, 52),
      };
    case "focus":
      return {
        ...base,
        state: "EXCITED",
        activity: "focus_complete",
        expression: "excited",
        prop: "sparks",
        durationMs: 3200,
        priority: Math.max(rank, 66),
      };
    case "prayer":
      return {
        ...base,
        state: "RELAXED",
        activity: "prayer",
        expression: "prayer",
        prop: "prayer",
        durationMs: 6200,
        priority: Math.max(rank, 44),
      };
    case "weather":
      return {
        ...base,
        state: "RELAXED",
        activity: "rainy",
        expression: "rainy",
        prop: "umbrella",
        durationMs: 5200,
        priority: Math.max(rank, 40),
      };
    case "battery":
      return {
        ...base,
        state: "RELAXED",
        activity: "low_battery",
        expression: "low_battery",
        prop: "battery",
        durationMs: 5000,
        priority: Math.max(rank, 46),
      };
    case "thermal":
      return {
        ...base,
        state: "CONCERNED",
        activity: "high_cpu",
        expression: "high_cpu",
        prop: "sweat",
        durationMs: 4600,
        priority: Math.max(rank, 58),
      };
    case "storage":
      return {
        ...base,
        state: "CONCERNED",
        activity: "concerned",
        expression: "concerned",
        prop: "sweat",
        durationMs: 3800,
        priority: Math.max(rank, 50),
      };
    case "developer":
      return {
        ...base,
        state: "THINKING",
        activity: "think",
        expression: "thinking",
        prop: "question",
        durationMs: 3800,
        priority: Math.max(rank, 42),
      };
    case "reminder":
      return {
        ...base,
        state: "HAPPY",
        activity: "wave",
        expression: "happy",
        prop: "heart",
        durationMs: 2600,
        priority: Math.max(rank, 46),
      };
    case "system":
    default:
      return {
        ...base,
        state: "CONCERNED",
        activity: "concerned",
        expression: "concerned",
        prop: "sweat",
        durationMs: 3600,
        priority: Math.max(rank, 50),
      };
  }
}

/**
 * Stateful telemetry/notification reaction tracker. It enforces thresholds,
 * two-sample streaks, and per-kind cooldowns so the pet never reacts
 * constantly to jittery sensors or repeated alerts.
 */
export class SmartReactionTracker {
  private cpuStreak = 0;
  private ramStreak = 0;
  private batteryStreak = 0;
  private lastTriggered = new Map<string, number>();
  private hadLoadConcern = false;
  private lastCompletedCycles = 0;
  private companionPrimed = false;
  private lastFocusActive: boolean | null = null;
  private lastReminderPending = false;

  primeCompanion(completedCycles: number) {
    this.companionPrimed = true;
    this.lastCompletedCycles = completedCycles;
  }

  private ready(key: string, now: number): boolean {
    const until = this.lastTriggered.get(key) ?? 0;
    return now >= until;
  }

  private mark(key: string, now: number) {
    const cooldown = COOLDOWNS_MS[key] ?? 60_000;
    this.lastTriggered.set(key, now + cooldown);
  }

  evaluateTelemetry(
    now: number,
    sample: TelemetrySample,
  ): PetReactionRequest | null {
    if (sample.cpuPct !== null && sample.cpuPct >= CPU_HIGH) {
      this.cpuStreak += 1;
    } else {
      this.cpuStreak = 0;
    }
    if (sample.ramPct !== null && sample.ramPct >= RAM_HIGH) {
      this.ramStreak += 1;
    } else {
      this.ramStreak = 0;
    }
    if (
      sample.batteryPct !== null &&
      sample.batteryPct <= BATTERY_LOW &&
      !sample.batteryCharging
    ) {
      this.batteryStreak += 1;
    } else {
      this.batteryStreak = 0;
    }

    if (this.cpuStreak >= STREAK_REQUIRED && this.ready("high_cpu", now)) {
      this.mark("high_cpu", now);
      this.hadLoadConcern = true;
      return {
        key: "high_cpu",
        state: "CONCERNED",
        activity: "high_cpu",
        expression: "high_cpu",
        prop: "sweat",
        durationMs: 4200,
        priority: 58,
        important: false,
      };
    }
    if (this.ramStreak >= STREAK_REQUIRED && this.ready("high_ram", now)) {
      this.mark("high_ram", now);
      this.hadLoadConcern = true;
      return {
        key: "high_ram",
        state: "CONCERNED",
        activity: "high_ram",
        expression: "high_ram",
        prop: "sweat",
        durationMs: 4200,
        priority: 57,
        important: false,
      };
    }
    if (
      this.batteryStreak >= STREAK_REQUIRED &&
      this.ready("low_battery", now)
    ) {
      this.mark("low_battery", now);
      return {
        key: "low_battery",
        state: "RELAXED",
        activity: "low_battery",
        expression: "low_battery",
        prop: "battery",
        durationMs: 4800,
        priority: 44,
        important: false,
      };
    }
    if (
      this.hadLoadConcern &&
      this.ready("system_normal", now) &&
      (sample.cpuPct === null || sample.cpuPct < 60) &&
      (sample.ramPct === null || sample.ramPct < 75)
    ) {
      this.hadLoadConcern = false;
      this.mark("system_normal", now);
      return {
        key: "system_normal",
        state: "RELAXED",
        activity: "system_normal",
        expression: "relaxed",
        prop: null,
        durationMs: 3400,
        priority: 26,
        important: false,
      };
    }
    return null;
  }

  evaluateEnvironment(
    now: number,
    input: { raining: boolean },
  ): PetReactionRequest | null {
    if (input.raining && this.ready("rainy", now)) {
      this.mark("rainy", now);
      return {
        key: "rainy",
        state: "RELAXED",
        activity: "rainy",
        expression: "rainy",
        prop: "umbrella",
        durationMs: 5200,
        priority: 40,
        important: false,
      };
    }
    return null;
  }

  evaluateAlert(
    now: number,
    alert: CompanionAlertEvent,
  ): PetReactionRequest | null {
    const key = `alert:${alert.kind}`;
    if (!this.ready(key, now)) return null;
    this.mark(key, now);
    return mapCompanionAlert(alert);
  }

  evaluateCompanion(
    now: number,
    input: {
      completedCycles: number;
      weatherRainingNow: boolean;
    },
  ): PetReactionRequest | null {
    if (!this.companionPrimed) {
      this.primeCompanion(input.completedCycles);
    }
    if (
      input.completedCycles > this.lastCompletedCycles &&
      this.ready("focus_complete", now)
    ) {
      this.lastCompletedCycles = input.completedCycles;
      this.mark("focus_complete", now);
      return {
        key: "focus_complete",
        state: "EXCITED",
        activity: "focus_complete",
        expression: "excited",
        prop: "sparks",
        durationMs: 3200,
        priority: 68,
        important: true,
      };
    }
    this.lastCompletedCycles = Math.max(
      this.lastCompletedCycles,
      input.completedCycles,
    );
    const rain = this.evaluateEnvironment(now, {
      raining: input.weatherRainingNow,
    });
    if (rain) return rain;
    return null;
  }

  evaluateWellbeing(
    now: number,
    state: WellbeingStateDto,
  ): PetReactionRequest | null {
    const focusActive = state.focus.active;
    let focusCompleted = false;
    if (this.lastFocusActive === true && !focusActive) {
      focusCompleted = true;
    }
    this.lastFocusActive = focusActive;

    if (focusCompleted && this.ready("focus_complete", now)) {
      this.mark("focus_complete", now);
      return {
        key: "focus_complete",
        state: "EXCITED",
        activity: "focus_complete",
        expression: "excited",
        prop: "sparks",
        durationMs: 3200,
        priority: 68,
        important: true,
      };
    }

    const reminderPending = state.breakSchedule.reminderPending;
    const breakStarted = reminderPending && !this.lastReminderPending;
    this.lastReminderPending = reminderPending;
    if (breakStarted && this.ready("break", now)) {
      this.mark("break", now);
      return {
        key: "break",
        state: "STRETCHING",
        activity: "break",
        expression: "stretch",
        prop: null,
        durationMs: 3200,
        priority: 52,
        important: false,
      };
    }
    return null;
  }
}
