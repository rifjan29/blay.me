import { MESSAGES } from "../i18n/messages";
import type { Language, UnavailabilityReason } from "./ipc/types";

const BYTES_PER_KIB = 1024;
const BYTES_PER_MIB = 1024 * 1024;
const BYTES_PER_GIB = 1024 * 1024 * 1024;
const BYTES_PER_TIB = 1024 * 1024 * 1024 * 1024;

/** Human-readable byte size. Values stay exact enough for local diagnostics. */
export function formatBytes(bytes: number): string {
  if (!Number.isFinite(bytes) || bytes < 0) return "N/A";
  if (bytes < BYTES_PER_KIB) return `${Math.round(bytes)} B`;
  if (bytes < BYTES_PER_MIB) return `${(bytes / BYTES_PER_KIB).toFixed(1)} KB`;
  if (bytes < BYTES_PER_GIB) return `${(bytes / BYTES_PER_MIB).toFixed(1)} MB`;
  if (bytes < BYTES_PER_TIB) return `${(bytes / BYTES_PER_GIB).toFixed(1)} GB`;
  return `${(bytes / BYTES_PER_TIB).toFixed(2)} TB`;
}

/** Compact transfer rate for the narrow widget strip. */
export function formatRateCompact(bytesPerSecond: number): string {
  if (!Number.isFinite(bytesPerSecond) || bytesPerSecond < 0) return "N/A";
  if (bytesPerSecond < BYTES_PER_KIB) return `${Math.round(bytesPerSecond)} B/s`;
  if (bytesPerSecond < BYTES_PER_MIB) {
    return `${(bytesPerSecond / BYTES_PER_KIB).toFixed(0)} KB/s`;
  }
  if (bytesPerSecond < BYTES_PER_GIB) {
    return `${(bytesPerSecond / BYTES_PER_MIB).toFixed(1)} MB/s`;
  }
  return `${(bytesPerSecond / BYTES_PER_GIB).toFixed(2)} GB/s`;
}

/** Unit-less compact rate for the narrow widget strip (units are in the label). */
export function formatRateShort(bytesPerSecond: number): string {
  if (!Number.isFinite(bytesPerSecond) || bytesPerSecond < 0) return "N/A";
  if (bytesPerSecond < BYTES_PER_KIB) return `${Math.round(bytesPerSecond)}B`;
  if (bytesPerSecond < BYTES_PER_MIB) {
    return `${(bytesPerSecond / BYTES_PER_KIB).toFixed(0)}K`;
  }
  if (bytesPerSecond < BYTES_PER_GIB) {
    return `${(bytesPerSecond / BYTES_PER_MIB).toFixed(1)}M`;
  }
  return `${(bytesPerSecond / BYTES_PER_GIB).toFixed(1)}G`;
}

export function formatRate(bytesPerSecond: number): string {
  if (!Number.isFinite(bytesPerSecond) || bytesPerSecond < 0) return "N/A";
  if (bytesPerSecond < BYTES_PER_KIB) return `${bytesPerSecond.toFixed(0)} B/s`;
  if (bytesPerSecond < BYTES_PER_MIB) {
    return `${(bytesPerSecond / BYTES_PER_KIB).toFixed(1)} KB/s`;
  }
  if (bytesPerSecond < BYTES_PER_GIB) {
    return `${(bytesPerSecond / BYTES_PER_MIB).toFixed(1)} MB/s`;
  }
  return `${(bytesPerSecond / BYTES_PER_GIB).toFixed(2)} GB/s`;
}

function normalizeReason(reason: string): UnavailabilityReason {
  return reason in MESSAGES.id.reasons
    ? (reason as UnavailabilityReason)
    : "unknown";
}

export function reasonLabel(reason: string, language: Language = "id"): string {
  return MESSAGES[language].reasons[normalizeReason(reason)].label;
}

export function reasonDescription(
  reason: string,
  language: Language = "id",
): string {
  return MESSAGES[language].reasons[normalizeReason(reason)].description;
}

export function capabilityLabel(
  id: string,
  language: Language = "id",
): string {
  return MESSAGES[language].capabilities[id] ?? id.replaceAll("_", " ");
}

export function formatClock(
  unixSeconds: number,
  localeTag = "id-ID",
): string {
  if (!Number.isFinite(unixSeconds) || unixSeconds <= 0) return "";
  return new Date(unixSeconds * 1000).toLocaleTimeString(localeTag, {
    hour: "2-digit",
    minute: "2-digit",
    second: "2-digit",
  });
}

export function formatDuration(
  totalSeconds: number,
  language: Language = "id",
): string {
  if (!Number.isFinite(totalSeconds) || totalSeconds < 0) return "N/A";
  const days = Math.floor(totalSeconds / 86400);
  const hours = Math.floor((totalSeconds % 86400) / 3600);
  const minutes = Math.floor((totalSeconds % 3600) / 60);
  const dUnit = language === "id" ? "h" : "d";
  const hUnit = language === "id" ? "j" : "h";
  const mUnit = "m";
  const sUnit = language === "id" ? "d" : "s";
  if (days > 0) return `${days}${dUnit} ${hours}${hUnit} ${minutes}${mUnit}`;
  if (hours > 0) return `${hours}${hUnit} ${minutes}${mUnit}`;
  return `${minutes}${mUnit} ${Math.floor(totalSeconds % 60)}${sUnit}`;
}
