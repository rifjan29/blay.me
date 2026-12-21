import {
  Eye,
  EyeOff,
  HeartPulse,
  LayoutDashboard,
  Minimize2,
  Settings2,
  ShieldAlert,
  ShieldCheck,
  Sparkles,
  X,
} from "lucide-react";
import { useEffect, useState, type ReactNode } from "react";
import { BlayMark } from "../components/ui/BlayMark";
import { OverviewPanel } from "../features/dashboard/OverviewPanel";
import { SettingsPanel } from "../features/dashboard/SettingsPanel";
import { ToastHost } from "../features/wellbeing/ToastHost";
import { WellbeingPanel } from "../features/wellbeing/WellbeingPanel";
import { useHealth } from "../hooks/useHealth";
import { useSettings } from "../hooks/useSettings";
import { useTelemetry } from "../hooks/useTelemetry";
import { useWellbeing } from "../hooks/useWellbeing";
import { useWindowManager } from "../hooks/useWindowManager";
import { useLocale } from "../i18n/LocaleProvider";
import { listenNavigate } from "../lib/ipc/events";
import type { BootstrapPayload, Language } from "../lib/ipc/types";
import { useTheme } from "../theme/useTheme";

type DashboardView = "overview" | "settings" | "wellbeing";

function initialViewFromLocation(): DashboardView {
  if (typeof window === "undefined") return "overview";
  const requested = new URLSearchParams(window.location.search).get("view");
  if (
    requested === "overview" ||
    requested === "settings" ||
    requested === "wellbeing"
  ) {
    return requested;
  }
  return "overview";
}

interface DashboardAppProps {
  payload: BootstrapPayload;
}

