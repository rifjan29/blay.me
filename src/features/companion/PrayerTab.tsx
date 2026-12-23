import { MoonStar, SlidersHorizontal, Volume2 } from "lucide-react";
import { useState } from "react";
import {
  DEFAULT_COMPANION_CONFIG,
  type CompanionController,
} from "../../hooks/useCompanion";
import type {
  AsrMadhab,
  Language,
  PrayerConfig,
  PrayerMethod,
} from "../../lib/ipc/types";

interface PrayerTabProps {
  companion: CompanionController;
  language: Language;
}

const PRAYER_LABELS: Record<string, { id: string; en: string }> = {
  imsak: { id: "Imsak", en: "Imsak" },
  fajr: { id: "Subuh", en: "Fajr" },
  dhuhr: { id: "Zuhur", en: "Dhuhr" },
  asr: { id: "Asar", en: "Asr" },
  maghrib: { id: "Magrib", en: "Maghrib" },
  isha: { id: "Isya", en: "Isha" },
};

const METHODS: Array<{ value: PrayerMethod; label: string }> = [
  { value: "kemenag", label: "Kemenag RI (20° / 18°)" },
  { value: "singapore", label: "MUIS Singapore" },
  { value: "mwl", label: "Muslim World League" },
  { value: "isna", label: "ISNA (North America)" },
  { value: "umm_al_qura", label: "Umm al-Qura (Makkah)" },
  { value: "egyptian", label: "Egyptian General" },
  { value: "karachi", label: "University of Karachi" },
];

function formatRemain(secs: number, isId: boolean): string {
  const mins = Math.max(1, Math.round(secs / 60));
  const h = Math.floor(mins / 60);
  const m = mins % 60;
  if (h > 0) return isId ? `${h} jam ${m} menit` : `${h}h ${m}m`;
  return isId ? `${m} menit lagi` : `${m}m left`;
}

