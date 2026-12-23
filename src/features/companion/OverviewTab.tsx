import {
  ArrowUpRight,
  CloudRain,
  Coffee,
  Flame,
  MoonStar,
  Sparkles,
  Sun,
  X,
} from "lucide-react";
import type { CompanionController } from "../../hooks/useCompanion";
import type {
  BlaySenseSuggestion,
  Language,
  NotificationPriority,
} from "../../lib/ipc/types";
import { formatCountdown } from "../../lib/wellbeing";
import type { CompanionTabId } from "./CompanionPanel";

interface OverviewTabProps {
  companion: CompanionController;
  language: Language;
  onJumpTab: (tab: CompanionTabId) => void;
  onOpenRelax: () => void;
}

const PRIORITY_STYLE: Record<NotificationPriority, string> = {
  critical:
    "border-[var(--danger)]/40 bg-[var(--danger-soft)] text-[var(--danger)]",
  important:
    "border-[var(--warn)]/40 bg-[var(--warn-soft)] text-[var(--warn)]",
  normal:
    "border-[var(--accent-border)] bg-[var(--accent-soft)] text-[var(--accent)]",
  low: "border-[var(--border-color)] bg-[var(--surface-track)] text-[var(--text-muted)]",
};

const PRAYER_NAMES_ID: Record<string, string> = {
  fajr: "Subuh",
  dhuhr: "Zuhur",
  asr: "Asar",
  maghrib: "Magrib",
  isha: "Isya",
  imsak: "Imsak",
};

const PRAYER_NAMES_EN: Record<string, string> = {
  fajr: "Fajr",
  dhuhr: "Dhuhr",
  asr: "Asr",
  maghrib: "Maghrib",
  isha: "Isha",
  imsak: "Imsak",
};

function formatPrayerCountdown(secs: number, isId: boolean): string {
  const mins = Math.max(1, Math.round(secs / 60));
  const h = Math.floor(mins / 60);
  const m = mins % 60;
  if (h > 0) return isId ? `${h}j ${m}m` : `${h}h ${m}m`;
  return `${m}m`;
}

