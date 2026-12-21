import { List } from "lucide-react";
import { useLocale } from "../../i18n/LocaleProvider";
import type {
  ProcessInfo,
  TelemetryUpdateDto,
} from "../../lib/ipc/types";
import { formatBytes, reasonDescription, reasonLabel } from "../../lib/telemetry";
import { topProcesses } from "../telemetry/reading";

const MAX_VISIBLE_PROCESSES = 8;

function sortByLoad(processes: ProcessInfo[]): ProcessInfo[] {
  return [...processes].sort(
    (left, right) =>
      right.cpuPct - left.cpuPct || right.memoryBytes - left.memoryBytes,
  );
}

/**
 * Top processes come from the real OS process list. The list is sampled only
 * while the dashboard window is visible, so a `null` group is pending, never
 * N/A or zero. Process names are rendered as text nodes (React escapes HTML).
 */
export function ProcessCard({
  telemetry,
}: {
  telemetry: TelemetryUpdateDto | null;
}) {
  const { language, messages } = useLocale();
  const reading = topProcesses(telemetry?.snapshot ?? EMPTY_PROCESS_SNAPSHOT);
  const processes = reading.status === "available" ? sortByLoad(reading.value) : [];
  const visible = processes.slice(0, MAX_VISIBLE_PROCESSES);

  return (
    <article
      className="blay-card min-w-0 p-4"
      data-metric="processes"
      data-status={reading.status}
    >
      <div className="flex items-center justify-between gap-2">
        <div className="flex items-center gap-2">
          <span className="grid h-8 w-8 shrink-0 place-items-center rounded-[var(--radius-button)] bg-[var(--accent-soft)] text-[var(--accent)]">
            <List aria-hidden="true" size={16} />
          </span>
          <h3 className="text-[12px] font-semibold uppercase tracking-[0.08em] text-[var(--text-secondary)]">
            {messages.overview.cards.processes}
          </h3>
        </div>
        {reading.status === "available" && processes.length > 0 ? (
          <span className="text-[10px] text-[var(--text-muted)]">
            {messages.overview.processes.shownOf(
              visible.length,
              processes.length,
            )}
          </span>
        ) : null}
      </div>

      {reading.status === "pending" ? (
        <>
          <div className="mt-3 text-[18px] font-semibold leading-none text-[var(--text-muted)]">
            {messages.overview.pendingLabel}
          </div>
          <p className="mt-1.5 text-[11px] leading-snug text-[var(--text-muted)]">
            {messages.overview.processes.pendingHint}
          </p>
        </>
      ) : null}

      {reading.status === "unavailable" ? (
        <>
          <div className="mt-3 text-[24px] font-bold leading-none tracking-tight text-[var(--danger)]">
            N/A
          </div>
          <p className="mt-1.5 text-[11px] leading-snug text-[var(--text-secondary)]">
            <span className="font-semibold text-[var(--text-primary)]">
              {reasonLabel(reading.reason, language)}
            </span>{" "}
            — {reasonDescription(reading.reason, language)}
          </p>
        </>
      ) : null}

      {reading.status === "available" && visible.length === 0 ? (
        <p className="mt-3 text-[11px] leading-snug text-[var(--text-secondary)]">
          {messages.overview.processes.emptyList}
        </p>
      ) : null}

      {reading.status === "available" && visible.length > 0 ? (
        <div className="mt-3 overflow-x-auto">
          <table className="w-full border-collapse text-left text-[11px]">
            <caption className="sr-only">
              {messages.overview.processes.caption}
            </caption>
            <thead className="text-[10px] uppercase tracking-[0.08em] text-[var(--text-muted)]">
              <tr>
                <th scope="col" className="pb-1.5 pr-3 font-semibold">
                  {messages.overview.processes.colProcess}
                </th>
                <th scope="col" className="pb-1.5 pr-3 text-right font-semibold">
                  {messages.overview.processes.colPid}
                </th>
                <th scope="col" className="pb-1.5 pr-3 text-right font-semibold">
                  {messages.overview.processes.colCpu}
                </th>
                <th scope="col" className="pb-1.5 text-right font-semibold">
                  {messages.overview.processes.colMemory}
                </th>
              </tr>
            </thead>
            <tbody className="divide-y divide-[var(--border-color)]">
              {visible.map((process) => (
                <tr key={`${process.pid}-${process.name}`}>
                  <td className="max-w-[200px] truncate py-1.5 pr-3 text-[var(--text-primary)]">
                    {process.name}
                  </td>
                  <td className="py-1.5 pr-3 text-right tabular-nums text-[var(--text-muted)]">
                    {process.pid}
                  </td>
                  <td className="py-1.5 pr-3 text-right tabular-nums text-[var(--text-primary)]">
                    {process.cpuPct.toFixed(1)}%
                  </td>
                  <td className="py-1.5 text-right tabular-nums text-[var(--text-secondary)]">
                    {formatBytes(process.memoryBytes)}
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      ) : null}
    </article>
  );
}

// Keeps the pending branch free of null checks while staying honest: an empty
// snapshot marks the group as not sampled yet.
const EMPTY_PROCESS_SNAPSHOT: NonNullable<TelemetryUpdateDto["snapshot"]> = {
  updatedAt: 0,
  cpu: null,
  memory: null,
  network: null,
  storage: null,
  battery: null,
  thermal: null,
  gpu: null,
  processes: null,
  system: null,
};
