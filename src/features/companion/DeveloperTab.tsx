import {
  Container,
  FolderGit2,
  Plus,
  RefreshCw,
  Server,
  Square,
  Trash2,
} from "lucide-react";
import { useState } from "react";
import {
  DEFAULT_COMPANION_CONFIG,
  type CompanionController,
} from "../../hooks/useCompanion";
import type { Language } from "../../lib/ipc/types";

interface DeveloperTabProps {
  companion: CompanionController;
  language: Language;
}

export function DeveloperTab({ companion, language }: DeveloperTabProps) {
  const isId = language === "id";
  const cfg = companion.state?.config ?? DEFAULT_COMPANION_CONFIG;
  const devCfg = cfg.developer;
  const snap = companion.state?.developer ?? null;

  const [confirmStopId, setConfirmStopId] = useState<string | null>(null);
  const [addingWs, setAddingWs] = useState(false);
  const [wsName, setWsName] = useState("");
  const [wsPath, setWsPath] = useState("");

  const patchDev = (patch: Partial<typeof devCfg>) => {
    void companion.saveConfig({
      ...cfg,
      developer: { ...devCfg, ...patch },
    });
  };

  if (!devCfg.enabled) {
    return (
      <div className="blay-widget-surface space-y-2.5 p-3">
        <div className="flex items-center gap-2">
          <Container
            aria-hidden="true"
            size={16}
            className="text-[var(--accent)]"
          />
          <h3 className="text-[12px] font-bold text-[var(--text-primary)]">
            Developer Companion
          </h3>
        </div>
        <p className="text-[11px] leading-relaxed text-[var(--text-secondary)]">
          {isId
            ? "Modul opsional untuk developer: pantau Docker container & disk usage (read-only), status branch Git workspace lokal, dan port dev server. Tidak ada penghapusan otomatis atau tindakan tanpa konfirmasi."
            : "Optional developer tools: read-only Docker container & disk monitor, local Git branch status, and local dev server ports. Never auto-deletes files/volumes or stops containers without confirmation."}
        </p>
        <button
          type="button"
          disabled={companion.busy}
          onClick={() => patchDev({ enabled: true, dockerEnabled: true })}
          className="inline-flex items-center gap-1.5 rounded-[var(--radius-button)] border border-[var(--accent-border)] bg-[var(--accent)] px-3 py-1.5 text-[11px] font-semibold text-[var(--accent-text)]"
        >
          {isId ? "Aktifkan Developer Companion" : "Enable Developer Companion"}
        </button>
      </div>
    );
  }

  const handleAddWorkspace = async () => {
    if (!wsName.trim() || !wsPath.trim()) return;
    await companion.saveWorkspace({
      id: "",
      name: wsName.trim(),
      path: wsPath.trim(),
      devPorts: [],
    });
    setWsName("");
    setWsPath("");
    setAddingWs(false);
  };

  const docker = snap?.docker;

  return (
    <div className="space-y-2.5">
      {/* Header Controls */}
      <div className="flex items-center justify-between gap-2">
        <div className="flex items-center gap-2">
          <h3 className="text-[12px] font-bold text-[var(--text-primary)]">
            Developer Companion
          </h3>
          <button
            type="button"
            onClick={() => patchDev({ enabled: false })}
            className="text-[10px] text-[var(--text-muted)] hover:text-[var(--danger)]"
          >
            {isId ? "Matikan" : "Disable"}
          </button>
        </div>
        <button
          type="button"
          disabled={companion.busy}
          onClick={() => void companion.doRefreshDeveloper()}
          aria-label={isId ? "Segarkan status developer" : "Refresh developer status"}
          className="inline-flex items-center gap-1 rounded-[var(--radius-button)] border border-[var(--border-strong-color)] bg-[var(--surface-tile)] px-2 py-1 text-[10px] font-semibold text-[var(--text-primary)]"
        >
          <RefreshCw
            aria-hidden="true"
            size={11}
            className={companion.busy ? "animate-spin" : ""}
          />
          {isId ? "Cek" : "Scan"}
        </button>
      </div>

      {/* Docker Section */}
      <div className="blay-widget-surface space-y-2 p-2.5">
        <div className="flex items-center justify-between">
          <div className="flex items-center gap-1.5 text-[11px] font-bold text-[var(--text-primary)]">
            <Container
              aria-hidden="true"
              size={13}
              className="text-[var(--secondary)]"
            />
            Docker ({docker?.runningCount ?? 0}{" "}
            {isId ? "aktif" : "running"})
          </div>
          <label className="flex items-center gap-1 text-[10px] text-[var(--text-muted)]">
            <input
              type="checkbox"
              checked={devCfg.dockerEnabled}
              onChange={(e) => patchDev({ dockerEnabled: e.target.checked })}
              className="accent-[var(--accent)]"
            />
            Socket
          </label>
        </div>

        {docker?.available ? (
          <>
            {docker.diskUsage ? (
              <div className="grid grid-cols-3 gap-1 text-center text-[9px]">
                <div className="rounded bg-[var(--surface-tile)] py-1">
                  <div className="text-[var(--text-muted)]">Images</div>
                  <div className="font-bold tabular-nums text-[var(--text-primary)]">
                    {(docker.diskUsage.imagesMb / 1024).toFixed(1)} GB
                  </div>
                </div>
                <div className="rounded bg-[var(--surface-tile)] py-1">
                  <div className="text-[var(--text-muted)]">Volumes</div>
                  <div className="font-bold tabular-nums text-[var(--text-primary)]">
                    {(docker.diskUsage.volumesMb / 1024).toFixed(1)} GB
                  </div>
                </div>
                <div className="rounded bg-[var(--surface-tile)] py-1">
                  <div className="text-[var(--text-muted)]">Total</div>
                  <div className="font-bold tabular-nums text-[var(--text-primary)]">
                    {(docker.diskUsage.totalMb / 1024).toFixed(1)} GB
                  </div>
                </div>
              </div>
            ) : null}

            {docker.containers.length === 0 ? (
              <div className="text-[10px] text-[var(--text-muted)]">
                {isId
                  ? "Tidak ada container berjalan."
                  : "No running containers."}
              </div>
            ) : (
              <div className="space-y-1.5">
                {docker.containers.map((c) => (
                  <div
                    key={c.id}
                    className="rounded-[var(--radius-button)] border border-[var(--border-color)] bg-[var(--surface-tile)] p-2"
                  >
                    <div className="flex items-center justify-between gap-2">
                      <div className="min-w-0">
                        <div className="truncate text-[11px] font-semibold text-[var(--text-primary)]">
                          {c.name}
                        </div>
                        <div className="truncate text-[9px] tabular-nums text-[var(--text-muted)]">
                          {c.ramMb !== null ? `${Math.round(c.ramMb)} MB` : "—"}
                          {c.cpuPct !== null
                            ? ` · CPU ${c.cpuPct.toFixed(1)}%`
                            : ""}
                          {` · ${c.uptimeHours.toFixed(1)}h`}
                        </div>
                      </div>
                      {confirmStopId === c.id ? (
                        <div className="flex shrink-0 items-center gap-1">
                          <button
                            type="button"
                            disabled={companion.busy}
                            onClick={() => {
                              setConfirmStopId(null);
                              void companion.doStopContainer(c.id, true);
                            }}
                            className="rounded bg-[var(--danger)] px-1.5 py-0.5 text-[9px] font-bold text-[var(--text-inverse)]"
                          >
                            {isId ? "Ya, Stop" : "Confirm"}
                          </button>
                          <button
                            type="button"
                            onClick={() => setConfirmStopId(null)}
                            className="rounded border border-[var(--border-color)] px-1.5 py-0.5 text-[9px] text-[var(--text-secondary)]"
                          >
                            {isId ? "Batal" : "Cancel"}
                          </button>
                        </div>
                      ) : (
                        <button
                          type="button"
                          onClick={() => setConfirmStopId(c.id)}
                          className="inline-flex shrink-0 items-center gap-1 rounded border border-[var(--border-strong-color)] px-1.5 py-0.5 text-[9px] font-semibold text-[var(--text-secondary)] hover:border-[var(--danger)] hover:text-[var(--danger)]"
                        >
                          <Square aria-hidden="true" size={9} />
                          Stop
                        </button>
                      )}
                    </div>
                    {c.warningHighRam || c.warningLongRunning ? (
                      <div className="mt-1 text-[9px] text-[var(--warn)]">
                        {c.warningHighRam
                          ? isId
                            ? "Penggunaan RAM tinggi — tinjau jika nganggur."
                            : "High RAM usage — review if idle."
                          : isId
                            ? "Sudah berjalan cukup lama."
                            : "Running for a long duration."}
                      </div>
                    ) : null}
                  </div>
                ))}
              </div>
            )}
          </>
        ) : (
          <div className="text-[10px] text-[var(--text-muted)]">
            {devCfg.dockerEnabled
              ? isId
                ? "Docker daemon tidak aktif / tidak terdeteksi."
                : "Docker daemon unavailable or not running."
              : isId
                ? "Monitoring socket Docker nonaktif."
                : "Docker socket monitoring disabled."}
          </div>
        )}
      </div>

      {/* Git Workspaces */}
      <div className="blay-widget-surface space-y-2 p-2.5">
        <div className="flex items-center justify-between">
          <div className="flex items-center gap-1.5 text-[11px] font-bold text-[var(--text-primary)]">
            <FolderGit2
              aria-hidden="true"
              size={13}
              className="text-[var(--accent)]"
            />
            {isId ? "Workspace Git" : "Git Workspaces"}
          </div>
          <button
            type="button"
            onClick={() => setAddingWs((v) => !v)}
            className="inline-flex items-center gap-0.5 text-[10px] font-semibold text-[var(--accent)]"
          >
            <Plus aria-hidden="true" size={11} />
            {isId ? "Tambah" : "Add"}
          </button>
        </div>

        {addingWs ? (
          <div className="space-y-1.5 rounded bg-[var(--surface-tile)] p-2">
            <input
              type="text"
              value={wsName}
              onChange={(e) => setWsName(e.target.value)}
              placeholder={isId ? "Nama proyek" : "Project name"}
              className="blay-input w-full text-[10px]"
            />
            <input
              type="text"
              value={wsPath}
              onChange={(e) => setWsPath(e.target.value)}
              placeholder="/home/user/workspace/project"
              className="blay-input w-full font-mono text-[10px]"
            />
            <div className="flex justify-end gap-1">
              <button
                type="button"
                onClick={() => setAddingWs(false)}
                className="rounded border border-[var(--border-color)] px-2 py-0.5 text-[10px] text-[var(--text-secondary)]"
              >
                {isId ? "Batal" : "Cancel"}
              </button>
              <button
                type="button"
                disabled={!wsName.trim() || !wsPath.trim()}
                onClick={() => void handleAddWorkspace()}
                className="rounded bg-[var(--accent)] px-2 py-0.5 text-[10px] font-semibold text-[var(--accent-text)]"
              >
                {isId ? "Simpan" : "Save"}
              </button>
            </div>
          </div>
        ) : null}

        {(snap?.workspaces.length ?? 0) === 0 ? (
          <div className="text-[10px] text-[var(--text-muted)]">
            {isId
              ? "Tambahkan folder repo lokal untuk memantau branch Git."
              : "Add a local repository folder to monitor Git branch status."}
          </div>
        ) : (
          <div className="space-y-1">
            {snap?.workspaces.map((ws) => (
              <div
                key={ws.id}
                className="flex items-center justify-between gap-2 rounded bg-[var(--surface-tile)] px-2 py-1.5 text-[10px]"
              >
                <div className="min-w-0">
                  <div className="flex items-center gap-1.5">
                    <span className="truncate font-semibold text-[var(--text-primary)]">
                      {ws.name}
                    </span>
                    {ws.branch ? (
                      <span className="rounded bg-[var(--accent-soft)] px-1.5 py-0.5 font-mono text-[9px] font-semibold text-[var(--accent)]">
                        {ws.branch}
                      </span>
                    ) : null}
                  </div>
                  <div className="truncate font-mono text-[9px] text-[var(--text-muted)]">
                    {ws.path}
                  </div>
                </div>
                <button
                  type="button"
                  aria-label={isId ? "Hapus workspace" : "Remove workspace"}
                  onClick={() => void companion.removeWorkspace(ws.id)}
                  className="shrink-0 text-[var(--text-muted)] hover:text-[var(--danger)]"
                >
                  <Trash2 aria-hidden="true" size={11} />
                </button>
              </div>
            ))}
          </div>
        )}
      </div>

      {/* Local Dev Server Ports */}
      <div className="blay-widget-surface space-y-1.5 p-2.5">
        <div className="flex items-center gap-1.5 text-[11px] font-bold text-[var(--text-primary)]">
          <Server
            aria-hidden="true"
            size={13}
            className="text-[var(--accent)]"
          />
          {isId ? "Dev Server Lokal" : "Local Dev Servers"}
        </div>
        <div className="grid grid-cols-2 gap-1">
          {(snap?.devServers ?? []).map((srv) => (
            <div
              key={srv.port}
              className="flex items-center justify-between rounded bg-[var(--surface-tile)] px-2 py-1 text-[10px]"
            >
              <span className="truncate text-[var(--text-secondary)]">
                :{srv.port} {srv.label}
              </span>
              <span
                className={[
                  "h-1.5 w-1.5 shrink-0 rounded-full",
                  srv.listening
                    ? "bg-[var(--accent)]"
                    : "bg-[var(--border-strong-color)]",
                ].join(" ")}
              />
            </div>
          ))}
        </div>
      </div>
    </div>
  );
}