export function OverviewTab({
  companion,
  language,
  onJumpTab,
  onOpenRelax,
}: OverviewTabProps) {
  const isId = language === "id";
  const data = companion.state;
  const mode = data?.config.activityMode ?? "santai";
  const weather = data?.config.weather.enabled ? data.weather : null;
  const prayer = data?.prayer.enabled ? data.prayer : null;
  const suggestions = data?.blaySense.suggestions ?? [];
  const activeRemindersCount =
    data?.reminders.filter((r) => r.enabled).length ?? 0;
  const prayerNames = isId ? PRAYER_NAMES_ID : PRAYER_NAMES_EN;

  const jumpSafe = (target: string) => {
    const valid: CompanionTabId[] = [
      "overview",
      "life",
      "prayer",
      "weather",
      "focus",
      "developer",
      "settings",
    ];
    if (valid.includes(target as CompanionTabId)) {
      onJumpTab(target as CompanionTabId);
    }
  };

  return (
    <div className="space-y-2.5">
      {/* Mode Quick Bar */}
      <div className="blay-widget-surface p-2.5">
        <div className="flex items-center justify-between gap-2">
          <div>
            <div className="text-[10px] font-semibold uppercase tracking-[0.08em] text-[var(--text-muted)]">
              {isId ? "Mode Aktivitas" : "Activity Mode"}
            </div>
            <div className="mt-0.5 text-[12px] font-bold text-[var(--text-primary)]">
              {mode === "fokus"
                ? isId
                  ? `Fokus · ${formatCountdown(companion.pomodoroRemainingSecs)}`
                  : `Focus · ${formatCountdown(companion.pomodoroRemainingSecs)}`
                : isId
                  ? "Santai · Desktop normal"
                  : "Relaxed · Normal desktop"}
            </div>
          </div>
          <div className="flex items-center gap-1">
            <button
              type="button"
              disabled={companion.busy}
              onClick={() =>
                void companion.setMode(mode === "fokus" ? "santai" : "fokus")
              }
              className={[
                "inline-flex items-center gap-1 rounded-[var(--radius-button)] border px-2 py-1 text-[10px] font-semibold transition",
                mode === "fokus"
                  ? "border-[var(--accent-border)] bg-[var(--accent)] text-[var(--accent-text)]"
                  : "border-[var(--border-strong-color)] bg-[var(--surface-tile)] text-[var(--text-primary)] hover:bg-[var(--surface-tile-hover)]",
              ].join(" ")}
            >
              <Flame aria-hidden="true" size={11} />
              {mode === "fokus"
                ? isId
                  ? "Ke Santai"
                  : "Exit Focus"
                : isId
                  ? "Mulai Fokus"
                  : "Start Focus"}
            </button>
            <button
              type="button"
              onClick={onOpenRelax}
              title={isId ? "Buka Ruang Rehat" : "Open Break Sanctuary"}
              className="inline-flex items-center gap-1 rounded-[var(--radius-button)] border border-[var(--border-color)] bg-[var(--surface-tile)] px-2 py-1 text-[10px] font-semibold text-[var(--text-secondary)] hover:bg-[var(--surface-tile-hover)] hover:text-[var(--text-primary)]"
            >
              <Coffee aria-hidden="true" size={11} />
              {isId ? "Rehat" : "Break"}
            </button>
          </div>
        </div>
      </div>

      {/* Glance Cards */}
      <div className="grid grid-cols-2 gap-2">
        <button
          type="button"
          onClick={() => onJumpTab("weather")}
          className="blay-widget-cell flex flex-col items-start gap-1 p-2.5 text-left"
        >
          <div className="flex w-full items-center justify-between text-[9px] font-semibold uppercase tracking-[0.08em] text-[var(--text-muted)]">
            <span>{isId ? "Cuaca" : "Weather"}</span>
            {weather?.isRainingNow || weather?.rainApproaching ? (
              <CloudRain
                aria-hidden="true"
                size={12}
                className="text-[var(--secondary)]"
              />
            ) : (
              <Sun aria-hidden="true" size={12} className="text-[var(--warn)]" />
            )}
          </div>
          {weather ? (
            <>
              <div className="text-[14px] font-bold tabular-nums text-[var(--text-primary)]">
                {Math.round(weather.currentTempC)}°C
              </div>
              <div className="w-full truncate text-[10px] text-[var(--text-muted)]">
                {weather.locationName} · {weather.nextRainProbPct}%{" "}
                {isId ? "hujan" : "rain"}
              </div>
            </>
          ) : (
            <div className="text-[10px] text-[var(--text-muted)]">
              {isId ? "Ketuk untuk atur lokasi" : "Tap to configure"}
            </div>
          )}
        </button>

        <button
          type="button"
          onClick={() => onJumpTab(prayer ? "prayer" : "life")}
          className="blay-widget-cell flex flex-col items-start gap-1 p-2.5 text-left"
        >
          <div className="flex w-full items-center justify-between text-[9px] font-semibold uppercase tracking-[0.08em] text-[var(--text-muted)]">
            <span>
              {prayer
                ? isId
                  ? "Salat Berikutnya"
                  : "Next Prayer"
                : isId
                  ? "Pengingat"
                  : "Reminders"}
            </span>
            <MoonStar
              aria-hidden="true"
              size={12}
              className="text-[var(--accent)]"
            />
          </div>
          {prayer ? (
            <>
              <div className="text-[14px] font-bold tabular-nums text-[var(--text-primary)]">
                {prayerNames[prayer.nextPrayer.id] ?? prayer.nextPrayer.id}{" "}
                {prayer.nextPrayer.hhmm}
              </div>
              <div className="w-full truncate text-[10px] text-[var(--text-muted)]">
                {isId ? "dalam" : "in"}{" "}
                {formatPrayerCountdown(prayer.nextPrayer.remainingSeconds, isId)}
              </div>
            </>
          ) : (
            <>
              <div className="text-[14px] font-bold tabular-nums text-[var(--text-primary)]">
                {activeRemindersCount} {isId ? "aktif" : "active"}
              </div>
              <div className="w-full truncate text-[10px] text-[var(--text-muted)]">
                {isId ? "Minum, makan, rehat" : "Water, meals, breaks"}
              </div>
            </>
          )}
        </button>
      </div>

      {/* Blay Sense Context Recommendations */}
      <div className="space-y-1.5">
        <div className="flex items-center justify-between">
          <div className="flex items-center gap-1.5 text-[10px] font-semibold uppercase tracking-[0.08em] text-[var(--text-muted)]">
            <Sparkles
              aria-hidden="true"
              size={11}
              className="text-[var(--accent)]"
            />
            Blay Sense
          </div>
          <span className="text-[10px] text-[var(--text-muted)]">
            {suggestions.length === 0
              ? isId
                ? "Semua kondusif"
                : "All clear"
              : `${suggestions.length} ${isId ? "saran" : "notes"}`}
          </span>
        </div>

        {suggestions.length === 0 ? (
          <div className="blay-widget-surface p-3 text-[11px] leading-relaxed text-[var(--text-secondary)]">
            {isId
              ? "Sistem adem, jadwal aman, dan tidak ada pengingat mendesak. Lanjut kerja dengan tenang!"
              : "System looks calm, schedule is clear, and no urgent alerts right now. Carry on smoothly!"}
          </div>
        ) : (
          <div className="space-y-1.5">
            {suggestions.slice(0, 5).map((item: BlaySenseSuggestion) => (
              <div
                key={item.ruleId}
                className="blay-widget-surface flex items-start justify-between gap-2 p-2.5"
              >
                <div className="min-w-0 flex-1">
                  <div className="flex items-center gap-1.5">
                    <span
                      className={[
                        "rounded-[var(--radius-badge)] border px-1.5 py-0.5 text-[9px] font-bold uppercase",
                        PRIORITY_STYLE[item.priority],
                      ].join(" ")}
                    >
                      {item.priority}
                    </span>
                    <span className="truncate text-[11px] font-semibold text-[var(--text-primary)]">
                      {isId ? item.titleId : item.titleEn}
                    </span>
                  </div>
                  <p className="mt-1 text-[10px] leading-snug text-[var(--text-secondary)]">
                    {isId ? item.bodyId : item.bodyEn}
                  </p>
                </div>
                <div className="flex shrink-0 items-center gap-0.5">
                  {item.targetTab !== "overview" ? (
                    <button
                      type="button"
                      aria-label={isId ? "Buka modul" : "Open module"}
                      onClick={() => jumpSafe(item.targetTab)}
                      className="grid h-6 w-6 place-items-center rounded text-[var(--text-secondary)] hover:bg-[var(--surface-tile-hover)] hover:text-[var(--text-primary)]"
                    >
                      <ArrowUpRight aria-hidden="true" size={12} />
                    </button>
                  ) : null}
                  <button
                    type="button"
                    aria-label={isId ? "Tutup saran" : "Dismiss"}
                    onClick={() => void companion.dismissSense(item.ruleId)}
                    className="grid h-6 w-6 place-items-center rounded text-[var(--text-muted)] hover:bg-[var(--surface-tile-hover)] hover:text-[var(--text-primary)]"
                  >
                    <X aria-hidden="true" size={12} />
                  </button>
                </div>
              </div>
            ))}
          </div>
        )}
      </div>
    </div>
  );
}
