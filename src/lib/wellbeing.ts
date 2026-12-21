import { MESSAGES } from "../i18n/messages";
import type {
  BreakSource,
  BreakStatus,
  Language,
  NotificationAction,
  NotificationKind,
  WellbeingState,
} from "./ipc/types";

/** Compact hours/minutes label for screen-time totals. */
export function formatHoursMinutes(
  totalSeconds: number,
  language: Language = "id",
): string {
  const hUnit = language === "id" ? "j" : "h";
  const sUnit = language === "id" ? "d" : "s";
  if (!Number.isFinite(totalSeconds) || totalSeconds <= 0) return "0m";
  const seconds = Math.floor(totalSeconds);
  if (seconds < 60) return `${seconds}${sUnit}`;
  const hours = Math.floor(seconds / 3600);
  const minutes = Math.floor((seconds % 3600) / 60);
  if (hours > 0) return `${hours}${hUnit} ${minutes}m`;
  return `${minutes}m`;
}

/** Clock-style countdown: mm:ss below an hour, otherwise h:mm:ss. */
export function formatCountdown(totalSeconds: number): string {
  const safe = Number.isFinite(totalSeconds)
    ? Math.max(0, Math.floor(totalSeconds))
    : 0;
  const hours = Math.floor(safe / 3600);
  const minutes = Math.floor((safe % 3600) / 60);
  const seconds = safe % 60;
  const pad = (value: number) => String(value).padStart(2, "0");
  if (hours > 0) return `${hours}:${pad(minutes)}:${pad(seconds)}`;
  return `${pad(minutes)}:${pad(seconds)}`;
}

export function ratioPercent(part: number, whole: number): number {
  if (!Number.isFinite(part) || !Number.isFinite(whole) || whole <= 0) {
    return 0;
  }
  return Math.max(0, Math.min(100, Math.round((part / whole) * 100)));
}

export function wellbeingStateLabel(
  state: WellbeingState,
  language: Language = "id",
): string {
  return MESSAGES[language].wellbeing.states[state];
}

export function notificationActionLabel(
  action: NotificationAction,
  language: Language = "id",
): string {
  return MESSAGES[language].wellbeing.notificationActions[action];
}

export function notificationKindLabel(
  kind: NotificationKind,
  language: Language = "id",
): string {
  return MESSAGES[language].wellbeing.notificationKinds[kind];
}

export function breakSourceLabel(
  source: BreakSource,
  language: Language = "id",
): string {
  return MESSAGES[language].wellbeing.breakSources[source];
}

export function breakStatusLabel(
  status: BreakStatus,
  language: Language = "id",
): string {
  return MESSAGES[language].wellbeing.breakStatuses[status];
}

export function formatTimeOfDay(
  unixSeconds: number,
  localeTag = "id-ID",
): string {
  if (!Number.isFinite(unixSeconds) || unixSeconds <= 0) return "";
  return new Date(unixSeconds * 1000).toLocaleTimeString(localeTag, {
    hour: "2-digit",
    minute: "2-digit",
  });
}

export function formatDayKeyShort(
  dayKey: string,
  localeTag = "id-ID",
): string {
  const match = /^(\d{4})-(\d{2})-(\d{2})$/.exec(dayKey);
  if (!match) return dayKey;
  const date = new Date(
    Number(match[1]),
    Number(match[2]) - 1,
    Number(match[3]),
    12,
  );
  if (Number.isNaN(date.getTime())) return dayKey;
  return date.toLocaleDateString(localeTag, { weekday: "short" });
}
