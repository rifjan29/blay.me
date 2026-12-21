import {
  Activity,
  BatteryCharging,
  Cpu,
  Gauge,
  HardDrive,
  MonitorCog,
  Network,
  Thermometer,
  Timer,
} from "lucide-react";
import type { ReactNode } from "react";
import { Sparkline } from "../../components/ui/Sparkline";
import { useLocale } from "../../i18n/LocaleProvider";
import type { Messages } from "../../i18n/messages";
import type {
  HealthEvaluationDto,
  Language,
  TelemetrySnapshot,
  TelemetryUpdateDto,
} from "../../lib/ipc/types";
import {
  formatBytes,
  formatDuration,
  formatRate,
  reasonDescription,
  reasonLabel,
} from "../../lib/telemetry";
import {
  batteryPercent,
  cpuFrequency,
  cpuUsage,
  gpuUsage,
  mapReading,
  memoryPercent,
  networkRates,
  storagePercent,
  thermalHottest,
  type Reading,
} from "../telemetry/reading";
import { HealthSummaryCard } from "../health/HealthSummary";
import { InsightCards } from "../health/InsightCards";
import { ProcessCard } from "./ProcessCard";

const EMPTY_SNAPSHOT: TelemetrySnapshot = {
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

interface HistoryChart {
  label: string;
  data: number[];
}

interface MetricCardProps {
  metricId: string;
  title: string;
  icon: ReactNode;
  reading: Reading<string>;
  detail?: string;
  charts?: HistoryChart[];
  language: Language;
  messages: Messages;
}

function MetricCard({
  metricId,
  title,
  icon,
  reading,
  detail,
  charts = [],
  language,
  messages,
}: MetricCardProps) {
  return (
    <article
      className="blay-card flex min-w-0 flex-col p-4"
      data-metric={metricId}
      data-status={reading.status}
    >
      <div className="flex items-center gap-2">
        <span className="grid h-8 w-8 shrink-0 place-items-center rounded-[var(--radius-button)] bg-[var(--accent-soft)] text-[var(--accent)]">
          {icon}
        </span>
        <h3 className="text-[12px] font-semibold uppercase tracking-[0.08em] text-[var(--text-secondary)]">
          {title}
        </h3>
      </div>

      {reading.status === "available" ? (
        <>
          <div className="mt-3 truncate text-[24px] font-bold leading-none tracking-tight tabular-nums text-[var(--text-primary)]">
            {reading.value}
          </div>
          {detail ? (
            <p className="mt-1.5 text-[11px] leading-snug text-[var(--text-secondary)]">
              {detail}
            </p>
          ) : null}
          {charts.length > 0 ? (
            <div className="mt-3 space-y-2">
              {charts.map((chart) =>
                chart.data.length >= 2 ? (
                  <div key={chart.label}>
                    <div className="mb-0.5 text-[10px] text-[var(--text-muted)]">
                      {chart.label}
                    </div>
                    <Sparkline
                      data={chart.data}
                      ariaLabel={`${title} ${chart.label}`}
                    />
                  </div>
                ) : (
                  <p
                    key={chart.label}
                    className="text-[10px] text-[var(--text-muted)]"
                  >
                    {messages.overview.historyBuilds(chart.label)}
                  </p>
                ),
              )}
            </div>
          ) : null}
        </>
      ) : reading.status === "unavailable" ? (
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
      ) : (
        <>
          <div className="mt-3 text-[18px] font-semibold leading-none text-[var(--text-muted)]">
            {messages.overview.pendingLabel}
          </div>
          <p className="mt-1.5 text-[11px] leading-snug text-[var(--text-muted)]">
            {messages.overview.pendingHint}
          </p>
        </>
      )}
    </article>
  );
}

function batteryDetail(
  telemetry: TelemetryUpdateDto | null,
  language: Language,
  messages: Messages,
): string {
  const battery = telemetry?.snapshot.battery;
  if (!battery) return "";
  const parts: string[] = [];
  if (battery.state.status === "available") {
    parts.push(messages.overview.batteryStates[battery.state.value]);
  } else {
    parts.push(
      messages.overview.details.batteryStateUnavailable(
        reasonLabel(battery.state.value, language),
      ),
    );
  }
  if (battery.healthPct.status === "available") {
    parts.push(
      messages.overview.details.healthPct(battery.healthPct.value.toFixed(0)),
    );
  }
  if (battery.powerW.status === "available") {
    parts.push(`${battery.powerW.value.toFixed(1)} W`);
  }
  if (battery.cycleCount.status === "available") {
    parts.push(messages.overview.details.cycles(battery.cycleCount.value));
  }
  return parts.join(" · ");
}

function memoryDetail(
  telemetry: TelemetryUpdateDto | null,
  messages: Messages,
): string {
  const memory = telemetry?.snapshot.memory;
  if (!memory) return "";
  const used = memory.usedBytes;
  const total = memory.totalBytes;
  if (used.status === "available" && total.status === "available") {
    const parts = [
      messages.overview.details.usedOfTotal(
        formatBytes(used.value),
        formatBytes(total.value),
      ),
    ];
    if (
      memory.swapUsedBytes.status === "available" &&
      memory.swapTotalBytes.status === "available"
    ) {
      parts.push(
        messages.overview.details.swap(
          formatBytes(memory.swapUsedBytes.value),
          formatBytes(memory.swapTotalBytes.value),
        ),
      );
    }
    return parts.join(" · ");
  }
  return messages.overview.details.memoryUnavailable;
}

function storageDetail(
  telemetry: TelemetryUpdateDto | null,
  messages: Messages,
): string {
  const storage = telemetry?.snapshot.storage;
  if (!storage) return "";
  const used = storage.usedBytes;
  const total = storage.totalBytes;
  if (used.status === "available" && total.status === "available") {
    const parts = [
      messages.overview.details.usedOfTotal(
        formatBytes(used.value),
        formatBytes(total.value),
      ),
    ];
    if (storage.availableBytes.status === "available") {
      parts.push(
        messages.overview.details.freeSpace(
          formatBytes(storage.availableBytes.value),
        ),
      );
    }
    return parts.join(" · ");
  }
  return messages.overview.details.storageUnavailable;
}

function networkDetail(
  telemetry: TelemetryUpdateDto | null,
  language: Language,
  messages: Messages,
): string {
  const network = telemetry?.snapshot.network;
  if (!network) return "";
  const parts: string[] = [];
  if (
    network.rxTotalBytes.status === "available" &&
    network.txTotalBytes.status === "available"
  ) {
    parts.push(
      messages.overview.details.sessionTraffic(
        formatBytes(network.rxTotalBytes.value),
        formatBytes(network.txTotalBytes.value),
      ),
    );
  }
  if (network.interfaces.status === "available") {
    const up = network.interfaces.value.filter(
      (iface) => iface.up.status === "available" && iface.up.value,
    );
    parts.push(
      messages.overview.details.activeInterfaces(
        up.length,
        network.interfaces.value.length,
      ),
    );
  } else {
    parts.push(
      messages.overview.details.interfacesUnavailable(
        reasonLabel(network.interfaces.value, language),
      ),
    );
  }
  return parts.join(" · ");
}

function thermalDetail(
  telemetry: TelemetryUpdateDto | null,
  language: Language,
  messages: Messages,
): string {
  const thermal = telemetry?.snapshot.thermal;
  if (!thermal) return "";
  const parts: string[] = [];
  if (thermal.hottestLabel) parts.push(thermal.hottestLabel);
  if (thermal.fanRpm.status === "available") {
    parts.push(messages.overview.details.fanRpm(thermal.fanRpm.value));
  } else {
    parts.push(
      messages.overview.details.fanUnavailable(
        reasonLabel(thermal.fanRpm.value, language),
      ),
    );
  }
  if (thermal.sensorCount > 0) {
    parts.push(messages.overview.details.sensorCount(thermal.sensorCount));
  }
  return parts.join(" · ");
}

function gpuDetail(
  telemetry: TelemetryUpdateDto | null,
  language: Language,
  messages: Messages,
): string {
  const gpu = telemetry?.snapshot.gpu;
  if (!gpu) return "";
  if (gpu.temperatureC.status === "available") {
    return `${gpu.temperatureC.value.toFixed(1)} °C`;
  }
  return messages.overview.details.gpuTempUnavailable(
    reasonLabel(gpu.temperatureC.value, language),
  );
}

function SystemCard({ telemetry }: { telemetry: TelemetryUpdateDto | null }) {
  const { language, messages } = useLocale();
  const system = telemetry?.snapshot.system;
  if (!system) {
    return (
      <article className="blay-card p-4" data-metric="system" data-status="pending">
        <div className="flex items-center gap-2">
          <span className="grid h-8 w-8 place-items-center rounded-[var(--radius-button)] bg-[var(--accent-soft)] text-[var(--accent)]">
            <MonitorCog aria-hidden="true" size={16} />
          </span>
          <h3 className="text-[12px] font-semibold uppercase tracking-[0.08em] text-[var(--text-secondary)]">
            {messages.overview.cards.device}
          </h3>
        </div>
        <div className="mt-3 text-[18px] font-semibold text-[var(--text-muted)]">
          {messages.overview.pendingLabel}
        </div>
        <p className="mt-1 text-[11px] leading-snug text-[var(--text-muted)]">
          {messages.overview.pendingSystemHint}
        </p>
      </article>
    );
  }

  const rows: Array<[string, string | null]> = [
    [
      messages.overview.details.os,
      `${system.osName} ${system.osVersion}`.trim(),
    ],
    [messages.overview.details.kernel, system.kernelVersion],
    [messages.overview.details.processor, system.cpuBrand],
    [messages.overview.details.logicalCores, String(system.logicalCores)],
    [
      messages.overview.details.uptime,
      system.uptimeSeconds.status === "available"
        ? formatDuration(system.uptimeSeconds.value, language)
        : null,
    ],
  ];
  const uptimeReason =
    system.uptimeSeconds.status === "unavailable"
      ? system.uptimeSeconds.value
      : null;

  return (
    <article className="blay-card p-4" data-metric="system" data-status="available">
      <div className="flex items-center gap-2">
        <span className="grid h-8 w-8 place-items-center rounded-[var(--radius-button)] bg-[var(--accent-soft)] text-[var(--accent)]">
          <MonitorCog aria-hidden="true" size={16} />
        </span>
        <h3 className="text-[12px] font-semibold uppercase tracking-[0.08em] text-[var(--text-secondary)]">
          {messages.overview.cards.device}
        </h3>
      </div>
      <dl className="mt-3 space-y-1.5">
        {rows.map(([label, value]) => (
          <div key={label} className="flex justify-between gap-3 text-[11px]">
            <dt className="shrink-0 text-[var(--text-muted)]">{label}</dt>
            <dd className="min-w-0 truncate text-right text-[var(--text-primary)]">
              {value ??
                `N/A${uptimeReason ? ` (${reasonLabel(uptimeReason, language)})` : ""}`}
            </dd>
          </div>
        ))}
      </dl>
    </article>
  );
}

interface OverviewPanelProps {
  telemetry: TelemetryUpdateDto | null;
  error: string | null;
  health: HealthEvaluationDto | null;
  healthLoading: boolean;
  healthError: string | null;
  onHealthRetry: () => void;
}

export function OverviewPanel({
  telemetry,
  error,
  health,
  healthLoading,
  healthError,
  onHealthRetry,
}: OverviewPanelProps) {
  const { language, localeTag, messages } = useLocale();
  const snapshot = telemetry?.snapshot ?? null;
  const series = telemetry?.series ?? null;
  const snap = snapshot ?? EMPTY_SNAPSHOT;

  const cpuRead = mapReading(cpuUsage(snap), (value) => `${value.toFixed(1)}%`);
  const freqRead = cpuFrequency(snap);
  const cpuDetailParts: string[] = [];
  if (freqRead.status === "available") {
    cpuDetailParts.push(
      messages.overview.details.mhz(freqRead.value.toFixed(0)),
    );
  } else if (freqRead.status === "unavailable") {
    cpuDetailParts.push(
      messages.overview.details.freqUnavailable(
        reasonLabel(freqRead.reason, language),
      ),
    );
  }
  if (snap.system?.logicalCores) {
    cpuDetailParts.push(
      messages.overview.details.cores(snap.system.logicalCores),
    );
  }

  const memoryRead = mapReading(
    memoryPercent(snap),
    (value) => `${value.toFixed(1)}%`,
  );
  const storageRead = mapReading(
    storagePercent(snap),
    (value) => `${value.toFixed(1)}%`,
  );
  const batteryRead = mapReading(
    batteryPercent(snap),
    (value) => `${value.toFixed(0)}%`,
  );
  const networkRead = mapReading(
    networkRates(snap),
    (value) => `↓ ${formatRate(value.rxBps)} · ↑ ${formatRate(value.txBps)}`,
  );
  const thermalRead = mapReading(
    thermalHottest(snap),
    (value) => `${value.toFixed(1)} °C`,
  );
  const gpuRead = mapReading(gpuUsage(snap), (value) => `${value.toFixed(1)}%`);

  const updatedAt = snap.updatedAt;

  return (
    <div className="space-y-4">
      <HealthSummaryCard
        health={health}
        loading={healthLoading}
        error={healthError}
        onRetry={onHealthRetry}
      />
      <InsightCards
        evaluation={health?.evaluation ?? null}
        loading={healthLoading}
        error={healthError}
        title={messages.health.insightsOverviewTitle}
        headingId="overview-insights-heading"
      />
      <div className="flex flex-wrap items-end justify-between gap-2">
        <div>
          <h2 className="text-[15px] font-semibold text-[var(--text-primary)]">
            {messages.overview.sectionTitle}
          </h2>
          <p className="mt-0.5 text-[12px] text-[var(--text-secondary)]">
            {messages.overview.sectionSubtitle}
          </p>
        </div>
        <span className="text-[11px] text-[var(--text-muted)]">
          {updatedAt > 0
            ? messages.overview.lastSample(
                new Date(updatedAt * 1000).toLocaleTimeString(localeTag, {
                  hour: "2-digit",
                  minute: "2-digit",
                  second: "2-digit",
                }),
              )
            : messages.overview.awaitingFirstSample}
        </span>
      </div>

      {error ? (
        <div
          role="alert"
          className="rounded-[var(--radius-card)] border border-[var(--danger)] bg-[var(--danger-soft)] px-3 py-2 text-[12px] text-[var(--text-primary)]"
        >
          {error}
        </div>
      ) : null}

      <div className="grid gap-3 sm:grid-cols-2 xl:grid-cols-3">
        <MetricCard
          metricId="cpu"
          title={messages.overview.cards.cpu}
          icon={<Cpu aria-hidden="true" size={16} />}
          reading={cpuRead}
          detail={cpuDetailParts.join(" · ")}
          charts={[
            {
              label: messages.overview.usageHistory,
              data: series?.cpuPct ?? [],
            },
          ]}
          language={language}
          messages={messages}
        />
        <MetricCard
          metricId="memory"
          title={messages.overview.cards.memory}
          icon={<Activity aria-hidden="true" size={16} />}
          reading={memoryRead}
          detail={memoryDetail(telemetry, messages)}
          charts={[
            {
              label: messages.overview.usageHistory,
              data: series?.memoryPct ?? [],
            },
          ]}
          language={language}
          messages={messages}
        />
        <MetricCard
          metricId="storage"
          title={messages.overview.cards.storage}
          icon={<HardDrive aria-hidden="true" size={16} />}
          reading={storageRead}
          detail={storageDetail(telemetry, messages)}
          language={language}
          messages={messages}
        />
        <MetricCard
          metricId="battery"
          title={messages.overview.cards.battery}
          icon={<BatteryCharging aria-hidden="true" size={16} />}
          reading={batteryRead}
          detail={batteryDetail(telemetry, language, messages)}
          language={language}
          messages={messages}
        />
        <MetricCard
          metricId="network"
          title={messages.overview.cards.network}
          icon={<Network aria-hidden="true" size={16} />}
          reading={networkRead}
          detail={networkDetail(telemetry, language, messages)}
          charts={[
            {
              label: messages.overview.downloadHistory,
              data: series?.netRxBps ?? [],
            },
            {
              label: messages.overview.uploadHistory,
              data: series?.netTxBps ?? [],
            },
          ]}
          language={language}
          messages={messages}
        />
        <MetricCard
          metricId="temperature"
          title={messages.overview.cards.temperature}
          icon={<Thermometer aria-hidden="true" size={16} />}
          reading={thermalRead}
          detail={thermalDetail(telemetry, language, messages)}
          charts={[
            {
              label: messages.overview.hottestHistory,
              data: series?.tempC ?? [],
            },
          ]}
          language={language}
          messages={messages}
        />
        <MetricCard
          metricId="gpu"
          title={messages.overview.cards.gpu}
          icon={<Gauge aria-hidden="true" size={16} />}
          reading={gpuRead}
          detail={gpuDetail(telemetry, language, messages)}
          language={language}
          messages={messages}
        />
        <SystemCard telemetry={telemetry} />
      </div>

      <ProcessCard telemetry={telemetry} />

      <p className="flex items-center gap-1.5 text-[11px] text-[var(--text-muted)]">
        <Timer aria-hidden="true" size={12} />
        {messages.overview.seriesNote}
      </p>
    </div>
  );
}
