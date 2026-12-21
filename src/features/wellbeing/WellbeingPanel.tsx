import {
  Activity,
  Bell,
  BellOff,
  Brain,
  CalendarDays,
  Clock3,
  Coffee,
  EyeOff,
  Flame,
  History,
  LoaderCircle,
  Moon,
  Play,
  ShieldAlert,
  Square,
  Sun,
  Target,
  Trash2,
  X,
} from "lucide-react";
import { useState, type ReactNode } from "react";
import { NumberSettingRow } from "../../components/ui/NumberSettingRow";
import type { WellbeingController } from "../../hooks/useWellbeing";
import { useLocale } from "../../i18n/LocaleProvider";
import type { Messages } from "../../i18n/messages";
import type {
  DailyStatisticsDto,
  HealthEvaluationDto,
  HourlyActivityDto,
  Language,
  NotificationAction,
  NotificationRecordDto,
  SettingKey,
  SettingsDto,
  WellbeingStateDto,
} from "../../lib/ipc/types";
import { InsightCards } from "../health/InsightCards";
import {
  formatCountdown,
  formatDayKeyShort,
  formatHoursMinutes,
  formatTimeOfDay,
  notificationActionLabel,
  notificationKindLabel,
  ratioPercent,
  wellbeingStateLabel,
} from "../../lib/wellbeing";

interface WellbeingPanelProps {
  controller: WellbeingController;
  settings: SettingsDto;
  savingKey: SettingKey | null;
  applySetting: (key: SettingKey, value: unknown) => Promise<boolean>;
  health: HealthEvaluationDto | null;
  healthLoading: boolean;
  healthError: string | null;
}

const STATE_STYLES: Record<WellbeingStateDto["state"], string> = {
  active:
    "border-[var(--accent-border)] bg-[var(--accent-soft)] text-[var(--accent)]",
  idle: "border-[var(--border-strong-color)] bg-[var(--surface-track)] text-[var(--text-secondary)]",
  locked: "border-[var(--warn)] bg-[var(--warn-soft)] text-[var(--warn)]",
  asleep: "border-[var(--warn)] bg-[var(--warn-soft)] text-[var(--warn)]",
  paused:
    "border-[var(--border-strong-color)] bg-[var(--surface-track)] text-[var(--text-secondary)]",
  initializing:
    "border-[var(--border-strong-color)] bg-[var(--surface-track)] text-[var(--text-muted)]",
};

const STATE_ICONS: Record<WellbeingStateDto["state"], ReactNode> = {
  active: <Sun aria-hidden="true" size={12} />,
  idle: <Moon aria-hidden="true" size={12} />,
  locked: <EyeOff aria-hidden="true" size={12} />,
  asleep: <Moon aria-hidden="true" size={12} />,
  paused: <Clock3 aria-hidden="true" size={12} />,
  initializing: <LoaderCircle aria-hidden="true" size={12} />,
};

function StatTile({
  label,
  value,
  detail,
  accent = false,
}: {
  label: string;
  value: string;
  detail?: string;
  accent?: boolean;
}) {
  return (
    <div className="min-w-0 rounded-[var(--radius-button)] bg-[var(--surface-track)] px-2.5 py-2">
      <div className="text-[10px] font-semibold uppercase tracking-[0.08em] text-[var(--text-muted)]">
        {label}
      </div>
      <div
        className={[
          "mt-0.5 truncate text-[14px] font-bold tabular-nums",
          accent ? "text-[var(--accent)]" : "text-[var(--text-primary)]",
        ].join(" ")}
      >
        {value}
      </div>
      {detail ? (
        <div className="truncate text-[10px] text-[var(--text-muted)]">
          {detail}
        </div>
      ) : null}
    </div>
  );
}

