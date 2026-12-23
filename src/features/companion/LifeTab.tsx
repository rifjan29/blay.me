import {
  AlarmClock,
  Bell,
  BellOff,
  Plus,
  Trash2,
  Volume2,
  VolumeX,
} from "lucide-react";
import { useState } from "react";
import type { CompanionController } from "../../hooks/useCompanion";
import type {
  DailyReminder,
  DailyReminderKind,
  Language,
  ReminderScheduleType,
} from "../../lib/ipc/types";

interface LifeTabProps {
  companion: CompanionController;
  language: Language;
}

const KIND_LABELS: Record<DailyReminderKind, { id: string; en: string }> = {
  water: { id: "Minum Air", en: "Drink Water" },
  meal: { id: "Makan", en: "Meal" },
  break: { id: "Istirahat", en: "Break" },
  stretch: { id: "Peregangan", en: "Stretch" },
  sleep: { id: "Tidur", en: "Sleep" },
  work_start: { id: "Mulai Kerja", en: "Work Start" },
  work_end: { id: "Selesai Kerja", en: "Work End" },
  custom: { id: "Custom", en: "Custom" },
};

export function LifeTab({ companion, language }: LifeTabProps) {
  const isId = language === "id";
  const reminders = companion.state?.reminders ?? [];

  const [adding, setAdding] = useState(false);
  const [title, setTitle] = useState("");
  const [kind, setKind] = useState<DailyReminderKind>("custom");
  const [scheduleType, setScheduleType] =
    useState<ReminderScheduleType>("interval");
  const [intervalMin, setIntervalMin] = useState(60);
  const [timeHhmm, setTimeHhmm] = useState("15:00");
  const [weekdaysOnly, setWeekdaysOnly] = useState(false);

  const handleToggle = (item: DailyReminder) => {
    void companion.saveReminder({ ...item, enabled: !item.enabled });
  };

  const handleToggleSound = (item: DailyReminder) => {
    void companion.saveReminder({
      ...item,
      soundEnabled: !item.soundEnabled,
    });
  };

  const handleCreate = async () => {
    if (!title.trim()) return;
    await companion.saveReminder({
      id: "",
      kind,
      title: title.trim(),
      enabled: true,
      scheduleType,
      intervalMin: scheduleType === "interval" ? intervalMin : null,
      timeHhmm: scheduleType === "fixed_time" ? timeHhmm : null,
      daysMask: weekdaysOnly ? 31 : 127,
      soundEnabled: true,
      snoozedUntil: null,
      lastTriggeredAt: null,
    });
    setTitle("");
    setAdding(false);
  };

  const nowUnix = Math.floor(Date.now() / 1000);

  return (
    <div className="space-y-2.5">
      <div className="flex items-center justify-between gap-2">
        <div>
          <h3 className="text-[12px] font-bold text-[var(--text-primary)]">
            {isId ? "Pengingat Harian" : "Daily Life Reminders"}
          </h3>
          <p className="text-[10px] text-[var(--text-muted)]">
            {isId
              ? "Atur jadwal minum, makan, peregangan, tidur, atau pengingat bebas."
              : "Configure hydration, meals, stretching, bedtime, or custom reminders."}
          </p>
        </div>
        <button
          type="button"
          onClick={() => setAdding((v) => !v)}
          className="inline-flex shrink-0 items-center gap-1 rounded-[var(--radius-button)] border border-[var(--accent-border)] bg-[var(--accent-soft)] px-2 py-1 text-[10px] font-semibold text-[var(--accent)]"
        >
          <Plus aria-hidden="true" size={11} />
          {isId ? "Tambah" : "Add"}
        </button>
      </div>

      {adding ? (
        <div className="blay-widget-surface space-y-2 p-2.5">
          <input
            type="text"
            value={title}
            maxLength={70}
            onChange={(e) => setTitle(e.target.value)}
            placeholder={
              isId ? "Contoh: Minum vitamin / berdiri sebentar" : "e.g. Take vitamins / stand up"
            }
            className="blay-input w-full text-[11px]"
          />
          <div className="grid grid-cols-2 gap-1.5">
            <select
              value={kind}
              onChange={(e) => setKind(e.target.value as DailyReminderKind)}
              className="blay-input text-[10px]"
            >
              {(Object.keys(KIND_LABELS) as DailyReminderKind[]).map((k) => (
                <option key={k} value={k}>
                  {isId ? KIND_LABELS[k].id : KIND_LABELS[k].en}
                </option>
              ))}
            </select>
            <select
              value={scheduleType}
              onChange={(e) =>
                setScheduleType(e.target.value as ReminderScheduleType)
              }
              className="blay-input text-[10px]"
            >
              <option value="interval">
                {isId ? "Berulang (menit)" : "Repeating interval"}
              </option>
              <option value="fixed_time">
                {isId ? "Jam tertentu" : "Fixed time"}
              </option>
            </select>
          </div>
          <div className="flex items-center justify-between gap-2">
            {scheduleType === "interval" ? (
              <label className="flex items-center gap-1.5 text-[10px] text-[var(--text-secondary)]">
                <span>{isId ? "Tiap" : "Every"}</span>
                <input
                  type="number"
                  min={5}
                  max={720}
                  value={intervalMin}
                  onChange={(e) => setIntervalMin(Number(e.target.value) || 60)}
                  className="blay-input w-16 text-center text-[10px] tabular-nums"
                />
                <span>{isId ? "menit" : "min"}</span>
              </label>
            ) : (
              <label className="flex items-center gap-1.5 text-[10px] text-[var(--text-secondary)]">
                <span>{isId ? "Jam" : "At"}</span>
                <input
                  type="time"
                  value={timeHhmm}
                  onChange={(e) => setTimeHhmm(e.target.value)}
                  className="blay-input text-[10px] tabular-nums"
                />
              </label>
            )}
            <label className="flex items-center gap-1 text-[10px] text-[var(--text-secondary)]">
              <input
                type="checkbox"
                checked={weekdaysOnly}
                onChange={(e) => setWeekdaysOnly(e.target.checked)}
                className="accent-[var(--accent)]"
              />
              {isId ? "Sen–Jum" : "Mon–Fri"}
            </label>
          </div>
          <div className="flex justify-end gap-1.5">
            <button
              type="button"
              onClick={() => setAdding(false)}
              className="rounded-[var(--radius-button)] border border-[var(--border-color)] px-2.5 py-1 text-[10px] font-semibold text-[var(--text-secondary)]"
            >
              {isId ? "Batal" : "Cancel"}
            </button>
            <button
              type="button"
              disabled={companion.busy || !title.trim()}
              onClick={() => void handleCreate()}
              className="rounded-[var(--radius-button)] border border-[var(--accent-border)] bg-[var(--accent)] px-2.5 py-1 text-[10px] font-semibold text-[var(--accent-text)]"
            >
              {isId ? "Simpan" : "Save"}
            </button>
          </div>
        </div>
      ) : null}

      <div className="space-y-1.5">
        {reminders.map((item) => {
          const snoozed =
            item.snoozedUntil !== null && item.snoozedUntil > nowUnix;
          const scheduleText =
            item.scheduleType === "interval"
              ? isId
                ? `Tiap ${item.intervalMin ?? 60}m`
                : `Every ${item.intervalMin ?? 60}m`
              : `${item.timeHhmm ?? "09:00"}`;
          const daysText =
            item.daysMask === 31
              ? isId
                ? "Sen–Jum"
                : "Mon–Fri"
              : isId
                ? "Tiap hari"
                : "Daily";

          return (
            <div
              key={item.id}
              className="blay-widget-surface flex items-center justify-between gap-2 px-2.5 py-2"
            >
              <div className="min-w-0 flex-1">
                <div className="flex items-center gap-1.5">
                  <span
                    className={[
                      "truncate text-[11px] font-semibold",
                      item.enabled
                        ? "text-[var(--text-primary)]"
                        : "text-[var(--text-muted)] line-through",
                    ].join(" ")}
                  >
                    {item.title}
                  </span>
                  {snoozed ? (
                    <span className="rounded-[var(--radius-badge)] bg-[var(--warn-soft)] px-1 py-0.5 text-[9px] font-semibold text-[var(--warn)]">
                      {isId ? "Ditunda" : "Snoozed"}
                    </span>
                  ) : null}
                </div>
                <div className="mt-0.5 text-[10px] tabular-nums text-[var(--text-muted)]">
                  {isId ? KIND_LABELS[item.kind].id : KIND_LABELS[item.kind].en}{" "}
                  · {scheduleText} · {daysText}
                </div>
              </div>

              <div className="flex shrink-0 items-center gap-0.5">
                <button
                  type="button"
                  title={isId ? "Tunda 15 menit" : "Snooze 15m"}
                  aria-label={isId ? "Tunda 15 menit" : "Snooze 15m"}
                  onClick={() => void companion.snoozeReminder(item.id, 15)}
                  className="grid h-6 w-6 place-items-center rounded text-[var(--text-muted)] hover:bg-[var(--surface-tile-hover)] hover:text-[var(--text-primary)]"
                >
                  <AlarmClock aria-hidden="true" size={12} />
                </button>
                <button
                  type="button"
                  title={
                    item.soundEnabled
                      ? isId
                        ? "Suara aktif"
                        : "Sound on"
                      : isId
                        ? "Suara nonaktif"
                        : "Sound off"
                  }
                  aria-label={isId ? "Ubah suara pengingat" : "Toggle reminder sound"}
                  onClick={() => handleToggleSound(item)}
                  className="grid h-6 w-6 place-items-center rounded text-[var(--text-muted)] hover:bg-[var(--surface-tile-hover)] hover:text-[var(--text-primary)]"
                >
                  {item.soundEnabled ? (
                    <Volume2 aria-hidden="true" size={12} />
                  ) : (
                    <VolumeX aria-hidden="true" size={12} />
                  )}
                </button>
                <button
                  type="button"
                  role="switch"
                  aria-checked={item.enabled}
                  aria-label={item.title}
                  onClick={() => handleToggle(item)}
                  className={[
                    "grid h-6 w-6 place-items-center rounded transition",
                    item.enabled
                      ? "bg-[var(--accent-soft)] text-[var(--accent)]"
                      : "text-[var(--text-muted)] hover:bg-[var(--surface-tile-hover)]",
                  ].join(" ")}
                >
                  {item.enabled ? (
                    <Bell aria-hidden="true" size={12} />
                  ) : (
                    <BellOff aria-hidden="true" size={12} />
                  )}
                </button>
                {!item.id.startsWith("builtin_") ? (
                  <button
                    type="button"
                    aria-label={isId ? "Hapus pengingat" : "Delete reminder"}
                    onClick={() => void companion.removeReminder(item.id)}
                    className="grid h-6 w-6 place-items-center rounded text-[var(--text-muted)] hover:text-[var(--danger)]"
                  >
                    <Trash2 aria-hidden="true" size={12} />
                  </button>
                ) : null}
              </div>
            </div>
          );
        })}
      </div>
    </div>
  );
}
