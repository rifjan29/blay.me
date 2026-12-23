import {
  Bell,
  CloudSun,
  Code2,
  Flame,
  LayoutGrid,
  MoonStar,
  Settings,
  X,
} from "lucide-react";
import type { ReactNode } from "react";
import {
  DEFAULT_COMPANION_CONFIG,
  type CompanionController,
} from "../../hooks/useCompanion";
import type { Language } from "../../lib/ipc/types";
import { CompanionSettingsTab } from "./CompanionSettingsTab";
import { DeveloperTab } from "./DeveloperTab";
import { FocusTab } from "./FocusTab";
import { LifeTab } from "./LifeTab";
import { OverviewTab } from "./OverviewTab";
import { PrayerTab } from "./PrayerTab";
import { WeatherTab } from "./WeatherTab";

export type CompanionTabId =
  | "overview"
  | "life"
  | "prayer"
  | "weather"
  | "focus"
  | "developer"
  | "settings";

interface CompanionPanelProps {
  companion: CompanionController;
  language: Language;
  activeTab: CompanionTabId;
  onSelectTab: (tab: CompanionTabId) => void;
  onClose: () => void;
  onOpenRelax: () => void;
}

interface TabDef {
  id: CompanionTabId;
  labelId: string;
  labelEn: string;
  icon: ReactNode;
}

const ALL_TABS: TabDef[] = [
  {
    id: "overview",
    labelId: "Ringkas",
    labelEn: "Overview",
    icon: <LayoutGrid aria-hidden="true" size={12} />,
  },
  {
    id: "life",
    labelId: "Harian",
    labelEn: "Life",
    icon: <Bell aria-hidden="true" size={12} />,
  },
  {
    id: "prayer",
    labelId: "Salat",
    labelEn: "Prayer",
    icon: <MoonStar aria-hidden="true" size={12} />,
  },
  {
    id: "weather",
    labelId: "Cuaca",
    labelEn: "Weather",
    icon: <CloudSun aria-hidden="true" size={12} />,
  },
  {
    id: "focus",
    labelId: "Fokus",
    labelEn: "Focus",
    icon: <Flame aria-hidden="true" size={12} />,
  },
  {
    id: "developer",
    labelId: "Dev",
    labelEn: "Dev",
    icon: <Code2 aria-hidden="true" size={12} />,
  },
  {
    id: "settings",
    labelId: "Atur",
    labelEn: "Settings",
    icon: <Settings aria-hidden="true" size={12} />,
  },
];

export function CompanionPanel({
  companion,
  language,
  activeTab,
  onSelectTab,
  onClose,
  onOpenRelax,
}: CompanionPanelProps) {
  const isId = language === "id";
  const cfg = companion.state?.config ?? DEFAULT_COMPANION_CONFIG;
  const modules = cfg.modules;

  const visibleTabs = ALL_TABS.filter((tab) => {
    if (tab.id === "overview" || tab.id === "settings") return true;
    return modules[tab.id];
  });

  const resolvedTab: CompanionTabId = visibleTabs.some(
    (t) => t.id === activeTab,
  )
    ? activeTab
    : "overview";

  return (
    <aside
      aria-label={isId ? "Panel Companion blay.me" : "blay.me Companion Panel"}
      data-testid="companion-panel"
      onPointerDown={(e) => e.stopPropagation()}
      onMouseDown={(e) => e.stopPropagation()}
      onClick={(e) => e.stopPropagation()}
      className="flex h-full min-h-0 w-[352px] shrink-0 flex-col border-l border-[var(--border-color)] pl-3"
    >
      {/* Panel Header */}
      <div className="flex shrink-0 items-center justify-between gap-2 pb-1.5">
        <div className="flex items-center gap-1.5">
          <span className="text-[11px] font-bold tracking-tight text-[var(--text-primary)]">
            {isId ? "Companion Panel" : "Companion Panel"}
          </span>
          <span className="rounded-full border border-[var(--accent-border)] bg-[var(--accent-soft)] px-1.5 py-0.5 text-[9px] font-semibold uppercase text-[var(--accent)]">
            {cfg.activityMode === "fokus"
              ? isId
                ? "Fokus"
                : "Focus"
              : isId
                ? "Santai"
                : "Relaxed"}
          </span>
        </div>
        <button
          type="button"
          aria-label={isId ? "Tutup panel companion" : "Close companion panel"}
          onClick={onClose}
          className="grid h-6 w-6 place-items-center rounded-lg text-[var(--text-secondary)] hover:bg-[var(--surface-tile-hover)] hover:text-[var(--text-primary)]"
        >
          <X aria-hidden="true" size={13} />
        </button>
      </div>

      {/* Tab Navigation Bar */}
      <nav
        aria-label={isId ? "Navigasi modul" : "Module navigation"}
        className="mb-2 flex shrink-0 flex-wrap items-center gap-1"
      >
        {visibleTabs.map((tab) => {
          const active = tab.id === resolvedTab;
          return (
            <button
              key={tab.id}
              type="button"
              role="tab"
              aria-selected={active}
              onClick={() => onSelectTab(tab.id)}
              className={[
                "inline-flex items-center gap-1 rounded-[var(--radius-button)] border px-2 py-1 text-[10px] font-semibold transition",
                active
                  ? "border-[var(--accent-border)] bg-[var(--accent)] text-[var(--accent-text)]"
                  : "border-[var(--border-color)] bg-[var(--surface-tile)] text-[var(--text-secondary)] hover:bg-[var(--surface-tile-hover)] hover:text-[var(--text-primary)]",
              ].join(" ")}
            >
              {tab.icon}
              <span>{isId ? tab.labelId : tab.labelEn}</span>
            </button>
          );
        })}
      </nav>

      {/* Error banner */}
      {companion.error ? (
        <div
          role="alert"
          className="mb-2 flex items-center justify-between gap-2 rounded-[var(--radius-button)] border border-[var(--danger)] bg-[var(--danger-soft)] px-2 py-1 text-[10px] text-[var(--text-primary)]"
        >
          <span className="truncate">{companion.error}</span>
          <button
            type="button"
            onClick={companion.clearError}
            className="shrink-0 text-[var(--text-secondary)]"
          >
            <X aria-hidden="true" size={11} />
          </button>
        </div>
      ) : null}

      {/* Scrollable Active Tab Content */}
      <div className="min-h-0 flex-1 overflow-y-auto pr-0.5">
        {resolvedTab === "overview" ? (
          <OverviewTab
            companion={companion}
            language={language}
            onJumpTab={onSelectTab}
            onOpenRelax={onOpenRelax}
          />
        ) : resolvedTab === "life" ? (
          <LifeTab companion={companion} language={language} />
        ) : resolvedTab === "prayer" ? (
          <PrayerTab companion={companion} language={language} />
        ) : resolvedTab === "weather" ? (
          <WeatherTab companion={companion} language={language} />
        ) : resolvedTab === "focus" ? (
          <FocusTab
            companion={companion}
            language={language}
            onOpenRelax={onOpenRelax}
          />
        ) : resolvedTab === "developer" ? (
          <DeveloperTab companion={companion} language={language} />
        ) : (
          <CompanionSettingsTab companion={companion} language={language} />
        )}
      </div>
    </aside>
  );
}