function HourlyTimeline({
  hourly,
  language,
  messages,
}: {
  hourly: HourlyActivityDto[];
  language: Language;
  messages: Messages;
}) {
  const w = messages.wellbeing;
  const width = 520;
  const height = 176;
  const padX = 10;
  const baseline = 138;
  const chartHeight = 106;
  const buckets = Array.from({ length: 24 }, (_, hour) => {
    const bucket = hourly.find((item) => item.hour === hour);
    return {
      hour,
      activeSeconds: bucket?.activeSeconds ?? 0,
      idleSeconds: bucket?.idleSeconds ?? 0,
      lockedSeconds: bucket?.lockedSeconds ?? 0,
    };
  });
  const totals = buckets.map(
    (bucket) =>
      bucket.activeSeconds + bucket.idleSeconds + bucket.lockedSeconds,
  );
  const max = Math.max(1, ...totals);
  const hasActivity = totals.some((total) => total > 0);
  const slot = (width - padX * 2) / 24;
  const barWidth = Math.max(4, slot * 0.62);

  return (
    <div>
      <svg
        viewBox={`0 0 ${width} ${height}`}
        preserveAspectRatio="none"
        role="img"
        aria-label={w.hourlyAria}
        className="h-44 w-full"
      >
        <line
          x1={padX}
          y1={baseline}
          x2={width - padX}
          y2={baseline}
          stroke="var(--text-muted)"
          strokeOpacity="0.25"
          strokeWidth="1"
        />
        {[0.5, 1].map((fraction) => (
          <line
            key={fraction}
            x1={padX}
            y1={baseline - chartHeight * fraction}
            x2={width - padX}
            y2={baseline - chartHeight * fraction}
            stroke="var(--text-muted)"
            strokeOpacity="0.12"
            strokeDasharray="3 5"
            strokeWidth="1"
          />
        ))}
        {buckets.map((bucket, index) => {
          const total = totals[index];
          const x = padX + index * slot + (slot - barWidth) / 2;
          const scale = total > 0 ? total / max : 0;
          const activeHeight =
            (bucket.activeSeconds / max) * chartHeight * (scale > 0 ? 1 : 0);
          const idleHeight = (bucket.idleSeconds / max) * chartHeight;
          const lockedHeight = (bucket.lockedSeconds / max) * chartHeight;
          const activeY = baseline - activeHeight;
          const idleY = activeY - idleHeight;
          const lockedY = idleY - lockedHeight;
          return (
            <g key={bucket.hour}>
              <title>
                {`${String(bucket.hour).padStart(2, "0")}:00 — ${w.legendActive} ${formatHoursMinutes(bucket.activeSeconds, language)}, ${w.legendIdle} ${formatHoursMinutes(bucket.idleSeconds, language)}, ${w.legendLocked} ${formatHoursMinutes(bucket.lockedSeconds, language)}`}
              </title>
              {activeHeight > 0 ? (
                <rect
                  x={x}
                  y={activeY}
                  width={barWidth}
                  height={activeHeight}
                  rx="2"
                  fill="var(--accent)"
                />
              ) : null}
              {idleHeight > 0 ? (
                <rect
                  x={x}
                  y={idleY}
                  width={barWidth}
                  height={idleHeight}
                  rx="2"
                  fill="var(--secondary)"
                  fillOpacity="0.75"
                />
              ) : null}
              {lockedHeight > 0 ? (
                <rect
                  x={x}
                  y={lockedY}
                  width={barWidth}
                  height={lockedHeight}
                  rx="2"
                  fill="var(--warn)"
                  fillOpacity="0.55"
                />
              ) : null}
              {index % 3 === 0 ? (
                <text
                  x={x + barWidth / 2}
                  y={height - 16}
                  textAnchor="middle"
                  fontSize="10"
                  fill="var(--text-muted)"
                >
                  {String(bucket.hour).padStart(2, "0")}
                </text>
              ) : null}
            </g>
          );
        })}
      </svg>
      {!hasActivity ? (
        <p className="mt-1 text-[11px] text-[var(--text-muted)]">
          {w.hourlyEmpty}
        </p>
      ) : null}
    </div>
  );
}

