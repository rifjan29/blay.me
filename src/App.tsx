import { LoaderCircle, RefreshCw, TriangleAlert } from "lucide-react";
import { useLayoutEffect, type ReactNode } from "react";
import { BlayMark } from "./components/ui/BlayMark";
import { LocaleProvider, useLocale } from "./i18n/LocaleProvider";
import { useBootstrap } from "./lib/useBootstrap";
import { ThemeProvider } from "./theme/ThemeProvider";
import { themeFromId, type ThemeSelection } from "./theme/themes";
import { DashboardApp } from "./windows/DashboardApp";
import { PetApp } from "./windows/PetApp";
import { RelaxApp } from "./windows/RelaxApp";
import { WidgetApp } from "./windows/WidgetApp";

function CenteredState({
  title,
  body,
  action,
  busy = false,
  startingLabel,
}: {
  title: string;
  body: string;
  action?: ReactNode;
  busy?: boolean;
  startingLabel?: string;
}) {
  return (
    <div className="grid min-h-screen place-items-center p-5">
      <div className="blay-shell w-full max-w-md p-6 text-center">
        <div className="flex justify-center">
          <BlayMark size={44} />
        </div>
        <h1 className="mt-4 text-lg font-bold tracking-tight text-[var(--text-primary)]">
          {title}
        </h1>
        <p className="mt-2 text-[13px] leading-relaxed text-[var(--text-secondary)]">
          {body}
        </p>
        {busy ? (
          <div
            role="status"
            className="mt-4 inline-flex items-center gap-2 text-[12px] text-[var(--text-muted)]"
          >
            <LoaderCircle
              aria-hidden="true"
              size={14}
              className="animate-spin"
            />
            {startingLabel}
          </div>
        ) : null}
        {action ? <div className="mt-4 flex justify-center">{action}</div> : null}
      </div>
    </div>
  );
}

function getWindowType(): "main" | "widget" | "relax" | "pet" {
  if (typeof window === "undefined") return "main";
  const params = new URLSearchParams(window.location.search);
  const value = params.get("window");
  if (
    value === "widget" ||
    value === "relax" ||
    value === "pet" ||
    value === "main"
  ) {
    return value;
  }
  return "main";
}

export default function App() {
  const { state, retry } = useBootstrap();
  const { messages } = useLocale();
  const windowType = getWindowType();

  useLayoutEffect(() => {
    document.documentElement.dataset.window = windowType;
  }, [windowType]);

  if (windowType === "pet" && state.status !== "ready") {
    return <div className="pet-root" aria-hidden="true" />;
  }

  if (state.status === "loading") {
    return (
      <CenteredState
        title={messages.app.loadingTitle}
        body={messages.app.loadingBody}
        startingLabel={messages.app.startingServices}
        busy
      />
    );
  }

  if (state.status === "error") {
    return (
      <CenteredState
        title={messages.app.unavailableTitle}
        body={state.message}
        action={
          <button
            type="button"
            className="blay-button blay-button-primary"
            onClick={retry}
          >
            <RefreshCw aria-hidden="true" size={14} />
            {messages.app.retry}
          </button>
        }
      />
    );
  }

  const payload = state.data;
  const activeTheme: ThemeSelection | null = themeFromId(payload.activeTheme.id);
  if (!activeTheme) {
    if (windowType === "pet") {
      return <div className="pet-root" aria-hidden="true" />;
    }
    return (
      <CenteredState
        title={messages.app.invalidThemeTitle}
        body={messages.app.invalidThemeBody}
        action={
          <span className="inline-flex items-center gap-1.5 text-[12px] text-[var(--danger)]">
            <TriangleAlert aria-hidden="true" size={14} />
            {messages.app.invalidThemeAction}
          </span>
        }
      />
    );
  }

  return (
    <LocaleProvider initialLanguage={payload.settings.language}>
      <ThemeProvider
        initialTheme={activeTheme}
        initialFollowSystem={payload.themeFollowsSystem}
      >
        {windowType === "widget" && (
          <WidgetApp
            initialTelemetry={payload.initialTelemetry}
            initialGeometry={payload.widgetGeometry}
            initialWellbeing={payload.initialWellbeing}
            transparencySupported={payload.transparencySupported}
          />
        )}
        {windowType === "relax" && (
          <RelaxApp
            initialGeometry={payload.widgetGeometry}
            settings={payload.settings}
            initialWellbeing={payload.initialWellbeing}
          />
        )}
        {windowType === "pet" && (
          <PetApp
            settings={payload.settings}
            initialWellbeing={payload.initialWellbeing}
            monitors={payload.monitors}
          />
        )}
        {windowType === "main" && <DashboardApp payload={payload} />}
      </ThemeProvider>
    </LocaleProvider>
  );
}