export function PrayerTab({ companion, language }: PrayerTabProps) {
  const isId = language === "id";
  const cfg = companion.state?.config ?? DEFAULT_COMPANION_CONFIG;
  const prayerCfg = cfg.prayer;
  const schedule = companion.state?.prayer ?? null;
  const [configOpen, setConfigOpen] = useState(false);

  const patchPrayer = (patch: Partial<PrayerConfig>) => {
    void companion.saveConfig({
      ...cfg,
      prayer: { ...prayerCfg, ...patch },
    });
  };

  if (!prayerCfg.enabled) {
    return (
      <div className="blay-widget-surface space-y-2.5 p-3">
        <div className="flex items-center gap-2">
          <MoonStar
            aria-hidden="true"
            size={16}
            className="text-[var(--accent)]"
          />
          <h3 className="text-[12px] font-bold text-[var(--text-primary)]">
            {isId ? "Jadwal Salat & Ramadan" : "Prayer & Ramadan Companion"}
          </h3>
        </div>
        <p className="text-[11px] leading-relaxed text-[var(--text-secondary)]">
          {isId
            ? "Modul ini 100% opsional dan dihitung lokal secara offline. Menampilkan Subuh–Isya, imsak, kalender Hijriah, serta pengingat sahur, berbuka, dan puasa Senin–Kamis."
            : "100% optional and calculated offline locally. Includes Fajr–Isha, Imsak, Hijri calendar, Ramadan Sahur/Iftar, and optional Mon/Thu fasting reminders."}
        </p>
        <button
          type="button"
          disabled={companion.busy}
          onClick={() => patchPrayer({ enabled: true })}
          className="inline-flex items-center gap-1.5 rounded-[var(--radius-button)] border border-[var(--accent-border)] bg-[var(--accent)] px-3 py-1.5 text-[11px] font-semibold text-[var(--accent-text)]"
        >
          {isId ? "Aktifkan Jadwal Salat" : "Enable Prayer Companion"}
        </button>
      </div>
    );
  }

  return (
    <div className="space-y-2.5">
      {/* Header & Hijri */}
      <div className="blay-widget-surface p-2.5">
        <div className="flex items-start justify-between gap-2">
          <div className="min-w-0">
            <div className="flex flex-wrap items-center gap-1.5">
              <span className="text-[12px] font-bold text-[var(--text-primary)]">
                {schedule?.hijri.formatted ?? "Hijri"}
              </span>
              {schedule?.hijri.isRamadan ? (
                <span className="rounded-[var(--radius-badge)] bg-[var(--accent-soft)] px-1.5 py-0.5 text-[9px] font-bold text-[var(--accent)]">
                  Ramadan
                </span>
              ) : null}
              {schedule?.sunnahFastingNote ? (
                <span className="rounded-[var(--radius-badge)] bg-[var(--warn-soft)] px-1.5 py-0.5 text-[9px] font-semibold text-[var(--warn)]">
                  {isId ? "Puasa Sunnah" : "Sunnah Fast"}
                </span>
              ) : null}
            </div>
            <div className="mt-0.5 truncate text-[10px] text-[var(--text-muted)]">
              {prayerCfg.locationName} · UTC
              {(schedule?.timezoneOffsetMin ?? 420) >= 0 ? "+" : ""}
              {((schedule?.timezoneOffsetMin ?? 420) / 60).toFixed(0)}
            </div>
          </div>
          <button
            type="button"
            aria-label={isId ? "Atur jadwal salat" : "Prayer settings"}
            onClick={() => setConfigOpen((v) => !v)}
            className="grid h-6.5 w-6.5 shrink-0 place-items-center rounded-[var(--radius-button)] border border-[var(--border-color)] text-[var(--text-secondary)] hover:bg-[var(--surface-tile-hover)] hover:text-[var(--text-primary)]"
          >
            <SlidersHorizontal aria-hidden="true" size={12} />
          </button>
        </div>

        {schedule ? (
          <div className="mt-2 flex items-center justify-between rounded-[var(--radius-button)] bg-[var(--accent-soft)] px-2.5 py-1.5">
            <span className="text-[11px] font-bold text-[var(--accent)]">
              {isId ? "Berikutnya:" : "Next:"}{" "}
              {isId
                ? PRAYER_LABELS[schedule.nextPrayer.id]?.id
                : PRAYER_LABELS[schedule.nextPrayer.id]?.en}{" "}
              ({schedule.nextPrayer.hhmm})
            </span>
            <span className="text-[10px] font-semibold tabular-nums text-[var(--text-primary)]">
              {formatRemain(schedule.nextPrayer.remainingSeconds, isId)}
            </span>
          </div>
        ) : null}
      </div>

      {/* Prayer Times Table */}
      {schedule ? (
        <div className="blay-widget-surface divide-y divide-[var(--border-color)] px-2.5 py-1">
          {[schedule.imsak, ...schedule.prayers].map((entry) => {
            const isNext =
              !schedule.nextPrayer.isTomorrow &&
              schedule.nextPrayer.id === entry.id;
            const label = isId
              ? (PRAYER_LABELS[entry.id]?.id ?? entry.id)
              : (PRAYER_LABELS[entry.id]?.en ?? entry.id);
            return (
              <div
                key={entry.id}
                className="flex items-center justify-between py-1.5 text-[11px]"
              >
                <span
                  className={
                    isNext
                      ? "font-bold text-[var(--accent)]"
                      : "font-medium text-[var(--text-secondary)]"
                  }
                >
                  {label}
                </span>
                <span
                  className={
                    isNext
                      ? "font-bold tabular-nums text-[var(--accent)]"
                      : "font-semibold tabular-nums text-[var(--text-primary)]"
                  }
                >
                  {entry.hhmm}
                </span>
              </div>
            );
          })}
        </div>
      ) : null}

      {/* Settings Drawer */}
      {configOpen ? (
        <div className="blay-widget-surface space-y-2 p-2.5 text-[10px]">
          <div className="flex items-center justify-between">
            <span className="font-semibold text-[var(--text-primary)]">
              {isId ? "Pengaturan Ibadah" : "Prayer Settings"}
            </span>
            <button
              type="button"
              onClick={() => patchPrayer({ enabled: false })}
              className="text-[10px] font-semibold text-[var(--danger)] hover:underline"
            >
              {isId ? "Nonaktifkan" : "Disable"}
            </button>
          </div>

          <label className="block">
            <span className="text-[var(--text-muted)]">
              {isId ? "Metode Perhitungan" : "Calculation Method"}
            </span>
            <select
              value={prayerCfg.method}
              onChange={(e) =>
                patchPrayer({ method: e.target.value as PrayerMethod })
              }
              className="blay-input mt-0.5 w-full text-[10px]"
            >
              {METHODS.map((m) => (
                <option key={m.value} value={m.value}>
                  {m.label}
                </option>
              ))}
            </select>
          </label>

          <div className="grid grid-cols-2 gap-1.5">
            <label className="block">
              <span className="text-[var(--text-muted)]">
                {isId ? "Mazhab Asar" : "Asr Madhab"}
              </span>
              <select
                value={prayerCfg.madhab}
                onChange={(e) =>
                  patchPrayer({ madhab: e.target.value as AsrMadhab })
                }
                className="blay-input mt-0.5 w-full text-[10px]"
              >
                <option value="shafi">Syafi&apos;i / Standard</option>
                <option value="hanafi">Hanafi</option>
              </select>
            </label>
            <label className="block">
              <span className="text-[var(--text-muted)]">
                {isId ? "Ingatkan (menit)" : "Remind before (min)"}
              </span>
              <input
                type="number"
                min={0}
                max={60}
                value={prayerCfg.reminderBeforeMin}
                onChange={(e) =>
                  patchPrayer({
                    reminderBeforeMin: Math.max(
                      0,
                      Math.min(60, Number(e.target.value) || 0),
                    ),
                  })
                }
                className="blay-input mt-0.5 w-full tabular-nums text-[10px]"
              />
            </label>
          </div>

          {/* Manual minute offsets */}
          <div>
            <span className="text-[var(--text-muted)]">
              {isId ? "Penyesuaian Manual (± menit)" : "Manual Offset (± min)"}
            </span>
            <div className="mt-1 grid grid-cols-5 gap-1">
              {(["fajr", "dhuhr", "asr", "maghrib", "isha"] as const).map(
                (key) => (
                  <label key={key} className="text-center">
                    <span className="block text-[9px] text-[var(--text-muted)]">
                      {isId
                        ? PRAYER_LABELS[key]?.id.slice(0, 3)
                        : PRAYER_LABELS[key]?.en.slice(0, 3)}
                    </span>
                    <input
                      type="number"
                      min={-30}
                      max={30}
                      value={prayerCfg.offsets[key]}
                      onChange={(e) =>
                        patchPrayer({
                          offsets: {
                            ...prayerCfg.offsets,
                            [key]: Number(e.target.value) || 0,
                          },
                        })
                      }
                      className="blay-input mt-0.5 w-full px-1 text-center text-[10px] tabular-nums"
                    />
                  </label>
                ),
              )}
            </div>
          </div>

          {/* Toggles */}
          <div className="space-y-1.5 pt-1">
            <label className="flex items-center justify-between gap-2">
              <span className="text-[var(--text-secondary)]">
                {isId
                  ? "Pengingat Sahur & Berbuka (Ramadan)"
                  : "Sahur & Iftar Reminders (Ramadan)"}
              </span>
              <input
                type="checkbox"
                checked={
                  prayerCfg.sahurReminderEnabled &&
                  prayerCfg.iftarReminderEnabled
                }
                onChange={(e) =>
                  patchPrayer({
                    sahurReminderEnabled: e.target.checked,
                    iftarReminderEnabled: e.target.checked,
                  })
                }
                className="accent-[var(--accent)]"
              />
            </label>
            <label className="flex items-center justify-between gap-2">
              <span className="text-[var(--text-secondary)]">
                {isId ? "Pengingat Puasa Senin & Kamis" : "Mon & Thu Sunnah Fast"}
              </span>
              <input
                type="checkbox"
                checked={prayerCfg.mondayThursdayFasting}
                onChange={(e) =>
                  patchPrayer({ mondayThursdayFasting: e.target.checked })
                }
                className="accent-[var(--accent)]"
              />
            </label>
            <label className="flex items-center justify-between gap-2 rounded-[var(--radius-button)] border border-[var(--border-color)] bg-[var(--surface-tile)] p-1.5">
              <span className="flex items-center gap-1.5 text-[var(--text-primary)]">
                <Volume2 aria-hidden="true" size={12} />
                {isId
                  ? "Notifikasi Nada Azan (opsional, perlu izin)"
                  : "Azan Chime Notification (opt-in)"}
              </span>
              <input
                type="checkbox"
                checked={prayerCfg.azanSoundEnabled}
                onChange={(e) =>
                  patchPrayer({ azanSoundEnabled: e.target.checked })
                }
                className="accent-[var(--accent)]"
              />
            </label>
          </div>
        </div>
      ) : null}
    </div>
  );
}