function WeeklyChart({
  weekly,
  dailyTargetSecs,
  language,
  localeTag,
  messages,
}: {
  weekly: DailyStatisticsDto[];
  dailyTargetSecs: number;
  language: Language;
  localeTag: string;
  messages: Messages;
}) {
  const w = messages.wellbeing;
  const width = 560;
  const height = 200;
  const padX = 14;
  const baseline = 156;
  const chartHeight = 126;
  const max = Math.max(
    1,
    dailyTargetSecs,
    ...weekly.map((day) => Math.max(day.activeSeconds, day.focusSeconds)),
  );
  const slot = (width - padX * 2) / Math.max(1, weekly.length);
  const barWidth = Math.min(24, slot * 0.24);
  const targetY = baseline - (dailyTargetSecs / max) * chartHeight;

  if (weekly.length === 0) {
    return (
      <p className="text-[12px] text-[var(--text-muted)]">{w.weeklyEmpty}</p>
    );
  }

  return (
    <div>
      <svg
        viewBox={`0 0 ${width} ${height}`}
        role="img"
        aria-label={w.weeklyHeading}
        className="h-52 w-full"
      >
        <line
          x1={padX}
          y1={baseline}
          x2={width - padX}
          y2={baseline}
          stroke="var(--text-muted)"
          strokeOpacity="0.25"
          strokeWidth="1"
        />
        {dailyTargetSecs > 0 ? (
          <>
            <line
              x1={padX}
              y1={targetY}
              x2={width - padX}
              y2={targetY}
              stroke="var(--warn)"
              strokeOpacity="0.65"
              strokeDasharray="5 4"
              strokeWidth="1.2"
            />
            <text
              x={width - padX}
              y={Math.max(12, targetY - 5)}
              textAnchor="end"
              fontSize="10"
              fill="var(--warn)"
            >
              {w.weeklyTargetLine(formatHoursMinutes(dailyTargetSecs, language))}
            </text>
          </>
        ) : null}
        {weekly.map((day, index) => {
          const center = padX + index * slot + slot / 2;
          const activeHeight = (day.activeSeconds / max) * chartHeight;
          const focusHeight = (day.focusSeconds / max) * chartHeight;
          return (
            <g key={day.dayKey}>
              <title>
                {`${day.dayKey} — ${w.legendActive} ${formatHoursMinutes(day.activeSeconds, language)}, ${w.legendFocus} ${formatHoursMinutes(day.focusSeconds, language)}, ${w.breaksTile} ${day.breaksCompleted}`}
              </title>
              <rect
                x={center - barWidth - 2}
                y={baseline - activeHeight}
                width={barWidth}
                height={activeHeight}
                rx="3"
                fill="var(--accent)"
              />
              <rect
                x={center + 2}
                y={baseline - focusHeight}
                width={barWidth}
                height={focusHeight}
                rx="3"
                fill="var(--secondary)"
                fillOpacity="0.8"
              />
              <text
                x={center}
                y={baseline + 17}
                textAnchor="middle"
                fontSize="10"
                fontWeight="600"
                fill="var(--text-secondary)"
              >
                {formatDayKeyShort(day.dayKey, localeTag)}
              </text>
              <text
                x={center}
                y={baseline + 31}
                textAnchor="middle"
                fontSize="9"
                fill="var(--text-muted)"
              >
                {formatHoursMinutes(day.activeSeconds, language)}
              </text>
            </g>
          );
        })}
      </svg>
      <div className="mt-1 flex flex-wrap gap-3 text-[10px] text-[var(--text-muted)]">
        <span className="inline-flex items-center gap-1.5">
          <span className="h-2 w-2 rounded-full bg-[var(--accent)]" />
          {w.legendActive}
        </span>
        <span className="inline-flex items-center gap-1.5">
          <span className="h-2 w-2 rounded-full bg-[var(--secondary)]" />
          {w.legendFocus}
        </span>
        <span className="inline-flex items-center gap-1.5">
          <span className="h-2 w-2 rounded-full bg-[var(--warn)]" />
          {w.legendTarget}
        </span>
      </div>
    </div>
  );
}

function actionTone(action: NotificationAction): string {
  switch (action) {
    case "shown":
      return "text-[var(--accent)]";
    case "snoozed":
      return "text-[var(--warn)]";
    case "dismissed":
      return "text-[var(--text-muted)]";
    case "opened_relax":
      return "text-[var(--secondary)]";
  }
}

function NotificationHistory({
  notifications,
  language,
  localeTag,
  messages,
}: {
  notifications: NotificationRecordDto[];
  language: Language;
  localeTag: string;
  messages: Messages;
}) {
  if (notifications.length === 0) {
    return (
      <p className="rounded-[var(--radius-button)] bg-[var(--surface-track)] px-3 py-2.5 text-[12px] text-[var(--text-muted)]">
        {messages.wellbeing.notificationsEmpty}
      </p>
    );
  }
  return (
    <ul className="divide-y divide-[var(--border-strong-color)]">
      {notifications.map((record) => (
        <li
          key={record.id}
          className="flex flex-wrap items-center justify-between gap-x-3 gap-y-1 py-2 first:pt-0 last:pb-0"
        >
          <div className="min-w-0">
            <div className="text-[12px] font-medium text-[var(--text-primary)]">
              {notificationKindLabel(record.kind, language)}
            </div>
            <div className="text-[10px] text-[var(--text-muted)]">
              {new Date(record.ts * 1000).toLocaleString(localeTag, {
                month: "short",
                day: "numeric",
                hour: "2-digit",
                minute: "2-digit",
              })}
              {record.snoozeUntil
                ? ` · ${formatTimeOfDay(record.snoozeUntil, localeTag)}`
                : ""}
            </div>
          </div>
          <span
            className={[
              "text-[11px] font-semibold",
              actionTone(record.action),
            ].join(" ")}
          >
            {notificationActionLabel(record.action, language)}
          </span>
        </li>
      ))}
    </ul>
  );
}

