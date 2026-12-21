import {
  Archive,
  Database,
  LoaderCircle,
  RotateCcw,
  ShieldAlert,
  Trash2,
} from "lucide-react";
import { useEffect, useState } from "react";
import { useLocale } from "../../i18n/LocaleProvider";
import type { Messages } from "../../i18n/messages";
import {
  createBackup,
  deleteAllHistory,
  deleteMetricsHistory,
  deleteNotificationHistory,
  listBackups,
  restoreBackup,
} from "../../lib/ipc/commands";
import { errorMessage } from "../../lib/ipc/errors";
import type {
  BackupInfoDto,
  HistoryDeletionDto,
  SettingsDto,
} from "../../lib/ipc/types";
import { formatBytes } from "../../lib/telemetry";

type DeleteScope = "metrics" | "notifications" | "all";
type BusyAction = DeleteScope | "backup" | `restore:${string}`;

interface DataControlsProps {
  onSettingsRestored?: (settings: SettingsDto) => void;
}

function formatBackupTime(createdAt: number, localeTag: string): string {
  if (!Number.isFinite(createdAt) || createdAt <= 0) return "—";
  return new Date(createdAt * 1000).toLocaleString(localeTag);
}

function deletionCount(scope: DeleteScope, counts: HistoryDeletionDto): number {
  if (scope === "metrics") return counts.snapshots + counts.hourly;
  if (scope === "notifications") return counts.notifications;
  return (
    counts.snapshots +
    counts.hourly +
    counts.daily +
    counts.activitySessions +
    counts.breakSessions +
    counts.focusSessions +
    counts.notifications
  );
}

function deletionMessage(
  scope: DeleteScope,
  counts: HistoryDeletionDto,
  messages: Messages,
): string {
  const total = deletionCount(scope, counts);
  if (scope === "metrics") {
    return `${messages.settings.deleteScopes.metrics.title}: ${total} (${counts.snapshots} / ${counts.hourly}).`;
  }
  if (scope === "notifications") {
    return `${messages.settings.deleteScopes.notifications.title}: ${total}.`;
  }
  return `${messages.settings.deleteScopes.all.title}: ${total}.`;
}

/**
 * Explicit local data controls (DATA-06, DATA-07, DATA-11). Every destructive
 * action requires an inline confirmation; nothing runs automatically.
 */
