import {
  BellRing,
  Check,
  Globe,
  HeartPulse,
  Info,
  LoaderCircle,
  Monitor,
  Settings2,
  Sparkles,
  Timer,
} from "lucide-react";
import { useState, type FormEvent } from "react";
import { NumberSettingRow } from "../../components/ui/NumberSettingRow";
import { useLocale } from "../../i18n/LocaleProvider";
import { DataControls } from "./DataControls";
import { ThemePicker } from "../settings/ThemePicker";
import { petResetPosition, testNotification } from "../../lib/ipc/commands";
import { errorMessage } from "../../lib/ipc/errors";
import type {
  CapabilityDto,
  DisplayMode,
  MonitorDto,
  SettingKey,
  SettingsDto,
  WidgetGeometryDto,
} from "../../lib/ipc/types";
import { capabilityLabel, reasonLabel } from "../../lib/telemetry";
import {
  WIDGET_OPACITY_MAX,
  WIDGET_OPACITY_MIN,
  WIDGET_WIDTH_MAX,
  WIDGET_WIDTH_MIN,
} from "../../hooks/useWindowManager";

interface SettingsPanelProps {
  settings: SettingsDto;
  savingKey: SettingKey | null;
  applySetting: (key: SettingKey, value: unknown) => Promise<boolean>;
  geometry: WidgetGeometryDto;
  setWidth: (logicalWidth: number) => void;
  setOpacityPercent: (percent: number) => void;
  setAlwaysOnTop: (enabled: boolean) => void;
  capabilities: CapabilityDto[];
  environmentNotes: string[];
  windowPositioningSupported: boolean;
  monitors: MonitorDto[];
  quit: () => void;
  onSettingsRestored?: (settings: SettingsDto) => void;
}

const DISPLAY_MODE_VALUES: DisplayMode[] = ["floating", "tray_only", "auto_hide"];

const INTERVAL_ROWS: Array<{
  id: string;
  key: SettingKey;
  copyKey:
    | "cpuRam"
    | "network"
    | "thermal"
    | "gpu"
    | "battery"
    | "storage"
    | "system"
    | "processes";
  min: number;
  max: number;
  field: keyof SettingsDto["polling"];
}> = [
  { id: "polling-cpu-ram", key: "monitorCpuRamSec", copyKey: "cpuRam", min: 1, max: 60, field: "cpuRamSec" },
  { id: "polling-network", key: "monitorNetworkSec", copyKey: "network", min: 1, max: 60, field: "networkSec" },
  { id: "polling-thermal", key: "monitorThermalSec", copyKey: "thermal", min: 2, max: 60, field: "thermalSec" },
  { id: "polling-gpu", key: "monitorGpuSec", copyKey: "gpu", min: 2, max: 60, field: "gpuSec" },
  { id: "polling-battery", key: "monitorBatterySec", copyKey: "battery", min: 10, max: 600, field: "batterySec" },
  { id: "polling-storage", key: "monitorStorageSec", copyKey: "storage", min: 30, max: 3600, field: "storageSec" },
  { id: "polling-system", key: "monitorSystemSec", copyKey: "system", min: 30, max: 3600, field: "systemSec" },
  { id: "polling-processes", key: "monitorProcessesSec", copyKey: "processes", min: 2, max: 60, field: "processesSec" },
];

const RETENTION_ROWS: Array<{
  id: string;
  key: SettingKey;
  copyKey: "snapshots" | "hourly" | "daily" | "notifications" | "activity";
  field: keyof SettingsDto["retention"];
}> = [
  { id: "retention-snapshots", key: "retentionSnapshotsDays", copyKey: "snapshots", field: "snapshotsDays" },
  { id: "retention-hourly", key: "retentionHourlyDays", copyKey: "hourly", field: "hourlyDays" },
  { id: "retention-daily", key: "retentionDailyDays", copyKey: "daily", field: "dailyDays" },
  { id: "retention-notifications", key: "retentionNotificationsDays", copyKey: "notifications", field: "notificationsDays" },
  { id: "retention-activity", key: "retentionActivityDays", copyKey: "activity", field: "activityDays" },
];

type PetToggleCopyKey =
  | "petEnabled"
  | "petFreeRoaming"
  | "petSurprises"
  | "petCursor"
  | "petRandom"
  | "petSmart"
  | "petAlwaysOnTop";

const PET_TOGGLES: Array<{
  id: string;
  key: SettingKey;
  field: keyof SettingsDto["desktopPet"];
  copyKey: PetToggleCopyKey;
}> = [
  { id: "pet-enabled", key: "desktopPetEnabled", field: "enabled", copyKey: "petEnabled" },
  { id: "pet-roaming", key: "petFreeRoaming", field: "freeRoaming", copyKey: "petFreeRoaming" },
  { id: "pet-surprises", key: "petScreenEdgeSurprises", field: "screenEdgeSurprises", copyKey: "petSurprises" },
  { id: "pet-cursor", key: "petCursorInteraction", field: "cursorInteraction", copyKey: "petCursor" },
  { id: "pet-random", key: "petRandomBehaviors", field: "randomBehaviors", copyKey: "petRandom" },
  { id: "pet-smart", key: "petSmartReactions", field: "smartReactions", copyKey: "petSmart" },
  { id: "pet-on-top", key: "petAlwaysOnTop", field: "alwaysOnTop", copyKey: "petAlwaysOnTop" },
];