export function WellbeingPanel({
  controller,
  settings,
  savingKey,
  applySetting,
  health,
  healthLoading,
  healthError,
}: WellbeingPanelProps) {
  const { language, localeTag, messages } = useLocale();
  const w = messages.wellbeing;
  const s = messages.settings;
  const { wellbeing, busy, error, clearError, startBreak, snooze, dismiss } =
    controller;
  const [confirmingDelete, setConfirmingDelete] = useState(false);

  const targetSecs = settings.wellbeing.dailyTargetMin * 60;
  const today = wellbeing.today;
  const progress = ratioPercent(today.activeSeconds, targetSecs);
  const trackingEnabled = settings.wellbeing.trackingEnabled;
  const remindersEnabled =
    settings.wellbeing.breakNotificationsEnabled &&
    settings.notificationsEnabled;
  const schedule = wellbeing.breakSchedule;
  const remainingToReminder = Math.max(
    0,
    schedule.intervalSecs - schedule.activeSinceResetSecs,
  );
  const scheduleProgress = ratioPercent(
    schedule.activeSinceResetSecs,
    schedule.intervalSecs,
  );
  const snoozedUntil =
    schedule.snoozedUntil !== null &&
    schedule.snoozedUntil * 1000 > Date.now()
      ? schedule.snoozedUntil
      : null;
  const weeklyTotals = wellbeing.weekly.reduce(
    (totals, day) => ({
      active: totals.active + day.activeSeconds,
      focus: totals.focus + day.focusSeconds,
      breaks: totals.breaks + day.breaksCompleted,
    }),
    { active: 0, focus: 0, breaks: 0 },
  );

  const confirmDelete = async () => {
    const ok = await controller.deleteHistory();
    if (ok) setConfirmingDelete(false);
  };

  return (
    <div className="space-y-4">
      <header className="flex flex-wrap items-end justify-between gap-3">
        <div>
          <div className="inline-flex items-center gap-1.5 text-[11px] font-semibold uppercase tracking-[0.14em] text-[var(--accent)]">
            <Brain aria-hidden="true" size={13} />
            {w.eyebrow}
          </div>
          <h2
            id="wellbeing-heading"
            className="mt-1 text-xl font-bold tracking-tight text-[var(--text-primary)]"
          >
            {w.heading}
          </h2>
          <p className="mt-1 max-w-2xl text-[12px] leading-relaxed text-[var(--text-secondary)]">
            {w.subtitle}
          </p>
        </div>
        <span
          className={[
            "inline-flex items-center gap-1.5 rounded-[var(--radius-badge)] border px-2.5 py-1 text-[11px] font-semibold",
            STATE_STYLES[wellbeing.state],
          ].join(" ")}
          data-wellbeing-state={wellbeing.state}
        >
          {STATE_ICONS[wellbeing.state]}
          {wellbeingStateLabel(wellbeing.state, language)}
        </span>
      </header>

      {!trackingEnabled ? (
        <div
          role="status"
          className="flex items-start gap-2 rounded-[var(--radius-card)] border border-[var(--warn)] bg-[var(--warn-soft)] px-3 py-2.5 text-[12px] text-[var(--text-primary)]"
        >
          <ShieldAlert
            aria-hidden="true"
            size={15}
            className="mt-0.5 shrink-0 text-[var(--warn)]"
          />
          <span>{w.trackingOffNotice}</span>
        </div>
      ) : null}

      {error ? (
        <div
          role="alert"
          className="flex items-start justify-between gap-3 rounded-[var(--radius-card)] border border-[var(--danger)] bg-[var(--danger-soft)] px-3 py-2 text-[12px] text-[var(--text-primary)]"
        >
          <span>{error}</span>
          <button
            type="button"
            aria-label={w.dismissError}
            onClick={clearError}
            className="rounded p-0.5 text-[var(--text-secondary)] hover:text-[var(--text-primary)]"
          >
            <X aria-hidden="true" size={14} />
          </button>
        </div>
      ) : null}

      <InsightCards
        evaluation={health?.evaluation ?? null}
        loading={healthLoading}
        error={healthError}
        title={messages.health.insightsWellbeingTitle}
        headingId="wellbeing-insight-heading"
        filterDimensions={["wellbeing"]}
        emptyMessage={messages.health.insightsWellbeingEmpty}
      />

      <div className="grid gap-4 lg:grid-cols-3">
        <section
          aria-labelledby="screen-time-heading"
          className="blay-card p-4 sm:p-5 lg:col-span-2"
        >
          <div className="flex flex-wrap items-start justify-between gap-2">
            <div className="flex items-center gap-2">
              <Activity
                aria-hidden="true"
                size={16}
                className="text-[var(--accent)]"
              />
              <h3
                id="screen-time-heading"
                className="text-[14px] font-semibold text-[var(--text-primary)]"
              >
                {w.screenTimeHeading}
              </h3>
            </div>
            <span className="text-[11px] text-[var(--text-muted)]">
              {today.dayKey}
            </span>
          </div>

          <div className="mt-3 flex flex-wrap items-end justify-between gap-2">
            <div>
              <div className="text-[32px] font-bold leading-none tracking-tight tabular-nums text-[var(--text-primary)]">
                {formatHoursMinutes(today.activeSeconds, language)}
              </div>
              <p className="mt-1.5 text-[11px] text-[var(--text-secondary)]">
                {w.ofTarget(formatHoursMinutes(targetSecs, language))} ·{" "}
                <span className="font-semibold text-[var(--accent)]">
                  {progress}%
                </span>
              </p>
            </div>
            <span
              className={[
                "inline-flex items-center gap-1.5 rounded-[var(--radius-badge)] px-2 py-1 text-[10px] font-semibold",
                progress >= 100
                  ? "bg-[var(--warn-soft)] text-[var(--warn)]"
                  : "bg-[var(--accent-soft)] text-[var(--accent)]",
              ].join(" ")}
            >
              <Target aria-hidden="true" size={11} />
              {progress >= 100 ? w.targetReached : w.inProgress}
            </span>
          </div>

          <div
            role="progressbar"
            aria-label={w.dailyTargetProgressAria}
            aria-valuemin={0}
            aria-valuemax={100}
            aria-valuenow={progress}
            aria-valuetext={`${formatHoursMinutes(today.activeSeconds, language)} / ${formatHoursMinutes(targetSecs, language)}`}
            className="mt-3 h-2 w-full overflow-hidden rounded-[var(--radius-badge)] bg-[var(--surface-track)]"
          >
            <div
              className="h-full rounded-[var(--radius-badge)] bg-[var(--accent)] transition-[width] duration-300"
              style={{ width: `${progress}%` }}
            />
          </div>

          <div className="mt-4 grid grid-cols-2 gap-2 sm:grid-cols-4">
            <StatTile
              label={w.activeTile}
              value={formatHoursMinutes(today.activeSeconds, language)}
              accent
            />
            <StatTile
              label={w.idleTile}
              value={formatHoursMinutes(today.idleSeconds, language)}
            />
            <StatTile
              label={w.lockedTile}
              value={formatHoursMinutes(today.lockedSeconds, language)}
            />
            <StatTile
              label={w.breaksTile}
              value={`${today.breaksCompleted}`}
              detail={w.inRelaxDetail(
                formatHoursMinutes(today.breakSeconds, language),
              )}
            />
          </div>

          <div className="mt-4 border-t border-[var(--border-strong-color)] pt-2">
            <NumberSettingRow
              id="wellbeing-target-setting"
              label={w.dailyTargetLabel}
              description={w.dailyTargetDesc}
              min={30}
              max={960}
              value={settings.wellbeing.dailyTargetMin}
              unit={w.unitMin}
              settingKey="wellbeingDailyTargetMin"
              savingKey={savingKey}
              onApply={applySetting}
            />
          </div>
        </section>

        <section
          aria-labelledby="focus-heading"
          className="blay-card flex flex-col p-4 sm:p-5"
        >
          <div className="flex items-center gap-2">
            <Flame
              aria-hidden="true"
              size={16}
              className="text-[var(--accent)]"
            />
            <h3
              id="focus-heading"
              className="text-[14px] font-semibold text-[var(--text-primary)]"
            >
              {w.focusHeading}
            </h3>
          </div>
          <p className="mt-1 text-[11px] leading-snug text-[var(--text-secondary)]">
            {w.focusSubtitle}
          </p>
          <div className="mt-4 flex flex-1 flex-col justify-between gap-3">
            <div>
              <div className="text-[28px] font-bold leading-none tabular-nums tracking-tight text-[var(--text-primary)]">
                {formatCountdown(wellbeing.focus.activeSeconds)}
              </div>
              <p className="mt-1.5 text-[11px] text-[var(--text-muted)]">
                {wellbeing.focus.active
                  ? w.focusStartedAt(
                      wellbeing.focus.startedAt
                        ? formatTimeOfDay(wellbeing.focus.startedAt, localeTag)
                        : "—",
                      formatHoursMinutes(today.focusSeconds, language),
                    )
                  : w.focusToday(
                      formatHoursMinutes(today.focusSeconds, language),
                    )}
              </p>
            </div>
            {wellbeing.focus.active ? (
              <button
                type="button"
                onClick={() => void controller.focusStop()}
                disabled={busy !== null}
                className="blay-button w-full"
              >
                {busy === "focusStop" ? (
                  <LoaderCircle
                    aria-hidden="true"
                    size={13}
                    className="animate-spin"
                  />
                ) : (
                  <Square aria-hidden="true" size={12} />
                )}
                {w.focusStop}
              </button>
            ) : (
              <button
                type="button"
                onClick={() => void controller.focusStart()}
                disabled={busy !== null}
                className="blay-button blay-button-primary w-full"
              >
                {busy === "focusStart" ? (
                  <LoaderCircle
                    aria-hidden="true"
                    size={13}
                    className="animate-spin"
                  />
                ) : (
                  <Play aria-hidden="true" size={13} />
                )}
                {w.focusStart}
              </button>
            )}
          </div>
        </section>

        <section
          aria-labelledby="break-heading"
          className="blay-card p-4 sm:p-5 lg:col-span-3"
        >
          <div className="flex flex-wrap items-start justify-between gap-3">
            <div className="flex items-center gap-2">
              <Coffee
                aria-hidden="true"
                size={16}
                className="text-[var(--accent)]"
              />
              <div>
                <h3
                  id="break-heading"
                  className="text-[14px] font-semibold text-[var(--text-primary)]"
                >
                  {w.breakHeading}
                </h3>
                <p className="text-[11px] text-[var(--text-muted)]">
                  {w.breakSubtitle(
                    settings.wellbeing.breakIntervalMin,
                    settings.wellbeing.breakDurationMin,
                  )}
                </p>
              </div>
            </div>
            <div className="flex flex-wrap items-center gap-2">
              {schedule.reminderPending ? (
                <span className="blay-badge">
                  <Bell aria-hidden="true" size={11} />
                  {w.breakReady}
                </span>
              ) : snoozedUntil ? (
                <span className="inline-flex items-center gap-1.5 rounded-[var(--radius-badge)] border border-[var(--border-strong-color)] bg-[var(--surface-track)] px-2.5 py-1 text-[11px] font-semibold text-[var(--text-secondary)]">
                  <Clock3 aria-hidden="true" size={11} />
                  {w.snoozedUntil(formatTimeOfDay(snoozedUntil, localeTag))}
                </span>
              ) : (
                <span className="text-[11px] text-[var(--text-muted)]">
                  {w.nextReminderIn(formatCountdown(remainingToReminder))}
                </span>
              )}
              <button
                type="button"
                onClick={() => void startBreak()}
                disabled={busy !== null}
                className="blay-button blay-button-primary"
              >
                {busy === "startBreak" ? (
                  <LoaderCircle
                    aria-hidden="true"
                    size={13}
                    className="animate-spin"
                  />
                ) : (
                  <Coffee aria-hidden="true" size={13} />
                )}
                {w.startBreak}
              </button>
            </div>
          </div>

          <div
            role="progressbar"
            aria-label={w.breakHeading}
            aria-valuemin={0}
            aria-valuemax={100}
            aria-valuenow={scheduleProgress}
            className="mt-3 h-1.5 w-full overflow-hidden rounded-[var(--radius-badge)] bg-[var(--surface-track)]"
          >
            <div
              className="h-full rounded-[var(--radius-badge)] bg-[var(--secondary)] transition-[width] duration-300"
              style={{ width: `${scheduleProgress}%` }}
            />
          </div>

          {schedule.reminderPending ? (
            <div className="mt-3 flex flex-wrap items-center justify-between gap-3 rounded-[var(--radius-card)] border border-[var(--warn)] bg-[var(--warn-soft)] px-3 py-2.5">
              <p className="text-[12px] text-[var(--text-primary)]">
                {w.breakSubtitle(
                  Math.round(schedule.intervalSecs / 60),
                  settings.wellbeing.breakDurationMin,
                )}
              </p>
              <div className="flex flex-wrap gap-1.5">
                <button
                  type="button"
                  onClick={() => void startBreak()}
                  disabled={busy !== null}
                  className="blay-button blay-button-primary min-h-8 px-2.5 text-[11px]"
                >
                  {w.startBreak}
                </button>
                <button
                  type="button"
                  onClick={() => void snooze()}
                  disabled={busy !== null}
                  className="blay-button min-h-8 px-2.5 text-[11px]"
                >
                  {busy === "snooze" ? (
                    <LoaderCircle
                      aria-hidden="true"
                      size={12}
                      className="animate-spin"
                    />
                  ) : (
                    <Clock3 aria-hidden="true" size={12} />
                  )}
                  {w.snoozeBtn} ({settings.wellbeing.snoozeMin}m)
                </button>
                <button
                  type="button"
                  onClick={() => void dismiss()}
                  disabled={busy !== null}
                  className="blay-button blay-button-ghost min-h-8 px-2.5 text-[11px]"
                >
                  {w.dismissBtn}
                </button>
              </div>
            </div>
          ) : !remindersEnabled ? (
            <p className="mt-2 text-[11px] text-[var(--text-muted)]">
              {w.remindersDisabledNote}
            </p>
          ) : null}
        </section>

        <section
          aria-labelledby="hourly-heading"
          className="blay-card p-4 sm:p-5 lg:col-span-2"
        >
          <div className="flex items-center justify-between gap-2">
            <div className="flex items-center gap-2">
              <Clock3
                aria-hidden="true"
                size={16}
                className="text-[var(--accent)]"
              />
              <div>
                <h3
                  id="hourly-heading"
                  className="text-[14px] font-semibold text-[var(--text-primary)]"
                >
                  {w.hourlyHeading}
                </h3>
                <p className="text-[11px] text-[var(--text-muted)]">
                  {w.hourlySubtitle}
                </p>
              </div>
            </div>
            <div className="flex flex-wrap gap-2 text-[10px] text-[var(--text-muted)]">
              <span className="inline-flex items-center gap-1">
                <span className="h-2 w-2 rounded-full bg-[var(--accent)]" />
                {w.legendActive}
              </span>
              <span className="inline-flex items-center gap-1">
                <span className="h-2 w-2 rounded-full bg-[var(--secondary)]" />
                {w.legendIdle}
              </span>
              <span className="inline-flex items-center gap-1">
                <span className="h-2 w-2 rounded-full bg-[var(--warn)]" />
                {w.legendLocked}
              </span>
            </div>
          </div>
          <div className="mt-2">
            <HourlyTimeline
              hourly={wellbeing.hourly}
              language={language}
              messages={messages}
            />
          </div>
        </section>

        <section
          aria-labelledby="controls-heading"
          className="blay-card p-4 sm:p-5"
        >
          <div className="flex items-center gap-2">
            <Bell
              aria-hidden="true"
              size={16}
              className="text-[var(--accent)]"
            />
            <h3
              id="controls-heading"
              className="text-[14px] font-semibold text-[var(--text-primary)]"
            >
              {s.wellbeingHeading}
            </h3>
          </div>
          <div className="mt-3 space-y-2.5">
            <div className="flex items-center justify-between gap-3 rounded-[var(--radius-button)] bg-[var(--surface-track)] px-3 py-2.5">
              <div className="min-w-0">
                <div className="text-[12px] font-semibold text-[var(--text-primary)]">
                  {s.trackingTitle}
                </div>
                <p className="text-[11px] leading-snug text-[var(--text-muted)]">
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
                  "inline-flex min-h-7 shrink-0 items-center rounded-[var(--radius-badge)] border px-3 text-[11px] font-semibold",
                  settings.wellbeing.trackingEnabled
                    ? "border-[var(--accent-border)] bg-[var(--accent)] text-[var(--accent-text)]"
                    : "border-[var(--border-strong-color)] bg-[var(--surface-elevated)] text-[var(--text-secondary)]",
                ].join(" ")}
              >
                {settings.wellbeing.trackingEnabled ? s.onLabel : s.offLabel}
              </button>
            </div>

            <div className="flex items-center justify-between gap-3 rounded-[var(--radius-button)] bg-[var(--surface-track)] px-3 py-2.5">
              <div className="min-w-0">
                <div className="text-[12px] font-semibold text-[var(--text-primary)]">
                  {s.breakRemindersTitle}
                </div>
                <p className="text-[11px] leading-snug text-[var(--text-muted)]">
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
                  "inline-flex min-h-7 shrink-0 items-center rounded-[var(--radius-badge)] border px-3 text-[11px] font-semibold",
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
        </section>

        <section
          aria-labelledby="weekly-heading"
          className="blay-card p-4 sm:p-5 lg:col-span-2"
        >
          <div className="flex flex-wrap items-center justify-between gap-2">
            <div className="flex items-center gap-2">
              <CalendarDays
                aria-hidden="true"
                size={16}
                className="text-[var(--accent)]"
              />
              <h3
                id="weekly-heading"
                className="text-[14px] font-semibold text-[var(--text-primary)]"
              >
                {w.weeklyHeading}
              </h3>
            </div>
            <div className="text-[11px] text-[var(--text-secondary)]">
              {w.weeklySubtitle(
                formatHoursMinutes(weeklyTotals.active, language),
                formatHoursMinutes(weeklyTotals.focus, language),
                weeklyTotals.breaks,
              )}
            </div>
          </div>
          <div className="mt-2">
            <WeeklyChart
              weekly={wellbeing.weekly}
              dailyTargetSecs={targetSecs}
              language={language}
              localeTag={localeTag}
              messages={messages}
            />
          </div>
        </section>

        <section
          aria-labelledby="history-heading"
          className="blay-card flex flex-col p-4 sm:p-5"
        >
          <div className="flex items-center gap-2">
            <History
              aria-hidden="true"
              size={16}
              className="text-[var(--accent)]"
            />
            <h3
              id="history-heading"
              className="text-[14px] font-semibold text-[var(--text-primary)]"
            >
              {w.notificationsHeading}
            </h3>
          </div>
          <div className="mt-3 flex-1">
            <NotificationHistory
              notifications={wellbeing.notifications}
              language={language}
              localeTag={localeTag}
              messages={messages}
            />
          </div>

          <div className="mt-4 border-t border-[var(--border-strong-color)] pt-3">
            {confirmingDelete ? (
              <div className="rounded-[var(--radius-button)] border border-[var(--danger)] bg-[var(--danger-soft)] p-2.5">
                <p className="text-[11px] font-semibold text-[var(--text-primary)]">
                  {w.deleteConfirmTitle}
                </p>
                <p className="mt-0.5 text-[11px] leading-snug text-[var(--text-secondary)]">
                  {w.deleteConfirmBody}
                </p>
                <div className="mt-2 flex flex-wrap gap-1.5">
                  <button
                    type="button"
                    onClick={() => void confirmDelete()}
                    disabled={busy !== null}
                    className="blay-button min-h-8 border-[var(--danger)] px-2.5 text-[11px] text-[var(--danger)]"
                  >
                    {busy === "deleteHistory" ? (
                      <LoaderCircle
                        aria-hidden="true"
                        size={12}
                        className="animate-spin"
                      />
                    ) : (
                      <Trash2 aria-hidden="true" size={12} />
                    )}
                    {w.deleteConfirmBtn}
                  </button>
                  <button
                    type="button"
                    onClick={() => setConfirmingDelete(false)}
                    disabled={busy !== null}
                    className="blay-button blay-button-ghost min-h-8 px-2.5 text-[11px]"
                  >
                    {w.cancelBtn}
                  </button>
                </div>
              </div>
            ) : (
              <div className="flex flex-wrap items-center justify-between gap-2">
                <button
                  type="button"
                  onClick={() => setConfirmingDelete(true)}
                  disabled={busy !== null}
                  className="blay-button min-h-8 border-[var(--danger)] px-2.5 text-[11px] text-[var(--danger)]"
                >
                  <Trash2 aria-hidden="true" size={12} />
                  {w.deleteHistoryBtn}
                </button>
                {!settings.notificationsEnabled ? (
                  <span className="inline-flex items-center gap-1 text-[10px] text-[var(--text-muted)]">
                    <BellOff aria-hidden="true" size={11} />
                    {s.notificationsTitle}: {s.offLabel}
                  </span>
                ) : null}
              </div>
            )}
          </div>
        </section>
      </div>
    </div>
  );
}
