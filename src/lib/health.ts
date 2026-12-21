import { MESSAGES } from "../i18n/messages";
import type {
  Category,
  DimensionId,
  Language,
  MetricUnit,
  Severity,
} from "./ipc/types";

export const DIMENSION_LABELS: Record<DimensionId, string> =
  MESSAGES.id.health.dimensions;

export const CATEGORY_LABELS: Record<Category, string> =
  MESSAGES.id.health.categories;

export const SEVERITY_LABELS: Record<Severity, string> =
  MESSAGES.id.health.severities;

export const CATEGORY_TONES: Record<Category, string> = {
  good: "border-[var(--accent-border)] bg-[var(--accent-soft)] text-[var(--accent)]",
  normal:
    "border-[var(--border-strong-color)] bg-[var(--surface-track)] text-[var(--text-primary)]",
  warning: "border-[var(--warn)] bg-[var(--warn-soft)] text-[var(--warn)]",
  critical: "border-[var(--danger)] bg-[var(--danger-soft)] text-[var(--danger)]",
  unavailable:
    "border-[var(--border-strong-color)] bg-[var(--surface-track)] text-[var(--text-muted)]",
  insufficient: "border-[var(--warn)] bg-[var(--warn-soft)] text-[var(--warn)]",
};

export const CATEGORY_TEXT_TONES: Record<Category, string> = {
  good: "text-[var(--accent)]",
  normal: "text-[var(--text-primary)]",
  warning: "text-[var(--warn)]",
  critical: "text-[var(--danger)]",
  unavailable: "text-[var(--text-muted)]",
  insufficient: "text-[var(--warn)]",
};

export const SEVERITY_TONES: Record<Severity, string> = {
  info: "border-[var(--border-strong-color)] bg-[var(--surface-track)] text-[var(--text-secondary)]",
  warning: "border-[var(--warn)] bg-[var(--warn-soft)] text-[var(--warn)]",
  critical: "border-[var(--danger)] bg-[var(--danger-soft)] text-[var(--danger)]",
};

/** Formats a dimension's raw reading or returns an honest N/A. */
export function formatHealthValue(
  value: number | null,
  unit: MetricUnit | null,
): string {
  if (value === null || !Number.isFinite(value)) return "N/A";
  if (unit === "celsius") return `${value.toFixed(1)} °C`;
  if (unit === "percent") return `${value.toFixed(1)}%`;
  return value.toFixed(1);
}

/** Explains why a numeric score is withheld without implying a low score. */
export function insufficientExplanation(
  status: Category,
  coveragePct: number,
  language: Language = "id",
): string {
  const health = MESSAGES[language].health;
  if (status === "unavailable") {
    return health.insufficientUnavailable;
  }
  return health.insufficientCoverage(coveragePct);
}
