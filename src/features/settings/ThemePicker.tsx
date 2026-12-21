import { Check, LoaderCircle, MonitorSmartphone, X } from "lucide-react";
import { useLocale } from "../../i18n/LocaleProvider";
import { useTheme } from "../../theme/useTheme";
import {
  ALL_THEMES,
  COLOR_THEMES,
  PRESET_THEMES,
  SURFACE_STYLES,
  type ThemeSelection,
} from "../../theme/themes";

function colorLabel(theme: ThemeSelection): string {
  return (
    COLOR_THEMES.find((color) => color.id === theme.color)?.label ?? theme.color
  );
}

function surfaceLabel(theme: ThemeSelection): string {
  return (
    SURFACE_STYLES.find((surface) => surface.id === theme.surface)?.label ??
    theme.surface
  );
}

interface ThemeOptionProps {
  option: ThemeSelection;
  selected: boolean;
  disabled: boolean;
  compact?: boolean;
  onSelect: (id: string) => void;
}

function ThemeOption({
  option,
  selected,
  disabled,
  compact = false,
  onSelect,
}: ThemeOptionProps) {
  return (
    <button
      type="button"
      aria-pressed={selected}
      disabled={disabled}
      onClick={() => onSelect(option.id)}
      className={[
        "group min-w-0 rounded-[var(--radius-card)] p-1 text-left transition",
        "focus-visible:outline-none",
        selected
          ? "ring-2 ring-[var(--accent)] ring-offset-2 ring-offset-[var(--surface-card)]"
          : "hover:-translate-y-0.5",
      ].join(" ")}
    >
      <span
        data-color={option.color}
        data-surface={option.surface}
        className={[
          "blay-theme-preview flex h-full flex-col justify-between overflow-hidden",
          compact ? "min-h-14 p-2" : "min-h-24 p-3",
        ].join(" ")}
      >
        <span className="flex items-center justify-between gap-2">
          <span className="truncate text-[10px] font-semibold uppercase tracking-[0.12em] text-[var(--text-muted)]">
            {option.name}
          </span>
          {selected ? (
            <Check
              aria-hidden="true"
              size={14}
              strokeWidth={3}
              className="shrink-0 text-[var(--accent)]"
            />
          ) : null}
        </span>
        <span className="mt-2 flex items-center gap-2">
          <span className="text-[20px] font-semibold leading-none text-[var(--text-primary)]">
            Aa
          </span>
          <span className="blay-swatch inline-block h-3 w-3 shrink-0 rounded-full" />
          <span className="h-1.5 min-w-0 flex-1 rounded-full bg-[var(--surface-track)]" />
        </span>
      </span>
      {compact ? null : (
        <span className="mt-2 block px-1 pb-0.5">
          <span className="block truncate text-[12px] font-semibold text-[var(--text-primary)]">
            {option.name}
          </span>
          <span className="block truncate text-[11px] text-[var(--text-muted)]">
            {colorLabel(option)} · {surfaceLabel(option)}
          </span>
        </span>
      )}
    </button>
  );
}