const PET_SPEED_MIN = 0.5;
const PET_SPEED_MAX = 2;
const PET_LEVEL_MIN = 0;
const PET_LEVEL_MAX = 1;

function minutesToTimeValue(minutes: number): string {
  const clamped = Math.max(0, Math.min(1439, Math.round(minutes)));
  const hours = Math.floor(clamped / 60);
  const mins = clamped % 60;
  return `${String(hours).padStart(2, "0")}:${String(mins).padStart(2, "0")}`;
}

function timeValueToMinutes(value: string): number | null {
  const match = /^(\d{1,2}):(\d{2})$/.exec(value);
  if (!match) return null;
  const hours = Number(match[1]);
  const mins = Number(match[2]);
  if (hours < 0 || hours > 23 || mins < 0 || mins > 59) return null;
  return hours * 60 + mins;
}

export function SettingsPanel({
  settings,
  savingKey,
  applySetting,
  geometry,
  setWidth,
  setOpacityPercent,
  setAlwaysOnTop,
  capabilities,
  environmentNotes,
  windowPositioningSupported,
  monitors,
  quit,
  onSettingsRestored,
}: SettingsPanelProps) {
  const { language, messages } = useLocale();
  const s = messages.settings;
  const [notifyTitle, setNotifyTitle] = useState(s.testNotifyDefaultTitle);
  const [notifyBody, setNotifyBody] = useState(s.testNotifyDefaultBody);
  const [notifyBusy, setNotifyBusy] = useState(false);
  const [notifyStatus, setNotifyStatus] = useState<
    { kind: "ok" | "error"; message: string } | null
  >(null);
  const [petResetBusy, setPetResetBusy] = useState(false);
  const [petResetStatus, setPetResetStatus] = useState<
    { kind: "ok" | "error"; message: string } | null
  >(null);

  const opacityPercent = Math.round(geometry.opacity * 100);
  const width = Math.round(geometry.widthLogical);
  const notificationCapability = capabilities.find(
    (capability) => capability.id === "notifications",
  );

  const pet = settings.desktopPet;

  const resetPetPosition = async () => {
    setPetResetBusy(true);
    setPetResetStatus(null);
    try {
      await petResetPosition();
      setPetResetStatus({ kind: "ok", message: s.petResetDone });
    } catch (cause) {
      setPetResetStatus({ kind: "error", message: errorMessage(cause) });
    } finally {
      setPetResetBusy(false);
    }
  };

  const sendTestNotification = async (event: FormEvent) => {
    event.preventDefault();
    setNotifyBusy(true);
    setNotifyStatus(null);
    try {
      await testNotification(notifyTitle, notifyBody);
      setNotifyStatus({ kind: "ok", message: s.testNotifySent });
    } catch (cause) {
      setNotifyStatus({ kind: "error", message: errorMessage(cause) });
    } finally {
      setNotifyBusy(false);
    }
  };

  return (
    <div className="space-y-4">
      <section aria-labelledby="language-heading" className="blay-card p-4 sm:p-5">
        <div className="flex items-center gap-2">
          <Globe aria-hidden="true" size={16} className="text-[var(--accent)]" />
          <h2
            id="language-heading"
            className="text-[15px] font-semibold text-[var(--text-primary)]"
          >
            {s.languageHeading}
          </h2>
        </div>
        <p className="mt-1 text-[12px] text-[var(--text-secondary)]">
          {s.languageDesc}
        </p>
        <div className="mt-3 grid gap-2 sm:grid-cols-2">
          {(["id", "en"] as const).map((code) => {
            const selected = (settings.language ?? language) === code;
            const option = s.languageOptions[code];
            return (
              <button
                key={code}
                type="button"
                role="radio"
                aria-checked={selected}
                disabled={savingKey === "language"}
                onClick={() => void applySetting("language", code)}
                className={[
                  "rounded-[var(--radius-card)] border p-3 text-left transition",
                  selected
                    ? "border-[var(--accent-border)] bg-[var(--accent-soft)]"
                    : "border-[var(--border-strong-color)] bg-[var(--surface-track)]",
                ].join(" ")}
              >
                <span className="flex items-center justify-between gap-2">
                  <span className="text-[12px] font-semibold text-[var(--text-primary)]">
                    {option.label}
                  </span>
                  {selected ? (
                    <Check
                      aria-hidden="true"
                      size={14}
                      className="text-[var(--accent)]"
                    />
                  ) : null}
                </span>
                <span className="mt-0.5 block text-[11px] text-[var(--text-secondary)]">
                  {option.hint}
                </span>
              </button>
            );
          })}
        </div>
      </section>

      <ThemePicker />

      <section aria-labelledby="window-heading" className="blay-card p-4 sm:p-5">
        <div className="flex items-center gap-2">
          <Monitor aria-hidden="true" size={16} className="text-[var(--accent)]" />
          <h2
            id="window-heading"
            className="text-[15px] font-semibold text-[var(--text-primary)]"
          >
            {s.widgetHeading}
          </h2>
        </div>

        <fieldset className="mt-4">
          <legend className="text-[12px] font-semibold text-[var(--text-primary)]">
            {s.displayModeLegend}
          </legend>
          <div className="mt-2 grid gap-2 sm:grid-cols-3">
            {DISPLAY_MODE_VALUES.map((mode) => {
              const selected = settings.displayMode === mode;
              const copy = s.displayModeOptions[mode];
              return (
                <button
                  key={mode}
                  type="button"
                  role="radio"
                  aria-checked={selected}
                  disabled={savingKey === "displayMode"}
                  onClick={() => void applySetting("displayMode", mode)}
                  className={[
                    "rounded-[var(--radius-card)] border p-3 text-left transition",
                    selected
                      ? "border-[var(--accent-border)] bg-[var(--accent-soft)]"
                      : "border-[var(--border-strong-color)] bg-[var(--surface-track)]",
                  ].join(" ")}
                >
                  <span className="flex items-center justify-between gap-2">
                    <span className="text-[12px] font-semibold text-[var(--text-primary)]">
                      {copy.label}
                    </span>
                    {selected ? (
                      <Check
                        aria-hidden="true"
                        size={14}
                        className="text-[var(--accent)]"
                      />
                    ) : null}
                  </span>
                  <span className="mt-1 block text-[11px] leading-snug text-[var(--text-secondary)]">
                    {copy.description}
                  </span>
                </button>
              );
            })}
          </div>
        </fieldset>

        <div className="mt-4 grid gap-4 sm:grid-cols-2">
          <label className="block">
            <span className="flex items-center justify-between gap-2 text-[12px] font-semibold text-[var(--text-primary)]">
              {s.widgetWidthLabel}
              <span className="font-normal tabular-nums text-[var(--text-secondary)]">
                {width} px
              </span>
            </span>
            <input
              type="range"
              min={WIDGET_WIDTH_MIN}
              max={WIDGET_WIDTH_MAX}
              step={1}
              value={width}
              aria-label={s.widgetWidthLabel}
              onChange={(event) => setWidth(Number(event.target.value))}
              className="mt-2 w-full accent-[var(--accent)]"
            />
            <span className="mt-1 block text-[11px] text-[var(--text-muted)]">
              {s.widgetWidthHint(WIDGET_WIDTH_MIN, WIDGET_WIDTH_MAX)}
            </span>
          </label>

          <label className="block">
            <span className="flex items-center justify-between gap-2 text-[12px] font-semibold text-[var(--text-primary)]">
              {s.widgetOpacityLabel}
              <span className="font-normal tabular-nums text-[var(--text-secondary)]">
                {opacityPercent} %
              </span>
            </span>
            <input
              type="range"
              min={WIDGET_OPACITY_MIN}
              max={WIDGET_OPACITY_MAX}
              step={1}
              value={opacityPercent}
              aria-label={s.widgetOpacityLabel}
              onChange={(event) => setOpacityPercent(Number(event.target.value))}
              className="mt-2 w-full accent-[var(--accent)]"
            />
            <span className="mt-1 block text-[11px] text-[var(--text-muted)]">
              {s.widgetOpacityHint(WIDGET_OPACITY_MIN, WIDGET_OPACITY_MAX)}
            </span>
          </label>
        </div>

        <div className="mt-4 flex flex-wrap items-center justify-between gap-3 rounded-[var(--radius-card)] bg-[var(--surface-track)] px-3 py-2.5">
          <div>
            <div className="text-[12px] font-semibold text-[var(--text-primary)]">
              {s.alwaysOnTopTitle}
            </div>
            <p className="text-[11px] text-[var(--text-muted)]">
              {s.alwaysOnTopDesc}
            </p>
          </div>
          <button
            type="button"
            role="switch"
            aria-checked={geometry.alwaysOnTop}
            aria-label={s.alwaysOnTopTitle}
            onClick={() => setAlwaysOnTop(!geometry.alwaysOnTop)}
            className={[
              "inline-flex min-h-7 items-center rounded-[var(--radius-badge)] border px-3 text-[11px] font-semibold",
              geometry.alwaysOnTop
                ? "border-[var(--accent-border)] bg-[var(--accent)] text-[var(--accent-text)]"
                : "border-[var(--border-strong-color)] bg-[var(--surface-elevated)] text-[var(--text-secondary)]",
            ].join(" ")}
          >
            {geometry.alwaysOnTop ? s.onLabel : s.offLabel}
          </button>
        </div>
      </section>

      <section aria-labelledby="pet-settings-heading" className="blay-card p-4 sm:p-5">
        <div className="flex items-center gap-2">
          <Sparkles aria-hidden="true" size={16} className="text-[var(--accent)]" />
          <h2
            id="pet-settings-heading"
            className="text-[15px] font-semibold text-[var(--text-primary)]"
          >
            {s.petHeading}
          </h2>
        </div>
        <p className="mt-1 text-[12px] leading-relaxed text-[var(--text-secondary)]">
          {s.petDesc}
        </p>

        <div className="mt-3 space-y-2.5">
          {PET_TOGGLES.map((toggle) => {
            const enabled = Boolean(pet[toggle.field]);
            const title = s[`${toggle.copyKey}Title`];
            const desc = s[`${toggle.copyKey}Desc`];
            return (
              <div
                key={toggle.id}
                className="flex flex-wrap items-center justify-between gap-3 rounded-[var(--radius-card)] bg-[var(--surface-track)] px-3 py-2.5"
              >
                <div className="min-w-0">
                  <div className="text-[12px] font-semibold text-[var(--text-primary)]">
                    {title}
                  </div>
                  <p className="text-[11px] text-[var(--text-muted)]">{desc}</p>
                </div>
                <button
                  type="button"
                  role="switch"
                  aria-checked={enabled}
                  aria-label={title}
                  disabled={savingKey === toggle.key}
                  onClick={() => void applySetting(toggle.key, !enabled)}
                  className={[
                    "inline-flex min-h-7 items-center rounded-[var(--radius-badge)] border px-3 text-[11px] font-semibold",
                    enabled
                      ? "border-[var(--accent-border)] bg-[var(--accent)] text-[var(--accent-text)]"
                      : "border-[var(--border-strong-color)] bg-[var(--surface-elevated)] text-[var(--text-secondary)]",
                  ].join(" ")}
                >
                  {enabled ? s.onLabel : s.offLabel}
                </button>
              </div>
            );
          })}
        </div>

        <div className="mt-4 grid gap-4 sm:grid-cols-3">
          <label className="block rounded-[var(--radius-card)] bg-[var(--surface-track)] px-3 py-2.5">
            <span className="flex items-center justify-between gap-2 text-[12px] font-semibold text-[var(--text-primary)]">
              {s.petRoamingSpeedLabel}
              <span className="font-normal tabular-nums text-[var(--text-secondary)]">
                {pet.roamingSpeed.toFixed(2)}×
              </span>
            </span>
            <input
              type="range"
              min={PET_SPEED_MIN}
              max={PET_SPEED_MAX}
              step={0.05}
              value={pet.roamingSpeed}
              aria-label={s.petRoamingSpeedLabel}
              disabled={savingKey === "petRoamingSpeed"}
              onChange={(event) =>
                void applySetting(
                  "petRoamingSpeed",
                  Math.round(Number(event.target.value) * 100) / 100,
                )
              }
              className="mt-2 w-full accent-[var(--accent)]"
            />
            <span className="mt-1 block text-[11px] text-[var(--text-muted)]">
              {s.petRoamingSpeedHint(PET_SPEED_MIN, PET_SPEED_MAX)}
            </span>
          </label>

          <label className="block rounded-[var(--radius-card)] bg-[var(--surface-track)] px-3 py-2.5">
            <span className="flex items-center justify-between gap-2 text-[12px] font-semibold text-[var(--text-primary)]">
              {s.petSurpriseFrequencyLabel}
              <span className="font-normal tabular-nums text-[var(--text-secondary)]">
                {Math.round(pet.surpriseFrequency * 100)}%
              </span>
            </span>
            <input
              type="range"
              min={PET_LEVEL_MIN}
              max={PET_LEVEL_MAX}
              step={0.05}
              value={pet.surpriseFrequency}
              aria-label={s.petSurpriseFrequencyLabel}
              disabled={savingKey === "petSurpriseFrequency"}
              onChange={(event) =>
                void applySetting(
                  "petSurpriseFrequency",
                  Math.round(Number(event.target.value) * 100) / 100,
                )
              }
              className="mt-2 w-full accent-[var(--accent)]"
            />
            <span className="mt-1 block text-[11px] text-[var(--text-muted)]">
              {s.petSurpriseFrequencyHint}
            </span>
          </label>

          <label className="block rounded-[var(--radius-card)] bg-[var(--surface-track)] px-3 py-2.5">
            <span className="flex items-center justify-between gap-2 text-[12px] font-semibold text-[var(--text-primary)]">
              {s.petInteractionIntensityLabel}
              <span className="font-normal tabular-nums text-[var(--text-secondary)]">
                {Math.round(pet.interactionIntensity * 100)}%
              </span>
            </span>
            <input
              type="range"
              min={PET_LEVEL_MIN}
              max={PET_LEVEL_MAX}
              step={0.05}
              value={pet.interactionIntensity}
              aria-label={s.petInteractionIntensityLabel}
              disabled={savingKey === "petInteractionIntensity"}
              onChange={(event) =>
                void applySetting(
                  "petInteractionIntensity",
                  Math.round(Number(event.target.value) * 100) / 100,
                )
              }
              className="mt-2 w-full accent-[var(--accent)]"
            />
            <span className="mt-1 block text-[11px] text-[var(--text-muted)]">
              {s.petInteractionIntensityHint}
            </span>
          </label>
        </div>

        <div className="mt-3 rounded-[var(--radius-card)] bg-[var(--surface-track)] px-3 py-2.5">
          <div className="flex flex-wrap items-center justify-between gap-3">
            <div className="min-w-0">
              <div className="text-[12px] font-semibold text-[var(--text-primary)]">
                {s.petQuietHoursTitle}
              </div>
              <p className="text-[11px] text-[var(--text-muted)]">
                {s.petQuietHoursDesc}
              </p>
            </div>
            <button
              type="button"
              role="switch"
              aria-checked={pet.quietHoursEnabled}
              aria-label={s.petQuietHoursTitle}
              disabled={savingKey === "petQuietHoursEnabled"}
              onClick={() =>
                void applySetting(
                  "petQuietHoursEnabled",
                  !pet.quietHoursEnabled,
                )
              }
              className={[
                "inline-flex min-h-7 items-center rounded-[var(--radius-badge)] border px-3 text-[11px] font-semibold",
                pet.quietHoursEnabled
                  ? "border-[var(--accent-border)] bg-[var(--accent)] text-[var(--accent-text)]"
                  : "border-[var(--border-strong-color)] bg-[var(--surface-elevated)] text-[var(--text-secondary)]",
              ].join(" ")}
            >
              {pet.quietHoursEnabled ? s.onLabel : s.offLabel}
            </button>
          </div>
          <div className="mt-2 grid gap-2 sm:grid-cols-2">
            <label className="text-[11px] text-[var(--text-secondary)]">
              {s.petQuietStartLabel}
              <input
                type="time"
                value={minutesToTimeValue(pet.quietHoursStartMin)}
                aria-label={s.petQuietStartLabel}
                disabled={savingKey === "petQuietHoursStartMin"}
                onChange={(event) => {
                  const minutes = timeValueToMinutes(event.target.value);
                  if (minutes !== null) {
                    void applySetting("petQuietHoursStartMin", minutes);
                  }
                }}
                className="blay-input mt-1 w-full"
              />
            </label>
            <label className="text-[11px] text-[var(--text-secondary)]">
              {s.petQuietEndLabel}
              <input
                type="time"
                value={minutesToTimeValue(pet.quietHoursEndMin)}
                aria-label={s.petQuietEndLabel}
                disabled={savingKey === "petQuietHoursEndMin"}
                onChange={(event) => {
                  const minutes = timeValueToMinutes(event.target.value);
                  if (minutes !== null) {
                    void applySetting("petQuietHoursEndMin", minutes);
                  }
                }}
                className="blay-input mt-1 w-full"
              />
            </label>
          </div>
        </div>

        <div className="mt-3 flex flex-wrap items-center justify-between gap-3 rounded-[var(--radius-card)] bg-[var(--surface-track)] px-3 py-2.5">
          <div className="min-w-0">
            <div className="text-[12px] font-semibold text-[var(--text-primary)]">
              {s.petResetTitle}
            </div>
            <p className="text-[11px] text-[var(--text-muted)]">
              {s.petResetDesc}
            </p>
          </div>
          <div className="flex flex-wrap items-center gap-2">
            <button
              type="button"
              onClick={() => void resetPetPosition()}
              disabled={petResetBusy}
              className="blay-button"
            >
              {petResetBusy ? (
                <LoaderCircle aria-hidden="true" size={13} className="animate-spin" />
              ) : null}
              {s.petResetBtn}
            </button>
            {petResetStatus ? (
              <span
                role={petResetStatus.kind === "error" ? "alert" : "status"}
                className={
                  petResetStatus.kind === "error"
                    ? "text-[11px] text-[var(--danger)]"
                    : "text-[11px] text-[var(--accent)]"
                }
              >
                {petResetStatus.message}
              </span>
            ) : null}
          </div>
        </div>
      </section>

      <section aria-labelledby="wellbeing-settings-heading" className="blay-card p-4 sm:p-5">
        <div className="flex items-center gap-2">
          <HeartPulse aria-hidden="true" size={16} className="text-[var(--accent)]" />
          <h2
            id="wellbeing-settings-heading"
            className="text-[15px] font-semibold text-[var(--text-primary)]"
          >
            {s.wellbeingHeading}
          </h2>
        </div>
        <p className="mt-1 text-[12px] leading-relaxed text-[var(--text-secondary)]">
          {s.wellbeingDesc}
        </p>

        <div className="mt-3 space-y-2.5">
          <div className="flex flex-wrap items-center justify-between gap-3 rounded-[var(--radius-card)] bg-[var(--surface-track)] px-3 py-2.5">
            <div className="min-w-0">
              <div className="text-[12px] font-semibold text-[var(--text-primary)]">
                {s.trackingTitle}
              </div>
              <p className="text-[11px] text-[var(--text-muted)]">
                {s.trackingDesc}
              </p>
            </div>
            <button
              type="button"
              role="switch"
              aria-checked={settings.wellbeing.trackingEnabled}
              aria-label={s.trackingTitle}
              disabled={savingKey === "trackingActivityEnabled"}
              onClick={() =>
                void applySetting(
                  "trackingActivityEnabled",
                  !settings.wellbeing.trackingEnabled,
                )
              }
              className={[
                "inline-flex min-h-7 items-center rounded-[var(--radius-badge)] border px-3 text-[11px] font-semibold",
                settings.wellbeing.trackingEnabled
                  ? "border-[var(--accent-border)] bg-[var(--accent)] text-[var(--accent-text)]"
                  : "border-[var(--border-strong-color)] bg-[var(--surface-elevated)] text-[var(--text-secondary)]",
              ].join(" ")}
            >
              {settings.wellbeing.trackingEnabled ? s.onLabel : s.offLabel}
            </button>
          </div>

          <div className="flex flex-wrap items-center justify-between gap-3 rounded-[var(--radius-card)] bg-[var(--surface-track)] px-3 py-2.5">
            <div className="min-w-0">
              <div className="text-[12px] font-semibold text-[var(--text-primary)]">
                {s.breakRemindersTitle}
              </div>
              <p className="text-[11px] text-[var(--text-muted)]">
                {s.breakRemindersDesc}
              </p>
            </div>
            <button
              type="button"
              role="switch"
              aria-checked={settings.wellbeing.breakNotificationsEnabled}
              aria-label={s.breakRemindersTitle}
              disabled={savingKey === "wellbeingBreakNotifications"}
              onClick={() =>
                void applySetting(
                  "wellbeingBreakNotifications",
                  !settings.wellbeing.breakNotificationsEnabled,
                )
              }
              className={[
                "inline-flex min-h-7 items-center rounded-[var(--radius-badge)] border px-3 text-[11px] font-semibold",
                settings.wellbeing.breakNotificationsEnabled
                  ? "border-[var(--accent-border)] bg-[var(--accent)] text-[var(--accent-text)]"
                  : "border-[var(--border-strong-color)] bg-[var(--surface-elevated)] text-[var(--text-secondary)]",
              ].join(" ")}
            >
              {settings.wellbeing.breakNotificationsEnabled
                ? s.onLabel
                : s.offLabel}
            </button>
          </div>
        </div>

        <div className="mt-3 space-y-1">
          <NumberSettingRow
            id="wellbeing-idle-threshold"
            label={s.wellbeingRows.idleThreshold.label}
            description={s.wellbeingRows.idleThreshold.description}
            min={30}
            max={600}
            value={settings.wellbeing.idleThresholdSec}
            unit={s.unitSec}
            settingKey="wellbeingIdleThresholdSec"
            savingKey={savingKey}
            onApply={applySetting}
          />
          <NumberSettingRow
            id="wellbeing-break-interval"
            label={s.wellbeingRows.breakInterval.label}
            description={s.wellbeingRows.breakInterval.description}
            min={15}
            max={180}
            value={settings.wellbeing.breakIntervalMin}
            unit={s.unitMin}
            settingKey="wellbeingBreakIntervalMin"
            savingKey={savingKey}
            onApply={applySetting}
          />
          <NumberSettingRow
            id="wellbeing-break-duration"
            label={s.wellbeingRows.breakDuration.label}
            description={s.wellbeingRows.breakDuration.description}
            min={2}
            max={30}
            value={settings.wellbeing.breakDurationMin}
            unit={s.unitMin}
            settingKey="wellbeingBreakDurationMin"
            savingKey={savingKey}
            onApply={applySetting}
          />
          <NumberSettingRow
            id="wellbeing-snooze"
            label={s.wellbeingRows.snooze.label}
            description={s.wellbeingRows.snooze.description}
            min={1}
            max={60}
            value={settings.wellbeing.snoozeMin}
            unit={s.unitMin}
            settingKey="wellbeingSnoozeMin"
            savingKey={savingKey}
            onApply={applySetting}
          />
          <NumberSettingRow
            id="wellbeing-daily-target"
            label={s.wellbeingRows.dailyTarget.label}
            description={s.wellbeingRows.dailyTarget.description}
            min={30}
            max={960}
            value={settings.wellbeing.dailyTargetMin}
            unit={s.unitMin}
            settingKey="wellbeingDailyTargetMin"
            savingKey={savingKey}
            onApply={applySetting}
          />
        </div>

        <label className="mt-4 block rounded-[var(--radius-card)] bg-[var(--surface-track)] px-3 py-2.5">
          <span className="flex items-center justify-between gap-2 text-[12px] font-semibold text-[var(--text-primary)]">
            {s.relaxVolumeLabel}
            <span className="font-normal tabular-nums text-[var(--text-secondary)]">
              {Math.round(settings.wellbeing.relaxVolume * 100)}%
            </span>
          </span>
          <input
            type="range"
            min={0}
            max={100}
            step={1}
            value={Math.round(settings.wellbeing.relaxVolume * 100)}
            aria-label={s.relaxVolumeLabel}
            disabled={savingKey === "relaxVolume"}
            onChange={(event) =>
              void applySetting("relaxVolume", Number(event.target.value) / 100)
            }
            className="mt-2 w-full accent-[var(--accent)]"
          />
          <span className="mt-1 block text-[11px] text-[var(--text-muted)]">
            {s.relaxVolumeHint}
          </span>
        </label>
      </section>

      <section aria-labelledby="system-heading" className="blay-card p-4 sm:p-5">
        <div className="flex items-center gap-2">
          <BellRing aria-hidden="true" size={16} className="text-[var(--accent)]" />
          <h2
            id="system-heading"
            className="text-[15px] font-semibold text-[var(--text-primary)]"
          >
            {s.systemHeading}
          </h2>
        </div>

        <div className="mt-3 space-y-3">
          <div className="flex flex-wrap items-center justify-between gap-3 rounded-[var(--radius-card)] bg-[var(--surface-track)] px-3 py-2.5">
            <div className="min-w-0">
              <div className="text-[12px] font-semibold text-[var(--text-primary)]">
                {s.launchAtStartupTitle}
              </div>
              <p className="text-[11px] text-[var(--text-muted)]">
                {s.launchAtStartupDesc}
              </p>
            </div>
            <button
              type="button"
              role="switch"
              aria-checked={settings.launchAtStartup}
              aria-label={s.launchAtStartupTitle}
              disabled={savingKey === "launchAtStartup"}
              onClick={() =>
                void applySetting("launchAtStartup", !settings.launchAtStartup)
              }
              className={[
                "inline-flex min-h-7 items-center rounded-[var(--radius-badge)] border px-3 text-[11px] font-semibold",
                settings.launchAtStartup
                  ? "border-[var(--accent-border)] bg-[var(--accent)] text-[var(--accent-text)]"
                  : "border-[var(--border-strong-color)] bg-[var(--surface-elevated)] text-[var(--text-secondary)]",
              ].join(" ")}
            >
              {settings.launchAtStartup ? s.onLabel : s.offLabel}
            </button>
          </div>

          <div className="flex flex-wrap items-center justify-between gap-3 rounded-[var(--radius-card)] bg-[var(--surface-track)] px-3 py-2.5">
            <div className="min-w-0">
              <div className="text-[12px] font-semibold text-[var(--text-primary)]">
                {s.notificationsTitle}
              </div>
              <p className="text-[11px] text-[var(--text-muted)]">
                {s.notificationsDesc}
              </p>
            </div>
            <button
              type="button"
              role="switch"
              aria-checked={settings.notificationsEnabled}
              aria-label={s.notificationsTitle}
              disabled={savingKey === "notificationsEnabled"}
              onClick={() =>
                void applySetting(
                  "notificationsEnabled",
                  !settings.notificationsEnabled,
                )
              }
              className={[
                "inline-flex min-h-7 items-center rounded-[var(--radius-badge)] border px-3 text-[11px] font-semibold",
                settings.notificationsEnabled
                  ? "border-[var(--accent-border)] bg-[var(--accent)] text-[var(--accent-text)]"
                  : "border-[var(--border-strong-color)] bg-[var(--surface-elevated)] text-[var(--text-secondary)]",
              ].join(" ")}
            >
              {settings.notificationsEnabled ? s.onLabel : s.offLabel}
            </button>
          </div>
        </div>

        <form onSubmit={(event) => void sendTestNotification(event)} className="mt-4">
          <h3 className="text-[12px] font-semibold text-[var(--text-primary)]">
            {s.testNotifyHeading}
          </h3>
          {notificationCapability && !notificationCapability.available ? (
            <p className="mt-1 text-[11px] text-[var(--text-muted)]">
              {s.testNotifyUnavailable(
                notificationCapability.reason
                  ? reasonLabel(notificationCapability.reason, language)
                  : "N/A",
              )}
            </p>
          ) : null}
          <div className="mt-2 grid gap-2 sm:grid-cols-2">
            <label className="text-[11px] text-[var(--text-secondary)]">
              {s.testNotifyTitleLabel}
              <input
                type="text"
                value={notifyTitle}
                maxLength={120}
                onChange={(event) => setNotifyTitle(event.target.value)}
                className="blay-input mt-1 w-full"
              />
            </label>
            <label className="text-[11px] text-[var(--text-secondary)]">
              {s.testNotifyBodyLabel}
              <input
                type="text"
                value={notifyBody}
                maxLength={500}
                onChange={(event) => setNotifyBody(event.target.value)}
                className="blay-input mt-1 w-full"
              />
            </label>
          </div>
          <div className="mt-2 flex flex-wrap items-center gap-2">
            <button
              type="submit"
              disabled={notifyBusy}
              className="blay-button blay-button-primary"
            >
              {notifyBusy ? (
                <LoaderCircle aria-hidden="true" size={13} className="animate-spin" />
              ) : null}
              {s.testNotifyBtn}
            </button>
            {notifyStatus ? (
              <span
                role={notifyStatus.kind === "error" ? "alert" : "status"}
                className={
                  notifyStatus.kind === "error"
                    ? "text-[11px] text-[var(--danger)]"
                    : "text-[11px] text-[var(--accent)]"
                }
              >
                {notifyStatus.message}
              </span>
            ) : null}
          </div>
        </form>
      </section>

      <DataControls onSettingsRestored={onSettingsRestored} />

      <details className="blay-card p-4 sm:p-5">
        <summary className="flex cursor-pointer list-none items-center justify-between gap-2 text-[13px] font-semibold text-[var(--text-primary)]">
          <span className="flex items-center gap-2">
            <Settings2 aria-hidden="true" size={15} className="text-[var(--accent)]" />
            {s.advancedSummary}
          </span>
          <span className="text-[11px] font-normal text-[var(--text-muted)]">
            {s.advancedHint}
          </span>
        </summary>

        <div className="mt-4 space-y-6 border-t border-[var(--border-strong-color)] pt-4">
          <section aria-labelledby="polling-heading">
            <div className="flex items-center gap-2">
              <Timer aria-hidden="true" size={15} className="text-[var(--accent)]" />
              <h3
                id="polling-heading"
                className="text-[14px] font-semibold text-[var(--text-primary)]"
              >
                {s.pollingHeading}
              </h3>
            </div>
            <p className="mt-1 text-[12px] leading-relaxed text-[var(--text-secondary)]">
              {s.pollingDesc}
            </p>
            <div className="mt-3 space-y-1">
              {INTERVAL_ROWS.map((row) => (
                <NumberSettingRow
                  key={row.id}
                  id={row.id}
                  label={s.pollingRows[row.copyKey].label}
                  description={s.pollingRows[row.copyKey].description}
                  min={row.min}
                  max={row.max}
                  value={settings.polling[row.field]}
                  unit={s.unitSec}
                  settingKey={row.key}
                  savingKey={savingKey}
                  onApply={applySetting}
                />
              ))}
            </div>
          </section>

          <section aria-labelledby="retention-heading" className="blay-rule-top pt-4">
            <h3
              id="retention-heading"
              className="text-[14px] font-semibold text-[var(--text-primary)]"
            >
              {s.retentionHeading}
            </h3>
            <p className="mt-1 text-[12px] leading-relaxed text-[var(--text-secondary)]">
              {s.retentionDesc}
            </p>
            <div className="mt-3 space-y-1">
              {RETENTION_ROWS.map((row) => (
                <NumberSettingRow
                  key={row.id}
                  id={row.id}
                  label={s.retentionRows[row.copyKey].label}
                  description={s.retentionRows[row.copyKey].description}
                  min={1}
                  max={3650}
                  value={settings.retention[row.field]}
                  unit={s.unitDays}
                  settingKey={row.key}
                  savingKey={savingKey}
                  onApply={applySetting}
                />
              ))}
            </div>
          </section>

          <section aria-labelledby="capabilities-heading" className="blay-rule-top pt-4">
            <div className="flex items-center gap-2">
              <Info aria-hidden="true" size={15} className="text-[var(--accent)]" />
              <h3
                id="capabilities-heading"
                className="text-[14px] font-semibold text-[var(--text-primary)]"
              >
                {s.capabilitiesHeading}
              </h3>
            </div>
            <p className="mt-1 text-[12px] text-[var(--text-secondary)]">
              {s.capabilitiesDesc}
            </p>
            <ul className="mt-3 grid gap-1.5 sm:grid-cols-2">
              {capabilities.map((capability) => (
                <li
                  key={capability.id}
                  className="flex items-center justify-between gap-3 rounded-[var(--radius-button)] bg-[var(--surface-track)] px-2.5 py-1.5 text-[11px]"
                >
                  <span className="text-[var(--text-primary)]">
                    {capabilityLabel(capability.id, language)}
                  </span>
                  <span
                    className={
                      capability.available
                        ? "font-semibold text-[var(--accent)]"
                        : "text-[var(--text-muted)]"
                    }
                  >
                    {capability.available
                      ? s.capAvailable
                      : `N/A${capability.reason ? ` · ${reasonLabel(capability.reason, language)}` : ""}`}
                  </span>
                </li>
              ))}
            </ul>
          </section>

          <section aria-labelledby="environment-heading" className="blay-rule-top pt-4">
            <h3
              id="environment-heading"
              className="text-[14px] font-semibold text-[var(--text-primary)]"
            >
              {s.environmentHeading}
            </h3>
            {environmentNotes.length > 0 ? (
              <ul className="mt-2 list-disc space-y-1 pl-5 text-[12px] leading-relaxed text-[var(--text-secondary)]">
                {environmentNotes.map((note) => (
                  <li key={note}>{note}</li>
                ))}
              </ul>
            ) : (
              <p className="mt-2 text-[12px] text-[var(--text-secondary)]">
                {s.environmentEmpty}
              </p>
            )}
            <p className="mt-2 text-[11px] text-[var(--text-muted)]">
              {s.windowPositioningLine(windowPositioningSupported)}
            </p>
            {monitors.length > 0 ? (
              <ul className="mt-2 space-y-1">
                {monitors.map((monitor, index) => (
                  <li
                    key={`${monitor.name ?? "monitor"}-${monitor.x}-${monitor.y}-${index}`}
                    className="text-[11px] text-[var(--text-secondary)]"
                  >
                    {monitor.name ?? "Display"} · {monitor.width}×{monitor.height}{" "}
                    px ({monitor.x}, {monitor.y}) · {monitor.scaleFactor}×
                    {monitor.isPrimary ? " · primary" : ""}
                  </li>
                ))}
              </ul>
            ) : null}
          </section>
        </div>
      </details>

      <section aria-labelledby="application-heading" className="blay-card p-4 sm:p-5">
        <h2
          id="application-heading"
          className="text-[15px] font-semibold text-[var(--text-primary)]"
        >
          {s.quitHeading}
        </h2>
        <p className="mt-1 text-[12px] leading-relaxed text-[var(--text-secondary)]">
          {s.quitDesc}
        </p>
        <button type="button" onClick={quit} className="blay-button mt-3">
          {s.quitBtn}
        </button>
      </section>
    </div>
  );
}
