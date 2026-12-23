import { Coffee, Flame, Play, Square, Wind } from "lucide-react";
import { useState } from "react";
import {
  DEFAULT_COMPANION_CONFIG,
  type CompanionController,
} from "../../hooks/useCompanion";
import type { Language } from "../../lib/ipc/types";
import { formatCountdown } from "../../lib/wellbeing";

interface FocusTabProps {
  companion: CompanionController;
  language: Language;
  onOpenRelax: () => void;
}

const PRESETS = [
  { work: 25, brk: 5, label: "25 / 5" },
  { work: 50, brk: 10, label: "50 / 10" },
  { work: 15, brk: 3, label: "15 / 3" },
] as const;

export function FocusTab({
  companion,
  language,
  onOpenRelax,
}: FocusTabProps) {
  const isId = language === "id";
  const cfg = companion.state?.config ?? DEFAULT_COMPANION_CONFIG;
  const mode = cfg.activityMode;
  const pomodoro = companion.state?.pomodoro;
  const [customWork, setCustomWork] = useState(cfg.pomodoro.workMin);
  const [customBreak, setCustomBreak] = useState(cfg.pomodoro.breakMin);

  const isRunning = pomodoro !== undefined && pomodoro.phase !== "idle";

  return (
    <div className="space-y-2.5">
      {/* Mode Switcher */}
      <div className="blay-widget-surface p-2.5">
        <div className="text-[10px] font-semibold uppercase tracking-[0.08em] text-[var(--text-muted)]">
          {isId ? "Mode Aktivitas" : "Activity Mode"}
        </div>
        <div className="mt-1.5 grid grid-cols-2 gap-1.5">
          <button
            type="button"
            disabled={companion.busy}
            aria-pressed={mode === "santai"}
            onClick={() => void companion.setMode("santai")}
            className={[
              "rounded-[var(--radius-button)] border px-2.5 py-2 text-left transition",
              mode === "santai"
                ? "border-[var(--accent-border)] bg-[var(--accent-soft)] text-[var(--accent)]"
                : "border-[var(--border-color)] bg-[var(--surface-tile)] text-[var(--text-secondary)] hover:bg-[var(--surface-tile-hover)]",
            ].join(" ")}
          >
            <div className="flex items-center gap-1.5 text-[11px] font-bold">
              <Wind aria-hidden="true" size={12} />
              {isId ? "Mode Santai" : "Relaxed Mode"}
            </div>
            <div className="mt-0.5 text-[9px] text-[var(--text-muted)]">
              {isId
                ? "Desktop normal, tanpa blokir"
                : "Normal desktop, non-blocking"}
            </div>
          </button>

          <button
            type="button"
            disabled={companion.busy}
            aria-pressed={mode === "fokus"}
            onClick={() => void companion.setMode("fokus")}
            className={[
              "rounded-[var(--radius-button)] border px-2.5 py-2 text-left transition",
              mode === "fokus"
                ? "border-[var(--accent-border)] bg-[var(--accent-soft)] text-[var(--accent)]"
                : "border-[var(--border-color)] bg-[var(--surface-tile)] text-[var(--text-secondary)] hover:bg-[var(--surface-tile-hover)]",
            ].join(" ")}
          >
            <div className="flex items-center gap-1.5 text-[11px] font-bold">
              <Flame aria-hidden="true" size={12} />
              {isId ? "Mode Fokus" : "Focus Mode"}
            </div>
            <div className="mt-0.5 text-[9px] text-[var(--text-muted)]">
              {isId
                ? "Pomodoro + senyapkan notif ringan"
                : "Pomodoro + mute minor alerts"}
            </div>
          </button>
        </div>
        <p className="mt-2 text-[10px] leading-snug text-[var(--text-muted)]">
          {mode === "fokus"
            ? isId
              ? "Aplikasi lain tetap bebas dibuka. Notifikasi ringan ditahan dan kamu bisa keluar dari Mode Fokus kapan saja."
              : "Other apps stay completely accessible. Minor alerts are muted and you can exit Focus anytime."
            : isId
              ? "Penggunaan desktop normal. Monitoring berjalan halus dan pengingat penting tetap aktif sesuai aturanmu."
              : "Normal desktop workflow. Monitoring runs gently and important reminders stay active."}
        </p>
      </div>

      {/* Pomodoro Timer Card */}
      <div className="blay-widget-surface space-y-2.5 p-3">
        <div className="flex items-center justify-between">
          <div>
            <div className="text-[10px] font-semibold uppercase tracking-[0.08em] text-[var(--text-muted)]">
              {pomodoro?.phase === "break"
                ? isId
                  ? "Jeda Istirahat"
                  : "Short Break"
                : isId
                  ? "Timer Pomodoro"
                  : "Pomodoro Timer"}
            </div>
            <div className="mt-0.5 text-[24px] font-bold tabular-nums leading-none text-[var(--text-primary)]">
              {formatCountdown(companion.pomodoroRemainingSecs)}
            </div>
          </div>
          <div className="text-right">
            <div className="text-[10px] text-[var(--text-muted)]">
              {isId ? "Siklus selesai" : "Completed"}
            </div>
            <div className="text-[14px] font-bold tabular-nums text-[var(--accent)]">
              {pomodoro?.completedCycles ?? 0}
            </div>
          </div>
        </div>

        {/* Presets */}
        <div className="grid grid-cols-3 gap-1.5">
          {PRESETS.map((p) => {
            const selected =
              cfg.pomodoro.workMin === p.work && cfg.pomodoro.breakMin === p.brk;
            return (
              <button
                key={p.label}
                type="button"
                onClick={() => {
                  setCustomWork(p.work);
                  setCustomBreak(p.brk);
                  void companion.saveConfig({
                    ...cfg,
                    pomodoro: {
                      ...cfg.pomodoro,
                      workMin: p.work,
                      breakMin: p.brk,
                    },
                  });
                }}
                className={[
                  "rounded-[var(--radius-button)] border py-1 text-[10px] font-semibold tabular-nums transition",
                  selected
                    ? "border-[var(--accent-border)] bg-[var(--accent-soft)] text-[var(--accent)]"
                    : "border-[var(--border-color)] bg-[var(--surface-tile)] text-[var(--text-secondary)] hover:bg-[var(--surface-tile-hover)]",
                ].join(" ")}
              >
                {p.label}
              </button>
            );
          })}
        </div>

        {/* Custom Work/Break */}
        <div className="grid grid-cols-2 gap-1.5 text-[10px]">
          <label className="flex items-center justify-between gap-1 rounded-[var(--radius-button)] border border-[var(--border-color)] bg-[var(--surface-tile)] px-2 py-1">
            <span className="text-[var(--text-muted)]">
              {isId ? "Kerja (m)" : "Work (m)"}
            </span>
            <input
              type="number"
              min={5}
              max={120}
              value={customWork}
              onChange={(e) => setCustomWork(Number(e.target.value) || 25)}
              className="w-12 bg-transparent text-right font-semibold tabular-nums text-[var(--text-primary)] outline-none"
            />
          </label>
          <label className="flex items-center justify-between gap-1 rounded-[var(--radius-button)] border border-[var(--border-color)] bg-[var(--surface-tile)] px-2 py-1">
            <span className="text-[var(--text-muted)]">
              {isId ? "Jeda (m)" : "Break (m)"}
            </span>
            <input
              type="number"
              min={1}
              max={45}
              value={customBreak}
              onChange={(e) => setCustomBreak(Number(e.target.value) || 5)}
              className="w-12 bg-transparent text-right font-semibold tabular-nums text-[var(--text-primary)] outline-none"
            />
          </label>
        </div>

        {/* Start / Exit Focus */}
        <div className="flex items-center gap-1.5">
          {isRunning ? (
            <button
              type="button"
              disabled={companion.busy}
              onClick={() => void companion.stopPomodoro()}
              className="inline-flex flex-1 items-center justify-center gap-1.5 rounded-[var(--radius-button)] border border-[var(--danger)]/40 bg-[var(--danger-soft)] py-1.5 text-[11px] font-semibold text-[var(--danger)]"
            >
              <Square aria-hidden="true" size={11} />
              {isId ? "Keluar Mode Fokus" : "Exit Focus Mode"}
            </button>
          ) : (
            <button
              type="button"
              disabled={companion.busy}
              onClick={() =>
                void companion.startPomodoro(customWork, customBreak)
              }
              className="inline-flex flex-1 items-center justify-center gap-1.5 rounded-[var(--radius-button)] border border-[var(--accent-border)] bg-[var(--accent)] py-1.5 text-[11px] font-semibold text-[var(--accent-text)]"
            >
              <Play aria-hidden="true" size={11} />
              {isId ? "Mulai Pomodoro" : "Start Pomodoro"}
            </button>
          )}
        </div>
      </div>

      {/* Optional Break Sanctuary */}
      <button
        type="button"
        onClick={onOpenRelax}
        className="blay-widget-cell flex w-full items-center justify-between px-3 py-2 text-left"
      >
        <div>
          <div className="text-[11px] font-semibold text-[var(--text-primary)]">
            {isId ? "Ruang Rehat (Opsional)" : "Break Sanctuary (Optional)"}
          </div>
          <div className="text-[9px] text-[var(--text-muted)]">
            {isId
              ? "Layar penuh tenang + musik Lo-Fi & pernapasan"
              : "Fullscreen calm scene + Lo-Fi audio & breathing"}
          </div>
        </div>
        <Coffee
          aria-hidden="true"
          size={15}
          className="shrink-0 text-[var(--accent)]"
        />
      </button>
    </div>
  );
}
