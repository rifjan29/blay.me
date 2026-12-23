import { Bell, History, Palette, Sliders } from "lucide-react";
import { useContext } from "react";
import {
  DEFAULT_COMPANION_CONFIG,
  type CompanionController,
} from "../../hooks/useCompanion";
import type {
  Language,
  MascotFrequency,
  ModuleVisibility,
  NotificationIntelligenceConfig,
} from "../../lib/ipc/types";
import { PRESET_THEMES } from "../../theme/themes";
import { ThemeContext } from "../../theme/themeContext";

interface CompanionSettingsTabProps {
  companion: CompanionController;
  language: Language;
}

export function CompanionSettingsTab({
  companion,
  language,
}: CompanionSettingsTabProps) {
  const isId = language === "id";
  const cfg = companion.state?.config ?? DEFAULT_COMPANION_CONFIG;
  const notif = cfg.notifications;
  const modules = cfg.modules;
  const history = companion.state?.notifications ?? [];
  const themeCtx = useContext(ThemeContext);
  const activeThemeId = themeCtx?.theme.id ?? "dark:glass";
  const applyTheme = (id: string) => {
    void themeCtx?.setTheme(id);
  };

  const patchNotif = (patch: Partial<NotificationIntelligenceConfig>) => {
    void companion.saveConfig({
      ...cfg,
      notifications: { ...notif, ...patch },
    });
  };

  const toggleModule = (key: keyof ModuleVisibility) => {
    void companion.saveConfig({
      ...cfg,
      modules: { ...modules, [key]: !modules[key] },
    });
  };

  const MODULE_ITEMS: Array<{ key: keyof ModuleVisibility; id: string; en: string }> = [
    { key: "life", id: "Pengingat Harian", en: "Life Reminders" },
    { key: "prayer", id: "Jadwal Salat", en: "Prayer & Ramadan" },
    { key: "weather", id: "Cuaca Pintar", en: "Smart Weather" },
    { key: "focus", id: "Fokus & Pomodoro", en: "Focus & Pomodoro" },
    { key: "developer", id: "Developer Companion", en: "Developer Companion" },
  ];

  return (
    <div className="space-y-2.5">
      {/* Design Themes */}
      <div className="blay-widget-surface space-y-2 p-2.5">
        <div className="flex items-center gap-1.5 text-[11px] font-bold text-[var(--text-primary)]">
          <Palette
            aria-hidden="true"
            size={13}
            className="text-[var(--accent)]"
          />
          {isId ? "Tema Desain" : "Design Themes"}
        </div>
        <div className="grid grid-cols-3 gap-1.5">
          {PRESET_THEMES.map((item) => {
            const active = activeThemeId === item.id;
            return (
              <button
                key={item.id}
                type="button"
                aria-pressed={active}
                onClick={() => applyTheme(item.id)}
                className={[
                  "rounded-[var(--radius-button)] border px-2 py-1.5 text-center text-[10px] font-semibold transition",
                  active
                    ? "border-[var(--accent-border)] bg-[var(--accent)] text-[var(--accent-text)]"
                    : "border-[var(--border-color)] bg-[var(--surface-tile)] text-[var(--text-secondary)] hover:bg-[var(--surface-tile-hover)] hover:text-[var(--text-primary)]",
                ].join(" ")}
              >
                {item.name}
              </button>
            );
          })}
        </div>
      </div>

      {/* Show / Hide Modules */}
      <div className="blay-widget-surface space-y-1.5 p-2.5">
        <div className="flex items-center gap-1.5 text-[11px] font-bold text-[var(--text-primary)]">
          <Sliders
            aria-hidden="true"
            size={13}
            className="text-[var(--accent)]"
          />
          {isId ? "Tampilkan Modul" : "Visible Modules"}
        </div>
        <div className="space-y-1 text-[10px]">
          {MODULE_ITEMS.map((m) => (
            <label
              key={m.key}
              className="flex items-center justify-between py-0.5 text-[var(--text-secondary)]"
            >
              <span>{isId ? m.id : m.en}</span>
              <input
                type="checkbox"
                checked={modules[m.key]}
                onChange={() => toggleModule(m.key)}
                className="accent-[var(--accent)]"
              />
            </label>
          ))}
        </div>
      </div>

      {/* Notification Intelligence */}
      <div className="blay-widget-surface space-y-2 p-2.5 text-[10px]">
        <div className="flex items-center gap-1.5 text-[11px] font-bold text-[var(--text-primary)]">
          <Bell aria-hidden="true" size={13} className="text-[var(--accent)]" />
          {isId ? "Kecerdasan Notifikasi" : "Notification Intelligence"}
        </div>

        <label className="flex items-center justify-between text-[var(--text-secondary)]">
          <span>{isId ? "Do Not Disturb (Senyap)" : "Do Not Disturb"}</span>
          <input
            type="checkbox"
            checked={notif.dndEnabled}
            onChange={(e) => patchNotif({ dndEnabled: e.target.checked })}
            className="accent-[var(--accent)]"
          />
        </label>

        <label className="flex items-center justify-between text-[var(--text-secondary)]">
          <span>{isId ? "Jam Hening (Quiet Hours)" : "Quiet Hours"}</span>
          <input
            type="checkbox"
            checked={notif.quietHoursEnabled}
            onChange={(e) =>
              patchNotif({ quietHoursEnabled: e.target.checked })
            }
            className="accent-[var(--accent)]"
          />
        </label>

        {notif.quietHoursEnabled ? (
          <div className="grid grid-cols-2 gap-1.5">
            <label className="block">
              <span className="text-[9px] text-[var(--text-muted)]">
                {isId ? "Mulai" : "Start"}
              </span>
              <input
                type="time"
                value={notif.quietStartHhmm}
                onChange={(e) =>
                  patchNotif({ quietStartHhmm: e.target.value })
                }
                className="blay-input mt-0.5 w-full text-[10px] tabular-nums"
              />
            </label>
            <label className="block">
              <span className="text-[9px] text-[var(--text-muted)]">
                {isId ? "Selesai" : "End"}
              </span>
              <input
                type="time"
                value={notif.quietEndHhmm}
                onChange={(e) => patchNotif({ quietEndHhmm: e.target.value })}
                className="blay-input mt-0.5 w-full text-[10px] tabular-nums"
              />
            </label>
          </div>
        ) : null}

        <div className="grid grid-cols-2 gap-1.5">
          <label className="block">
            <span className="text-[9px] text-[var(--text-muted)]">
              {isId ? "Frekuensi Maskot" : "Mascot Frequency"}
            </span>
            <select
              value={notif.mascotFrequency}
              onChange={(e) =>
                patchNotif({
                  mascotFrequency: e.target.value as MascotFrequency,
                })
              }
              className="blay-input mt-0.5 w-full text-[10px]"
            >
              <option value="quiet">{isId ? "Tenang" : "Quiet"}</option>
              <option value="balanced">{isId ? "Seimbang" : "Balanced"}</option>
              <option value="lively">{isId ? "Aktif" : "Lively"}</option>
            </select>
          </label>
          <label className="block">
            <span className="text-[9px] text-[var(--text-muted)]">
              {isId ? "Cooldown (menit)" : "Cooldown (min)"}
            </span>
            <input
              type="number"
              min={1}
              max={180}
              value={notif.cooldownMinutes}
              onChange={(e) =>
                patchNotif({
                  cooldownMinutes: Math.max(
                    1,
                    Math.min(180, Number(e.target.value) || 15),
                  ),
                })
              }
              className="blay-input mt-0.5 w-full tabular-nums text-[10px]"
            />
          </label>
        </div>

        <label className="flex items-center justify-between text-[var(--text-secondary)]">
          <span>
            {isId ? "Izinkan notif penting saat Fokus" : "Allow important alerts in Focus"}
          </span>
          <input
            type="checkbox"
            checked={notif.allowImportantInFocus}
            onChange={(e) =>
              patchNotif({ allowImportantInFocus: e.target.checked })
            }
            className="accent-[var(--accent)]"
          />
        </label>
      </div>

      {/* Notification History */}
      <div className="blay-widget-surface space-y-1.5 p-2.5">
        <div className="flex items-center gap-1.5 text-[11px] font-bold text-[var(--text-primary)]">
          <History
            aria-hidden="true"
            size={13}
            className="text-[var(--accent)]"
          />
          {isId ? "Riwayat Notifikasi" : "Notification History"}
        </div>
        {history.length === 0 ? (
          <div className="text-[10px] text-[var(--text-muted)]">
            {isId ? "Belum ada notifikasi." : "No notifications yet."}
          </div>
        ) : (
          <div className="max-h-32 space-y-1 overflow-y-auto pr-0.5">
            {history.slice(0, 12).map((item) => {
              const dt = new Date(item.ts * 1000);
              const hhmm = `${String(dt.getHours()).padStart(2, "0")}:${String(
                dt.getMinutes(),
              ).padStart(2, "0")}`;
              return (
                <div
                  key={item.id}
                  className="rounded bg-[var(--surface-tile)] px-2 py-1 text-[10px]"
                >
                  <div className="flex items-center justify-between gap-2">
                    <span className="truncate font-semibold text-[var(--text-primary)]">
                      {item.title ?? item.kind}
                    </span>
                    <span className="shrink-0 tabular-nums text-[9px] text-[var(--text-muted)]">
                      {hhmm}
                    </span>
                  </div>
                  {item.body ? (
                    <div className="truncate text-[9px] text-[var(--text-muted)]">
                      {item.body}
                    </div>
                  ) : null}
                </div>
              );
            })}
          </div>
        )}
      </div>
    </div>
  );
}