export function ThemePicker() {
  const { messages } = useLocale();
  const s = messages.settings;
  const {
    theme,
    followSystem,
    setTheme,
    setFollowSystem,
    isSaving,
    error,
    clearError,
  } = useTheme();

  return (
    <section
      id="themes"
      aria-labelledby="themes-heading"
      className="blay-card p-4 sm:p-5"
    >
      <div className="flex flex-wrap items-start justify-between gap-3">
        <div className="min-w-0">
          <div className="flex flex-wrap items-center gap-2">
            <h2
              id="themes-heading"
              className="text-[15px] font-semibold text-[var(--text-primary)]"
            >
              {s.appearanceHeading}
            </h2>
            <span className="blay-badge">{theme.name}</span>
            {followSystem ? (
              <span className="blay-badge blay-badge-neutral">
                {s.systemBadge}
              </span>
            ) : null}
          </div>
          <p className="mt-1 max-w-xl text-[12px] leading-relaxed text-[var(--text-secondary)]">
            {s.appearanceDesc}
          </p>
        </div>
        <span className="inline-flex min-h-6 items-center gap-1.5 text-[11px] text-[var(--text-muted)]">
          {isSaving ? (
            <>
              <LoaderCircle
                aria-hidden="true"
                size={13}
                className="animate-spin"
              />
              {s.saving}
            </>
          ) : (
            s.savedLocally
          )}
        </span>
      </div>

      {error ? (
        <div
          role="alert"
          className="mt-3 flex items-start justify-between gap-3 rounded-[var(--radius-button)] border border-[var(--danger)] bg-[var(--danger-soft)] px-3 py-2 text-[12px] text-[var(--text-primary)]"
        >
          <span>{error}</span>
          <button
            type="button"
            onClick={clearError}
            aria-label={messages.app.dismissError}
            className="rounded p-0.5 text-[var(--text-secondary)] hover:text-[var(--text-primary)]"
          >
            <X aria-hidden="true" size={14} />
          </button>
        </div>
      ) : null}

      <div className="mt-4 flex flex-wrap items-center justify-between gap-3 rounded-[var(--radius-card)] bg-[var(--surface-track)] px-3 py-2.5">
        <div className="flex min-w-0 items-start gap-2">
          <MonitorSmartphone
            aria-hidden="true"
            size={16}
            className="mt-0.5 shrink-0 text-[var(--accent)]"
          />
          <div className="min-w-0">
            <div className="text-[12px] font-semibold text-[var(--text-primary)]">
              {s.followSystemTitle}
            </div>
            <p className="text-[11px] leading-snug text-[var(--text-secondary)]">
              {s.followSystemDesc}
            </p>
          </div>
        </div>
        <button
          type="button"
          role="switch"
          aria-checked={followSystem}
          aria-label={s.followSystemTitle}
          disabled={isSaving}
          onClick={() => void setFollowSystem(!followSystem)}
          className={[
            "inline-flex min-h-7 shrink-0 items-center gap-1.5 rounded-[var(--radius-badge)] border px-3 text-[11px] font-semibold transition",
            followSystem
              ? "border-[var(--accent-border)] bg-[var(--accent)] text-[var(--accent-text)]"
              : "border-[var(--border-strong-color)] bg-[var(--surface-elevated)] text-[var(--text-secondary)]",
          ].join(" ")}
        >
          {followSystem ? s.onLabel : s.offLabel}
        </button>
      </div>

      <div
        role="group"
        aria-label={s.appearanceHeading}
        className="mt-4 grid gap-2 sm:grid-cols-3"
      >
        {PRESET_THEMES.map((preset) => (
          <ThemeOption
            key={preset.id}
            option={preset}
            selected={theme.id === preset.id}
            disabled={isSaving}
            onSelect={(id) => void setTheme(id)}
          />
        ))}
      </div>

      <details className="group blay-rule-top mt-4 pt-3">
        <summary className="flex cursor-pointer list-none items-center justify-between gap-3 rounded-[var(--radius-button)] px-1 py-1 text-[12px] font-medium text-[var(--text-secondary)] hover:text-[var(--text-primary)]">
          <span>{s.allCombinations}</span>
          <span className="text-[11px] text-[var(--text-muted)]">
            {s.surfaceSummary}
          </span>
        </summary>
        <div
          role="group"
          aria-label={s.allCombinations}
          className="mt-3 grid grid-cols-3 gap-2"
        >
          {ALL_THEMES.map((option) => (
            <ThemeOption
              key={option.id}
              option={option}
              selected={theme.id === option.id}
              disabled={isSaving}
              compact
              onSelect={(id) => void setTheme(id)}
            />
          ))}
        </div>
      </details>
    </section>
  );
}