export function DashboardApp({ payload }: DashboardAppProps) {
  const { theme } = useTheme();
  const { language, messages } = useLocale();
  const [view, setView] = useState<DashboardView>(initialViewFromLocation);
  const { telemetry, error: telemetryError } = useTelemetry(
    payload.initialTelemetry,
  );
  const settingsState = useSettings(payload.settings);
  const wellbeingState = useWellbeing(payload.initialWellbeing);
  const healthState = useHealth();
  const windowManager = useWindowManager(payload.widgetGeometry);
  const { settings } = settingsState;
  const [storageNoticeDismissed, setStorageNoticeDismissed] = useState(false);
  const showStorageNotice =
    !storageNoticeDismissed && payload.storageStatus.status !== "healthy";
  // Settings write errors and window-command errors share one dismissible
  // banner so failures from sidebar actions are visible on any tab.
  const commandError = settingsState.error ?? windowManager.error;
  const clearCommandError = () => {
    settingsState.clearError();
    windowManager.clearError();
  };

  const navItems: Array<{
    id: DashboardView;
    label: string;
    icon: ReactNode;
  }> = [
    {
      id: "overview",
      label: messages.app.navOverview,
      icon: <LayoutDashboard aria-hidden="true" size={16} />,
    },
    {
      id: "wellbeing",
      label: messages.app.navWellbeing,
      icon: <HeartPulse aria-hidden="true" size={16} />,
    },
    {
      id: "settings",
      label: messages.app.navSettings,
      icon: <Settings2 aria-hidden="true" size={16} />,
    },
  ];

  const viewTitle =
    view === "overview"
      ? messages.app.navOverview
      : view === "wellbeing"
        ? messages.app.navWellbeing
        : messages.app.navSettings;

  const widgetVisible = windowManager.windowState?.widgetVisible ?? false;

  const switchLanguage = (next: Language) => {
    if (next === settings.language) return;
    void settingsState.applySetting("language", next);
  };

  useEffect(() => {
    let active = true;
    let unlisten: (() => void) | undefined;
    listenNavigate((destination) => {
      if (!active) return;
      if (
        destination === "overview" ||
        destination === "settings" ||
        destination === "wellbeing"
      ) {
        setView(destination);
      }
    })
      .then((stop) => {
        if (active) unlisten = stop;
        else stop();
      })
      .catch(() => {
        /* Browser preview mode has no event bridge. */
      });
    return () => {
      active = false;
      unlisten?.();
    };
  }, []);

  return (
    <div className="min-h-screen p-3 sm:p-5">
      <div className="blay-shell mx-auto flex min-h-[calc(100vh-1.5rem)] max-w-[1280px] overflow-hidden sm:min-h-[calc(100vh-2.5rem)]">
        <aside className="blay-sidebar hidden w-56 shrink-0 flex-col p-4 md:flex lg:w-60">
          <div className="flex items-center gap-3 px-1">
            <BlayMark size={36} />
            <div className="min-w-0">
              <div className="text-[15px] font-bold tracking-tight text-[var(--text-primary)]">
                blay.me
              </div>
              <div className="truncate text-[11px] text-[var(--text-muted)]">
                {messages.app.tagline}
              </div>
            </div>
          </div>

          <nav aria-label="Primary" className="mt-7">
            <div className="px-2 text-[10px] font-semibold uppercase tracking-[0.14em] text-[var(--text-muted)]">
              {messages.app.navWorkspace}
            </div>
            <ul className="mt-2 space-y-1">
              {navItems.map((item) => {
                const active = view === item.id;
                return (
                  <li key={item.id}>
                    <button
                      type="button"
                      aria-current={active ? "page" : undefined}
                      onClick={() => setView(item.id)}
                      className={[
                        "flex min-h-9 w-full items-center justify-between gap-2 rounded-[var(--radius-button)] px-2.5 text-left text-[13px] transition",
                        active
                          ? "bg-[var(--accent-soft)] font-semibold text-[var(--accent)]"
                          : "text-[var(--text-secondary)] hover:bg-[var(--surface-track)] hover:text-[var(--text-primary)]",
                      ].join(" ")}
                    >
                      <span className="flex items-center gap-2">
                        {item.icon}
                        {item.label}
                      </span>
                    </button>
                  </li>
                );
              })}
            </ul>
          </nav>

          <div className="mt-5 space-y-1.5 px-2">
            <button
              type="button"
              onClick={windowManager.openRelax}
              className="blay-button w-full justify-start text-[12px]"
            >
              <Sparkles aria-hidden="true" size={14} />
              {messages.app.openRelax}
            </button>
            <button
              type="button"
              onClick={
                widgetVisible
                  ? windowManager.hideWidget
                  : windowManager.showWidget
              }
              className="blay-button w-full justify-start text-[12px]"
            >
              {widgetVisible ? (
                <EyeOff aria-hidden="true" size={14} />
              ) : (
                <Eye aria-hidden="true" size={14} />
              )}
              {widgetVisible
                ? messages.app.hideWidget
                : messages.app.showWidget}
            </button>
            <button
              type="button"
              onClick={windowManager.minimizeToWidget}
              className="blay-button w-full justify-start text-[12px]"
            >
              <Minimize2 aria-hidden="true" size={14} />
              {messages.app.minimizeToWidget}
            </button>
          </div>

          <div className="mt-auto space-y-2 pt-6">
            <div className="flex items-center gap-2 rounded-[var(--radius-button)] bg-[var(--surface-track)] px-2.5 py-2 text-[11px] text-[var(--text-secondary)]">
              <ShieldCheck
                aria-hidden="true"
                size={14}
                className="text-[var(--accent)]"
              />
              {messages.app.localOnlyBadge}
            </div>
            <p className="px-1 text-[10px] leading-relaxed text-[var(--text-muted)]">
              {messages.app.localOnlyNote}
            </p>
          </div>
        </aside>

        <div className="flex min-w-0 flex-1 flex-col">
          <header className="blay-rule-bottom flex items-center justify-between gap-3 px-4 py-3.5 sm:px-6">
            <div className="flex min-w-0 items-center gap-2.5 md:hidden">
              <BlayMark size={28} />
              <span className="text-[14px] font-bold tracking-tight">blay.me</span>
            </div>
            <div className="hidden min-w-0 md:block">
              <span className="text-[13px] font-semibold text-[var(--text-primary)]">
                {viewTitle}
              </span>
              <span className="mx-2 text-[var(--text-muted)]">/</span>
              <span className="text-[12px] text-[var(--text-muted)]">
                {messages.app.displayModes[settings.displayMode]} · widget{" "}
                {settings.widgetAlwaysOnTop
                  ? messages.app.widgetOnTop
                  : messages.app.widgetNormal}
              </span>
            </div>
            <div className="flex shrink-0 items-center gap-2">
              <div
                role="group"
                aria-label={messages.app.languageLabel}
                className="inline-flex overflow-hidden rounded-[var(--radius-button)] border border-[var(--border-strong-color)] bg-[var(--surface-track)] p-0.5 text-[11px] font-semibold"
              >
                {(["id", "en"] as const).map((code) => {
                  const active = (settings.language ?? language) === code;
                  return (
                    <button
                      key={code}
                      type="button"
                      aria-pressed={active}
                      disabled={settingsState.savingKey === "language"}
                      onClick={() => switchLanguage(code)}
                      className={[
                        "rounded-[calc(var(--radius-button)-2px)] px-2 py-0.5 uppercase transition",
                        active
                          ? "bg-[var(--accent)] text-[var(--accent-text)]"
                          : "text-[var(--text-secondary)] hover:text-[var(--text-primary)]",
                      ].join(" ")}
                    >
                      {code}
                    </button>
                  );
                })}
              </div>
              <span className="blay-badge blay-badge-neutral hidden sm:inline-flex">
                {messages.app.displayModes[settings.displayMode]}
              </span>
              <span className="blay-badge">{theme.name}</span>
            </div>
          </header>

          <nav
            aria-label="Primary"
            className="flex gap-1 overflow-x-auto border-b border-[var(--border-strong-color)] px-3 py-2 md:hidden"
          >
            {navItems.map((item) => {
              const active = view === item.id;
              return (
                <button
                  key={item.id}
                  type="button"
                  aria-current={active ? "page" : undefined}
                  onClick={() => setView(item.id)}
                  className={[
                    "inline-flex min-h-8 shrink-0 items-center gap-1.5 rounded-[var(--radius-button)] px-2.5 text-[12px]",
                    active
                      ? "bg-[var(--accent-soft)] font-semibold text-[var(--accent)]"
                      : "text-[var(--text-secondary)]",
                  ].join(" ")}
                >
                  {item.icon}
                  {item.label}
                </button>
              );
            })}
          </nav>

          <main className="flex-1 px-4 py-5 sm:px-6 sm:py-6">
            {showStorageNotice ? (
              <div
                role="alert"
                data-storage-status={payload.storageStatus.status}
                className="mb-4 flex items-start justify-between gap-3 rounded-[var(--radius-card)] border border-[var(--warn)] bg-[var(--warn-soft)] px-3 py-2.5 text-[12px] text-[var(--text-primary)]"
              >
                <span className="flex items-start gap-2">
                  <ShieldAlert
                    aria-hidden="true"
                    size={15}
                    className="mt-0.5 shrink-0 text-[var(--warn)]"
                  />
                  <span>
                    {payload.storageStatus.status === "recovered_from_corruption"
                      ? messages.app.storageRecovered(
                          payload.storageStatus.detail ?? "blay.db.corrupt",
                        )
                      : messages.app.storageDegraded(
                          payload.storageStatus.detail,
                        )}
                  </span>
                </span>
                <button
                  type="button"
                  aria-label={messages.app.dismissNotice}
                  onClick={() => setStorageNoticeDismissed(true)}
                  className="rounded p-0.5 text-[var(--text-secondary)] hover:text-[var(--text-primary)]"
                >
                  <X aria-hidden="true" size={14} />
                </button>
              </div>
            ) : null}

            {commandError ? (
              <div
                role="alert"
                className="mb-4 flex items-start justify-between gap-3 rounded-[var(--radius-card)] border border-[var(--danger)] bg-[var(--danger-soft)] px-3 py-2 text-[12px] text-[var(--text-primary)]"
              >
                <span>{commandError}</span>
                <button
                  type="button"
                  aria-label={messages.app.dismissError}
                  onClick={clearCommandError}
                  className="rounded p-0.5 text-[var(--text-secondary)] hover:text-[var(--text-primary)]"
                >
                  <X aria-hidden="true" size={14} />
                </button>
              </div>
            ) : null}

            {view === "overview" ? (
              <>
                <header className="mb-4 flex flex-wrap items-end justify-between gap-3">
                  <div>
                    <h1
                      id="hero-heading"
                      className="text-xl font-bold tracking-tight text-[var(--text-primary)] sm:text-2xl"
                    >
                      {messages.overview.heading}
                    </h1>
                    <p className="mt-1 max-w-2xl text-[12px] leading-relaxed text-[var(--text-secondary)]">
                      {messages.overview.subtitle}
                    </p>
                  </div>
                </header>
                <OverviewPanel
                  telemetry={telemetry}
                  error={telemetryError}
                  health={healthState.health}
                  healthLoading={healthState.loading}
                  healthError={healthState.error}
                  onHealthRetry={healthState.refresh}
                />
              </>
            ) : null}

            {view === "settings" ? (
              <SettingsPanel
                settings={settings}
                savingKey={settingsState.savingKey}
                applySetting={settingsState.applySetting}
                geometry={windowManager.geometry}
                setWidth={windowManager.setWidth}
                setOpacityPercent={windowManager.setOpacityPercent}
                setAlwaysOnTop={windowManager.setAlwaysOnTop}
                capabilities={payload.capabilities}
                environmentNotes={payload.environmentNotes}
                windowPositioningSupported={payload.windowPositioningSupported}
                monitors={payload.monitors}
                quit={windowManager.quit}
                onSettingsRestored={settingsState.adoptSettings}
              />
            ) : null}

            {view === "wellbeing" ? (
              <WellbeingPanel
                controller={wellbeingState}
                settings={settings}
                savingKey={settingsState.savingKey}
                applySetting={settingsState.applySetting}
                health={healthState.health}
                healthLoading={healthState.loading}
                healthError={healthState.error}
              />
            ) : null}
          </main>

          <footer className="blay-rule-top flex flex-wrap items-center justify-between gap-2 px-4 py-3 text-[11px] text-[var(--text-muted)] sm:px-6">
            <span>blay.me v{payload.appVersion}</span>
            <span>
              {theme.name} · {theme.color} / {theme.surface}
            </span>
          </footer>
        </div>
      </div>
      <ToastHost
        onStartBreak={() => void wellbeingState.startBreak()}
        onSnooze={() => void wellbeingState.snooze()}
        onDismiss={() => void wellbeingState.dismiss()}
      />
    </div>
  );
}