export function DataControls({ onSettingsRestored }: DataControlsProps) {
  const { localeTag, messages } = useLocale();
  const s = messages.settings;
  const [backups, setBackups] = useState<BackupInfoDto[]>([]);
  const [backupsLoading, setBackupsLoading] = useState(true);
  const [backupsError, setBackupsError] = useState<string | null>(null);
  const [confirming, setConfirming] = useState<DeleteScope | null>(null);
  const [confirmRestore, setConfirmRestore] = useState<string | null>(null);
  const [busy, setBusy] = useState<BusyAction | null>(null);
  const [status, setStatus] = useState<
    { kind: "ok" | "error"; message: string } | null
  >(null);

  const loadBackups = () => {
    setBackupsLoading(true);
    setBackupsError(null);
    listBackups()
      .then((list) => {
        setBackups(list);
        setBackupsLoading(false);
      })
      .catch((cause: unknown) => {
        setBackupsError(errorMessage(cause));
        setBackupsLoading(false);
      });
  };

  useEffect(() => {
    let active = true;
    listBackups()
      .then((list) => {
        if (!active) return;
        setBackups(list);
        setBackupsLoading(false);
      })
      .catch((cause: unknown) => {
        if (!active) return;
        setBackupsError(errorMessage(cause));
        setBackupsLoading(false);
      });
    return () => {
      active = false;
    };
  }, []);

  const runDelete = async (scope: DeleteScope) => {
    setBusy(scope);
    setStatus(null);
    try {
      const counts =
        scope === "metrics"
          ? await deleteMetricsHistory()
          : scope === "notifications"
            ? await deleteNotificationHistory()
            : await deleteAllHistory();
      setStatus({
        kind: "ok",
        message: deletionMessage(scope, counts, messages),
      });
      setConfirming(null);
    } catch (cause) {
      setStatus({ kind: "error", message: errorMessage(cause) });
    } finally {
      setBusy(null);
    }
  };

  const runCreateBackup = async () => {
    setBusy("backup");
    setStatus(null);
    try {
      const created = await createBackup();
      setBackups((current) => [
        created,
        ...current.filter((item) => item.fileName !== created.fileName),
      ]);
      setStatus({
        kind: "ok",
        message: s.backupCreated(created.fileName),
      });
      try {
        const refreshed = await listBackups();
        setBackups(refreshed);
        setBackupsError(null);
      } catch {
        /* Keep the newly created entry visible even if listing failed. */
      }
    } catch (cause) {
      setStatus({ kind: "error", message: errorMessage(cause) });
    } finally {
      setBusy(null);
    }
  };

  const runRestore = async (fileName: string) => {
    setBusy(`restore:${fileName}`);
    setStatus(null);
    try {
      const restored = await restoreBackup(fileName);
      onSettingsRestored?.(restored.settings);
      setStatus({
        kind: "ok",
        message: s.backupRestored(fileName),
      });
      setConfirmRestore(null);
    } catch (cause) {
      setStatus({ kind: "error", message: errorMessage(cause) });
    } finally {
      setBusy(null);
    }
  };

  return (
    <section
      aria-labelledby="data-controls-heading"
      className="blay-card p-4 sm:p-5"
      data-testid="data-controls"
    >
      <div className="flex items-center gap-2">
        <Database aria-hidden="true" size={16} className="text-[var(--accent)]" />
        <h2
          id="data-controls-heading"
          className="text-[15px] font-semibold text-[var(--text-primary)]"
        >
          {s.dataHeading}
        </h2>
      </div>
      <p className="mt-1 text-[12px] leading-relaxed text-[var(--text-secondary)]">
        {s.dataDesc}
      </p>

      {status ? (
        <div
          role={status.kind === "error" ? "alert" : "status"}
          className={[
            "mt-3 rounded-[var(--radius-card)] border px-3 py-2 text-[12px] text-[var(--text-primary)]",
            status.kind === "error"
              ? "border-[var(--danger)] bg-[var(--danger-soft)]"
              : "border-[var(--accent-border)] bg-[var(--accent-soft)]",
          ].join(" ")}
        >
          {status.message}
        </div>
      ) : null}

      <div className="mt-4 space-y-2.5">
        <h3 className="text-[12px] font-semibold text-[var(--text-primary)]">
          {s.deleteSectionTitle}
        </h3>
        {(Object.keys(s.deleteScopes) as DeleteScope[]).map((scope) => {
          const copy = s.deleteScopes[scope];
          const isBusy = busy === scope;
          return confirming === scope ? (
            <div
              key={scope}
              className="rounded-[var(--radius-button)] border border-[var(--danger)] bg-[var(--danger-soft)] p-2.5"
            >
              <p className="text-[11px] leading-snug text-[var(--text-primary)]">
                {copy.question}
              </p>
              <div className="mt-2 flex flex-wrap gap-1.5">
                <button
                  type="button"
                  onClick={() => void runDelete(scope)}
                  disabled={busy !== null}
                  className="blay-button min-h-8 border-[var(--danger)] px-2.5 text-[11px] text-[var(--danger)]"
                >
                  {isBusy ? (
                    <LoaderCircle
                      aria-hidden="true"
                      size={12}
                      className="animate-spin"
                    />
                  ) : (
                    <Trash2 aria-hidden="true" size={12} />
                  )}
                  {copy.confirmLabel}
                </button>
                <button
                  type="button"
                  onClick={() => setConfirming(null)}
                  disabled={busy !== null}
                  className="blay-button blay-button-ghost min-h-8 px-2.5 text-[11px]"
                >
                  {messages.wellbeing.cancelBtn}
                </button>
              </div>
            </div>
          ) : (
            <div
              key={scope}
              className="flex flex-wrap items-center justify-between gap-3 rounded-[var(--radius-button)] bg-[var(--surface-track)] px-3 py-2.5"
            >
              <div className="min-w-0">
                <div className="text-[12px] font-semibold text-[var(--text-primary)]">
                  {copy.title}
                </div>
                <p className="text-[11px] leading-snug text-[var(--text-muted)]">
                  {copy.desc}
                </p>
              </div>
              <button
                type="button"
                onClick={() => setConfirming(scope)}
                disabled={busy !== null}
                className="blay-button min-h-8 border-[var(--danger)] px-2.5 text-[11px] text-[var(--danger)]"
              >
                <Trash2 aria-hidden="true" size={12} />
                {copy.button}
              </button>
            </div>
          );
        })}
      </div>

      <div className="mt-4 space-y-2.5 border-t border-[var(--border-strong-color)] pt-4">
        <div className="flex flex-wrap items-center justify-between gap-2">
          <div>
            <h3 className="text-[12px] font-semibold text-[var(--text-primary)]">
              {s.backupTitle}
            </h3>
            <p className="text-[11px] text-[var(--text-muted)]">
              {s.backupDesc}
            </p>
          </div>
          <button
            type="button"
            onClick={() => void runCreateBackup()}
            disabled={busy !== null}
            className="blay-button blay-button-primary min-h-8 px-2.5 text-[11px]"
          >
            {busy === "backup" ? (
              <LoaderCircle
                aria-hidden="true"
                size={12}
                className="animate-spin"
              />
            ) : (
              <Archive aria-hidden="true" size={12} />
            )}
            {s.createBackupBtn}
          </button>
        </div>

        {backupsLoading ? (
          <div
            role="status"
            className="rounded-[var(--radius-button)] bg-[var(--surface-track)] px-3 py-2 text-[11px] text-[var(--text-secondary)]"
          >
            {s.loadingBackups}
          </div>
        ) : backupsError ? (
          <div
            role="alert"
            className="flex flex-wrap items-center justify-between gap-2 rounded-[var(--radius-button)] border border-[var(--danger)] bg-[var(--danger-soft)] px-3 py-2 text-[11px] text-[var(--text-primary)]"
          >
            <span>{backupsError}</span>
            <button
              type="button"
              onClick={loadBackups}
              className="blay-button min-h-7 px-2 text-[10px]"
            >
              {s.retryBackups}
            </button>
          </div>
        ) : backups.length === 0 ? (
          <p className="rounded-[var(--radius-button)] bg-[var(--surface-track)] px-3 py-2 text-[11px] text-[var(--text-secondary)]">
            {s.noBackups}
          </p>
        ) : (
          <ul aria-label={s.backupTitle} className="space-y-1.5">
            {backups.map((backup) => (
              <li
                key={backup.fileName}
                data-backup={backup.fileName}
                className="rounded-[var(--radius-button)] bg-[var(--surface-track)] px-3 py-2"
              >
                {confirmRestore === backup.fileName ? (
                  <div className="rounded-[var(--radius-button)]">
                    <p className="flex items-start gap-1.5 text-[11px] leading-snug text-[var(--text-primary)]">
                      <ShieldAlert
                        aria-hidden="true"
                        size={13}
                        className="mt-0.5 shrink-0 text-[var(--warn)]"
                      />
                      {s.restoreQuestion(backup.fileName)}
                    </p>
                    <div className="mt-2 flex flex-wrap gap-1.5">
                      <button
                        type="button"
                        onClick={() => void runRestore(backup.fileName)}
                        disabled={busy !== null}
                        className="blay-button min-h-8 px-2.5 text-[11px]"
                      >
                        {busy === `restore:${backup.fileName}` ? (
                          <LoaderCircle
                            aria-hidden="true"
                            size={12}
                            className="animate-spin"
                          />
                        ) : (
                          <RotateCcw aria-hidden="true" size={12} />
                        )}
                        {s.confirmRestoreBtn}
                      </button>
                      <button
                        type="button"
                        onClick={() => setConfirmRestore(null)}
                        disabled={busy !== null}
                        className="blay-button blay-button-ghost min-h-8 px-2.5 text-[11px]"
                      >
                        {messages.wellbeing.cancelBtn}
                      </button>
                    </div>
                  </div>
                ) : (
                  <div className="flex flex-wrap items-center justify-between gap-2">
                    <div className="min-w-0">
                      <div className="truncate font-mono text-[11px] text-[var(--text-primary)]">
                        {backup.fileName}
                      </div>
                      <div className="text-[10px] text-[var(--text-muted)]">
                        {formatBackupTime(backup.createdAt, localeTag)} ·{" "}
                        {formatBytes(backup.sizeBytes)}
                      </div>
                    </div>
                    <button
                      type="button"
                      aria-label={`${s.restoreBtn} ${backup.fileName}`}
                      onClick={() => setConfirmRestore(backup.fileName)}
                      disabled={busy !== null}
                      className="blay-button min-h-8 px-2.5 text-[11px]"
                    >
                      <RotateCcw aria-hidden="true" size={12} />
                      {s.restoreBtn}
                    </button>
                  </div>
                )}
              </li>
            ))}
          </ul>
        )}
      </div>
    </section>
  );
}
