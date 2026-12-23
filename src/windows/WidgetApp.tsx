import {
  CloudRain,
  Coffee,
  EyeOff,
  Flame,
  GripHorizontal,
  Heart,
  LayoutDashboard,
  Maximize2,
  MessageCircle,
  Minus,
  PanelRightClose,
  PanelRightOpen,
  Pause,
  Play,
  SlidersHorizontal,
  Square,
  Volume2,
  VolumeX,
  Wind,
  X,
} from "lucide-react";
import {
  useCallback,
  useEffect,
  useRef,
  useState,
  type KeyboardEvent as ReactKeyboardEvent,
  type MouseEvent as ReactMouseEvent,
  type PointerEvent as ReactPointerEvent,
  type ReactNode,
} from "react";
import { BlayMark } from "../components/ui/BlayMark";
import {
  BlayMascot3D,
  type BreathingPhase,
  type MascotMood,
  type MascotReaction,
} from "../components/ui/BlayMascot3D";
import { Sparkline } from "../components/ui/Sparkline";
import {
  CompanionPanel,
  type CompanionTabId,
} from "../features/companion/CompanionPanel";
import {
  AmbientAudioEngine,
  DEFAULT_SOUNDSCAPE,
  SOUNDSCAPES,
  type SoundscapeId,
} from "../features/relax/audio";
import {
  batteryCharging,
  batteryPercent,
  cpuFrequency,
  cpuUsage,
  memoryPercent,
  networkRates,
  storagePercent,
  thermalHottest,
  type Reading,
} from "../features/telemetry/reading";
import { useCompanion } from "../hooks/useCompanion";
import { useTelemetry } from "../hooks/useTelemetry";
import {
  WIDGET_OPACITY_MAX,
  WIDGET_OPACITY_MIN,
  WIDGET_WIDTH_MAX,
  WIDGET_WIDTH_MIN,
  WIDGET_WIDTH_PRESETS,
  useWindowManager,
} from "../hooks/useWindowManager";
import { useLocale } from "../i18n/LocaleProvider";
import type { Messages } from "../i18n/messages";
import {
  awardBond,
  bondRankFor,
  contextualGreeting,
  detectTimeMoment,
  loadCompanionProfile,
  sanitizeName,
  saveCompanionProfile,
  type CheckInMood,
  type CompanionProfile,
} from "../lib/companion";
import { focusStart, focusStop } from "../lib/ipc/commands";
import { errorMessage } from "../lib/ipc/errors";
import { listenWellbeingUpdate } from "../lib/ipc/events";
import type {
  CompanionAlertEvent,
  Language,
  TelemetryUpdateDto,
  WellbeingStateDto,
  WidgetGeometryDto,
} from "../lib/ipc/types";
import { soundEffects } from "../lib/soundEffects";
import { formatBytes, formatRateShort, reasonLabel } from "../lib/telemetry";
import {
  formatCountdown,
  formatHoursMinutes,
  ratioPercent,
} from "../lib/wellbeing";

interface WidgetAppProps {
  initialTelemetry: TelemetryUpdateDto;
  initialGeometry: WidgetGeometryDto;
  initialWellbeing?: WellbeingStateDto;
  transparencySupported?: boolean;
}

type MetricTone = "normal" | "warn" | "danger";

const TONE_TEXT_CLASS: Record<MetricTone, string> = {
  normal: "text-[var(--text-primary)]",
  warn: "text-[var(--warn)]",
  danger: "text-[var(--danger)]",
};

const TONE_BAR_CLASS: Record<MetricTone, string> = {
  normal: "bg-[var(--accent)]",
  warn: "bg-[var(--warn)]",
  danger: "bg-[var(--danger)]",
};

const TONE_DOT_CLASS: Record<MetricTone, string> = {
  normal: "bg-[var(--accent)]",
  warn: "bg-[var(--warn)]",
  danger: "bg-[var(--danger)]",
};

function toneStrokeVar(tone: MetricTone, fallback: string): string {
  if (tone === "danger") return "var(--danger)";
  if (tone === "warn") return "var(--warn)";
  return fallback;
}

function thresholdTone(
  reading: Reading<number>,
  warnAt: number,
  dangerAt: number,
): MetricTone {
  if (reading.status !== "available") return "normal";
  if (reading.value >= dangerAt) return "danger";
  if (reading.value >= warnAt) return "warn";
  return "normal";
}

function pickVerdict(
  w: Messages["widget"],
  args: {
    hasSnapshot: boolean;
    cpu: Reading<number>;
    ram: Reading<number>;
    temp: Reading<number>;
    battery: Reading<number>;
    isCharging: boolean;
    breakDue: boolean;
    focusActive: boolean;
  },
): { badge: string; line: string; tone: MetricTone } {
  if (!args.hasSnapshot) {
    return { ...w.verdicts.pending, tone: "normal" };
  }
  if (!args.isCharging && args.battery.status === "available" && args.battery.value <= 15) {
    return { ...w.verdicts.batteryLow, tone: "danger" };
  }
  if (args.temp.status === "available" && args.temp.value >= 84) {
    return { ...w.verdicts.hot, tone: "danger" };
  }
  if (args.cpu.status === "available" && args.cpu.value >= 88) {
    return { ...w.verdicts.cpuHigh, tone: "danger" };
  }
  if (args.ram.status === "available" && args.ram.value >= 90) {
    return { ...w.verdicts.ramHigh, tone: "danger" };
  }
  if (args.breakDue) {
    return { ...w.verdicts.breakDue, tone: "warn" };
  }
  if (
    (args.cpu.status === "available" && args.cpu.value >= 75) ||
    (args.ram.status === "available" && args.ram.value >= 80) ||
    (args.temp.status === "available" && args.temp.value >= 76)
  ) {
    return { ...w.verdicts.warm, tone: "warn" };
  }
  if (args.focusActive) {
    return { ...w.verdicts.focus, tone: "normal" };
  }
  return { ...w.verdicts.chill, tone: "normal" };
}

function WidgetIconButton({
  label,
  tooltip,
  highlight = false,
  onClick,
  children,
}: {
  label: string;
  tooltip?: string;
  highlight?: boolean;
  onClick: () => void;
  children: ReactNode;
}) {
  return (
    <button
      type="button"
      aria-label={label}
      title={tooltip ?? label}
      onPointerDown={(event) => event.stopPropagation()}
      onMouseDown={(event) => event.stopPropagation()}
      onClick={(event) => {
        event.stopPropagation();
        onClick();
      }}
      className={[
        "grid h-6.5 w-6.5 shrink-0 place-items-center rounded-lg transition-colors duration-150",
        highlight
          ? "bg-[var(--accent-soft)] text-[var(--accent)] ring-1 ring-[var(--accent-border)]"
          : "text-[var(--text-secondary)] hover:bg-[var(--surface-tile-hover)] hover:text-[var(--text-primary)]",
      ].join(" ")}
    >
      {children}
    </button>
  );
}

interface StatRowProps {
  id: "cpu" | "ram" | "net";
  label: string;
  tooltip: string;
  reading: Reading<string>;
  detail?: string;
  tone?: MetricTone;
  series?: number[];
  defaultStrokeVar: string;
  language: Language;
  pendingText: string;
  naText: string;
}

function StatRow({
  id,
  label,
  tooltip,
  reading,
  detail,
  tone = "normal",
  series = [],
  defaultStrokeVar,
  language,
  pendingText,
  naText,
}: StatRowProps) {
  const strokeVar = toneStrokeVar(tone, defaultStrokeVar);
  const valueText =
    reading.status === "available"
      ? reading.value
      : reading.status === "unavailable"
        ? naText
        : pendingText;

  return (
    <div
      data-metric={id}
      data-status={reading.status}
      data-tone={tone}
      title={tooltip}
      className="flex min-w-0 items-center justify-between gap-2.5 py-1"
    >
      <div className="min-w-0 flex-1">
        <div className="flex items-baseline gap-1.5">
          <span className="text-[10px] font-medium uppercase tracking-[0.07em] text-[var(--text-muted)]">
            {label}
          </span>
          <span
            className={[
              "truncate text-[14px] font-bold tabular-nums leading-tight tracking-[-0.01em]",
              reading.status === "available"
                ? TONE_TEXT_CLASS[tone]
                : reading.status === "unavailable"
                  ? "text-[var(--danger)]"
                  : "text-[var(--text-muted)]",
            ].join(" ")}
          >
            {valueText}
          </span>
        </div>
        {reading.status === "available" && detail ? (
          <div className="mt-0.5 truncate text-[10px] leading-tight text-[var(--text-muted)]">
            {detail}
          </div>
        ) : reading.status === "unavailable" ? (
          <div className="mt-0.5 truncate text-[10px] leading-tight text-[var(--text-muted)]">
            {reasonLabel(reading.reason, language)}
          </div>
        ) : null}
      </div>

      <div className="h-6.5 w-24 shrink-0 sm:w-28">
        {series.length >= 2 ? (
          <Sparkline
            data={series.slice(-36)}
            width={112}
            height={26}
            className="h-6.5 w-full"
            strokeVar={strokeVar}
            filled
          />
        ) : (
          <div
            aria-hidden="true"
            className="mt-3 h-px w-full bg-[var(--border-color)]"
          />
        )}
      </div>
    </div>
  );
}

interface MiniTileProps {
  id: "disk" | "temp" | "battery";
  label: string;
  tooltip: string;
  reading: Reading<string>;
  quip?: string;
  percentBar?: number | null;
  tone?: MetricTone;
  language: Language;
  pendingText: string;
  naText: string;
}

function MiniTile({
  id,
  label,
  tooltip,
  reading,
  quip,
  percentBar = null,
  tone = "normal",
  language,
  pendingText,
  naText,
}: MiniTileProps) {
  return (
    <div
      data-metric={id}
      data-status={reading.status}
      data-tone={tone}
      title={tooltip}
      className="blay-widget-cell flex min-w-0 flex-1 flex-col justify-between gap-1 px-2.5 py-1.5"
    >
      <div className="flex items-center justify-between gap-1">
        <span className="truncate text-[9px] font-semibold uppercase tracking-[0.08em] text-[var(--text-muted)]">
          {label}
        </span>
        {tone !== "normal" && reading.status === "available" ? (
          <span
            aria-hidden="true"
            className={[
              "h-1.5 w-1.5 shrink-0 rounded-full",
              tone === "danger" ? "bg-[var(--danger)]" : "bg-[var(--warn)]",
            ].join(" ")}
          />
        ) : null}
      </div>
      {reading.status === "available" ? (
        <>
          <div className="min-w-0">
            <div
              className={[
                "truncate text-[13px] font-bold tabular-nums leading-tight tracking-[-0.01em]",
                TONE_TEXT_CLASS[tone],
              ].join(" ")}
            >
              {reading.value}
            </div>
            {quip ? (
              <div className="mt-0.5 truncate text-[9px] leading-tight text-[var(--text-muted)]">
                {quip}
              </div>
            ) : null}
          </div>
          {percentBar !== null ? (
            <div className="mt-0.5 h-[3px] w-full overflow-hidden rounded-full bg-[var(--surface-track)]">
              <div
                className={["h-full rounded-full transition-[width] duration-300", TONE_BAR_CLASS[tone]].join(" ")}
                style={{ width: `${Math.max(4, Math.min(100, percentBar))}%` }}
              />
            </div>
          ) : null}
        </>
      ) : reading.status === "unavailable" ? (
        <div className="min-w-0">
          <div className="text-[11px] font-bold leading-tight text-[var(--danger)]">
            {naText}
          </div>
          <div className="truncate text-[8px] leading-tight text-[var(--text-muted)]">
            {reasonLabel(reading.reason, language)}
          </div>
        </div>
      ) : (
        <div className="text-[10px] font-medium leading-tight text-[var(--text-muted)]">
          {pendingText}
        </div>
      )}
    </div>
  );
}

const MINI_RING_RADIUS = 13;
const MINI_RING_CIRCUMFERENCE = 2 * Math.PI * MINI_RING_RADIUS;

function MiniRing({
  percent,
  accentClass,
}: {
  percent: number;
  accentClass: string;
}) {
  const clamped = Math.max(0, Math.min(100, percent));
  const dash = (MINI_RING_CIRCUMFERENCE * clamped) / 100;
  return (
    <svg
      viewBox="0 0 34 34"
      className={`h-8 w-8 shrink-0 -rotate-90 ${accentClass}`}
      aria-hidden="true"
    >
      <circle
        cx="17"
        cy="17"
        r={MINI_RING_RADIUS}
        fill="none"
        stroke="var(--surface-track)"
        strokeWidth="3.2"
      />
      <circle
        cx="17"
        cy="17"
        r={MINI_RING_RADIUS}
        fill="none"
        stroke="currentColor"
        strokeWidth="3.2"
        strokeLinecap="round"
        strokeDasharray={`${dash} ${MINI_RING_CIRCUMFERENCE - dash}`}
      />
    </svg>
  );
}

export function WidgetApp({
  initialTelemetry,
  initialGeometry,
  initialWellbeing,
  transparencySupported = true,
}: WidgetAppProps) {
  const { language, messages } = useLocale();
  const w = messages.widget;
  const q = w.quips;

  useEffect(() => {
    soundEffects.setLanguage(language);
  }, [language]);
  const {
    telemetry,
    error: telemetryError,
    clearError: clearTelemetryError,
  } = useTelemetry(initialTelemetry);
  const {
    geometry,
    windowState,
    error: windowError,
    clearError: clearWindowError,
    startDragging,
    resizeRight,
    openDashboard,
    hideWidget,
    showWidget,
    openRelax,
    setWidth,
    setOpacityPercent,
    toggleAlwaysOnTop,
    setWidgetExpanded,
  } = useWindowManager(initialGeometry);
  const [wellbeing, setWellbeing] = useState<WellbeingStateDto | null>(
    initialWellbeing ?? null,
  );
  const [focusBusy, setFocusBusy] = useState(false);
  const [localError, setLocalError] = useState<string | null>(null);
  const [optionsOpen, setOptionsOpen] = useState(false);
  const [panelOpen, setPanelOpen] = useState(false);
  const [panelTab, setPanelTab] = useState<CompanionTabId>("overview");
  const [pokeLine, setPokeLine] = useState<string | null>(null);
  const [forcedReaction, setForcedReaction] = useState<MascotReaction | null>(
    null,
  );
  const [checkInOpen, setCheckInOpen] = useState(false);
  const [checkInAction, setCheckInAction] = useState<CheckInMood | null>(null);
  const [breathingPhase, setBreathingPhase] = useState<BreathingPhase | null>(
    null,
  );
  const [companion, setCompanion] = useState<CompanionProfile>(() =>
    loadCompanionProfile(),
  );
  const [soundEnabled, setSoundEnabled] = useState(() =>
    soundEffects.isEnabled(),
  );
  const [ambientPlaying, setAmbientPlaying] = useState(false);
  const [ambientScene, setAmbientScene] =
    useState<SoundscapeId>(DEFAULT_SOUNDSCAPE);
  const ambientEngineRef = useRef<AmbientAudioEngine | null>(null);
  const previousAlertRef = useRef<boolean | null>(null);
  const prevChargingRef = useRef<boolean | null>(null);
  const prevWellbeingStateRef = useRef<WellbeingStateDto["state"] | null>(null);
  const pokeTimerRef = useRef<number | null>(null);
  const reactionTimerRef = useRef<number | null>(null);
  const breathingTimersRef = useRef<number[]>([]);
  const pointerStart = useRef<{ x: number; y: number } | null>(null);
  const suppressClickUntil = useRef(0);
  const lastDragTrigger = useRef(0);

  const clearBreathingTimers = useCallback(() => {
    for (const id of breathingTimersRef.current) {
      window.clearTimeout(id);
    }
    breathingTimersRef.current = [];
  }, []);

  useEffect(() => {
    return () => {
      if (pokeTimerRef.current !== null) {
        window.clearTimeout(pokeTimerRef.current);
      }
      if (reactionTimerRef.current !== null) {
        window.clearTimeout(reactionTimerRef.current);
      }
      clearBreathingTimers();
      ambientEngineRef.current?.dispose();
      ambientEngineRef.current = null;
    };
  }, [clearBreathingTimers]);

  const showBubbleMessage = useCallback(
    (
      message: string,
      opts?: {
        reaction?: MascotReaction;
        durationMs?: number;
        actionMood?: CheckInMood | null;
      },
    ) => {
      setPokeLine(message);
      setCheckInAction(opts?.actionMood ?? null);
      if (pokeTimerRef.current !== null) {
        window.clearTimeout(pokeTimerRef.current);
      }
      pokeTimerRef.current = window.setTimeout(() => {
        setPokeLine(null);
        setCheckInAction(null);
        pokeTimerRef.current = null;
      }, opts?.durationMs ?? 4000);

      if (opts?.reaction) {
        setForcedReaction(opts.reaction);
        if (reactionTimerRef.current !== null) {
          window.clearTimeout(reactionTimerRef.current);
        }
        reactionTimerRef.current = window.setTimeout(() => {
          setForcedReaction(null);
          reactionTimerRef.current = null;
        }, 2800);
      }
    },
    [],
  );

  const grantCompanionBond = useCallback(
    (delta: number, patch: Partial<CompanionProfile> = {}) => {
      let leveledRank: string | null = null;
      let nick = companion.userNickname;
      setCompanion((current) => {
        nick = current.userNickname;
        const { next, rankedUp, nextRank } = awardBond(current, delta, patch);
        if (rankedUp) {
          leveledRank = w.companion.ranks[nextRank];
        }
        return next;
      });
      if (leveledRank) {
        soundEffects.play("level_up");
        showBubbleMessage(w.companion.reactions.rankUp(leveledRank, nick), {
          reaction: "celebrate",
          durationMs: 4800,
        });
      }
    },
    [companion.userNickname, showBubbleMessage, w.companion],
  );

  const handleToggleSound = useCallback(() => {
    setSoundEnabled((current) => {
      const next = !current;
      soundEffects.setEnabled(next);
      if (next) {
        soundEffects.play("blay_greet");
      } else if (ambientEngineRef.current?.isPlaying) {
        ambientEngineRef.current.pause();
        setAmbientPlaying(false);
      }
      return next;
    });
  }, []);

  const startAmbientScene = useCallback(async (scene: SoundscapeId) => {
    setLocalError(null);
    setAmbientScene(scene);
    try {
      let engine = ambientEngineRef.current;
      if (!engine) {
        engine = new AmbientAudioEngine(0.35, scene);
        ambientEngineRef.current = engine;
      } else {
        engine.setSoundscape(scene);
      }
      await engine.play();
      setAmbientPlaying(true);
    } catch (cause) {
      setAmbientPlaying(false);
      setLocalError(errorMessage(cause));
    }
  }, []);

  const handleToggleAmbient = useCallback(async () => {
    if (ambientPlaying) {
      ambientEngineRef.current?.pause();
      setAmbientPlaying(false);
      return;
    }
    await startAmbientScene(ambientScene);
  }, [ambientPlaying, ambientScene, startAmbientScene]);

  const handleSelectAmbient = useCallback((next: SoundscapeId) => {
    setAmbientScene(next);
    const engine = ambientEngineRef.current;
    if (!engine) return;
    try {
      engine.setSoundscape(next);
    } catch (cause) {
      setAmbientPlaying(false);
      setLocalError(errorMessage(cause));
    }
  }, []);

  const stopBreathing = useCallback(
    (completed = false) => {
      clearBreathingTimers();
      setBreathingPhase(null);
      if (completed) {
        soundEffects.play("blay_greet");
        showBubbleMessage(w.companion.breathing.done(companion.userNickname), {
          reaction: "love",
          durationMs: 4200,
        });
        grantCompanionBond(5);
      }
    },
    [
      clearBreathingTimers,
      companion.userNickname,
      grantCompanionBond,
      showBubbleMessage,
      w.companion.breathing,
    ],
  );

  const startBreathingBuddy = useCallback(
    (event?: ReactMouseEvent<HTMLButtonElement>) => {
      event?.stopPropagation();
      clearBreathingTimers();
      setCheckInOpen(false);
      setCheckInAction(null);
      setPokeLine(null);

      // 2 calm cycles (~18s): in 4s -> hold 2s -> out 4s -> in 4s -> out 4s
      // Start phase 1 synchronously inside the click gesture so Web Audio
      // unlocks immediately and there is zero visual flash.
      setBreathingPhase("in");
      soundEffects.play("breathe_in");

      const steps: Array<{
        atMs: number;
        phase: BreathingPhase;
        cue?: "breathe_in" | "breathe_out";
      }> = [
        { atMs: 4000, phase: "hold" },
        { atMs: 6000, phase: "out", cue: "breathe_out" },
        { atMs: 10000, phase: "in", cue: "breathe_in" },
        { atMs: 14000, phase: "out", cue: "breathe_out" },
      ];

      for (const step of steps) {
        const timerId = window.setTimeout(() => {
          setBreathingPhase(step.phase);
          if (step.cue) soundEffects.play(step.cue);
        }, step.atMs);
        breathingTimersRef.current.push(timerId);
      }
      const endId = window.setTimeout(() => {
        stopBreathing(true);
      }, 18000);
      breathingTimersRef.current.push(endId);
    },
    [clearBreathingTimers, stopBreathing],
  );

  const handleTreatCoffee = useCallback(
    (event: ReactMouseEvent<HTMLButtonElement>) => {
      event.stopPropagation();
      setCheckInOpen(false);
      const nextCount = companion.coffeeToday + 1;
      soundEffects.play("coffee");
      showBubbleMessage(
        w.companion.reactions.coffee(companion.userNickname, nextCount),
        { reaction: "coffee", durationMs: 4000 },
      );
      grantCompanionBond(3, { coffeeToday: nextCount });
    },
    [
      companion.coffeeToday,
      companion.userNickname,
      grantCompanionBond,
      showBubbleMessage,
      w.companion.reactions,
    ],
  );

  const handlePatMascot = useCallback(
    (event: ReactMouseEvent<HTMLButtonElement>) => {
      event.stopPropagation();
      setCheckInOpen(false);
      const nextPats = companion.patsToday + 1;
      soundEffects.play("pat");
      showBubbleMessage(w.companion.reactions.pat(companion.userNickname), {
        reaction: "love",
        durationMs: 3800,
      });
      grantCompanionBond(2, { patsToday: nextPats });
    },
    [
      companion.patsToday,
      companion.userNickname,
      grantCompanionBond,
      showBubbleMessage,
      w.companion.reactions,
    ],
  );

  const handleCheckInSelect = useCallback(
    (moodChoice: CheckInMood, event: ReactMouseEvent<HTMLButtonElement>) => {
      event.stopPropagation();
      setCheckInOpen(false);
      const cue =
        moodChoice === "gaspol"
          ? "mood_gas"
          : moodChoice === "mumet"
            ? "mood_dizzy"
            : "mood_sleepy";
      const reaction: MascotReaction =
        moodChoice === "gaspol"
          ? "cool"
          : moodChoice === "mumet"
            ? "love"
            : "coffee";
      soundEffects.play(cue);
      showBubbleMessage(
        w.companion.moods[moodChoice].reply(companion.userNickname),
        { reaction, durationMs: 5500, actionMood: moodChoice },
      );
      grantCompanionBond(2, { lastMood: moodChoice });
    },
    [
      companion.userNickname,
      grantCompanionBond,
      showBubbleMessage,
      w.companion.moods,
    ],
  );

  const handleUpdateCompanionName = useCallback(
    (field: "mascotName" | "userNickname", raw: string) => {
      setCompanion((current) => {
        const next = {
          ...current,
          [field]: sanitizeName(raw, field === "mascotName" ? "Blay" : "Bos"),
        };
        saveCompanionProfile(next);
        return next;
      });
    },
    [],
  );

  const handleCompanionAlert = useCallback(
    (alert: CompanionAlertEvent) => {
      showBubbleMessage(`${alert.title} — ${alert.body}`, {
        reaction: alert.kind === "focus" ? "celebrate" : undefined,
        durationMs: 6000,
      });
      if (alert.playAzan) {
        soundEffects.play("prayer_azan");
      } else if (alert.withSound) {
        soundEffects.play(alert.kind === "focus" ? "focus_done" : "alert");
      }
    },
    [showBubbleMessage],
  );

  const companionCtrl = useCompanion(handleCompanionAlert);
  const activityMode = companionCtrl.state?.config.activityMode ?? "santai";

  const setDrawerExpanded = useCallback(
    (next: boolean, tab?: CompanionTabId) => {
      if (tab) setPanelTab(tab);
      setPanelOpen(next);
      setWidgetExpanded(next);
    },
    [setWidgetExpanded],
  );

  const toggleDrawer = useCallback(() => {
    setPanelOpen((prev) => {
      const next = !prev;
      setWidgetExpanded(next);
      return next;
    });
  }, [setWidgetExpanded]);

  const handleMascotPoke = useCallback(
    (reaction: MascotReaction, pokeCount: number) => {
      soundEffects.play(reaction);
      const pokes = w.mascotPokes;
      const line =
        reaction === "annoyed"
          ? pokes.annoyed[(pokeCount - 4) % pokes.annoyed.length]!
          : reaction === "coffee"
            ? w.companion.reactions.coffee(
                companion.userNickname,
                companion.coffeeToday + 1,
              )
            : pokes[reaction];
      showBubbleMessage(line, { durationMs: 3400 });
      toggleDrawer();
    },
    [
      companion.coffeeToday,
      companion.userNickname,
      showBubbleMessage,
      toggleDrawer,
      w.companion.reactions,
      w.mascotPokes,
    ],
  );

  useEffect(() => {
    let active = true;
    let unlisten: (() => void) | undefined;
    listenWellbeingUpdate((next) => {
      if (active) setWellbeing(next);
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

  const triggerDrag = useCallback(() => {
    const now = Date.now();
    if (now - lastDragTrigger.current < 80) return;
    lastDragTrigger.current = now;
    startDragging();
  }, [startDragging]);

  const handleHeaderPointerDown = useCallback(
    (event: ReactPointerEvent<HTMLElement>) => {
      if (event.button !== 0) return;
      // Do NOT call preventDefault(): on Linux/Wayland GTK3 needs the intact
      // native button-press state for `window.begin_move_drag()` to succeed.
      triggerDrag();
    },
    [triggerDrag],
  );

  const handleHeaderMouseDown = useCallback(
    (event: ReactMouseEvent<HTMLElement>) => {
      if (event.button !== 0) return;
      triggerDrag();
    },
    [triggerDrag],
  );

  const handleBodyPointerDown = useCallback(
    (event: ReactPointerEvent<HTMLDivElement>) => {
      if (event.button !== 0) return;
      pointerStart.current = { x: event.clientX, y: event.clientY };
    },
    [],
  );

  const handleBodyPointerMove = useCallback(
    (event: ReactPointerEvent<HTMLDivElement>) => {
      if (!pointerStart.current) return;
      const dx = event.clientX - pointerStart.current.x;
      const dy = event.clientY - pointerStart.current.y;
      if (Math.hypot(dx, dy) > 4) {
        pointerStart.current = null;
        suppressClickUntil.current = Date.now() + 300;
        triggerDrag();
      }
    },
    [triggerDrag],
  );

  const handleBodyPointerUp = useCallback(() => {
    pointerStart.current = null;
  }, []);

  const handleBodyClick = useCallback(() => {
    if (Date.now() < suppressClickUntil.current) return;
    openDashboard();
  }, [openDashboard]);

  const handleBodyKeyDown = useCallback(
    (event: ReactKeyboardEvent<HTMLDivElement>) => {
      if (event.key === "Enter" || event.key === " ") {
        event.preventDefault();
        openDashboard();
      }
    },
    [openDashboard],
  );

  const collapsed = windowState?.widgetCollapsed ?? false;

  const handlePillClick = useCallback(() => {
    if (Date.now() < suppressClickUntil.current) return;
    showWidget();
  }, [showWidget]);

  const handlePillKeyDown = useCallback(
    (event: ReactKeyboardEvent<HTMLDivElement>) => {
      if (event.key === "Enter" || event.key === " ") {
        event.preventDefault();
        showWidget();
      }
    },
    [showWidget],
  );

  const handleResizePointerDown = useCallback(
    (event: ReactPointerEvent<HTMLDivElement>) => {
      if (event.button !== 0) return;
      event.stopPropagation();
      resizeRight();
    },
    [resizeRight],
  );

  const handleToggleFocus = useCallback(
    async (event: ReactMouseEvent<HTMLButtonElement>) => {
      event.stopPropagation();
      if (focusBusy) return;
      setFocusBusy(true);
      setLocalError(null);
      try {
        const wasActive =
          Boolean(wellbeing?.focus.active) || activityMode === "fokus";
        const next = wasActive ? await focusStop() : await focusStart();
        setWellbeing(next);
        if (companionCtrl.state) {
          await companionCtrl.setMode(wasActive ? "santai" : "fokus");
        }
        if (wasActive && !next.focus.active) {
          soundEffects.play("focus_done");
          showBubbleMessage(
            w.companion.reactions.focusDone(companion.userNickname),
            { reaction: "celebrate", durationMs: 4200 },
          );
          grantCompanionBond(8, {
            focusCompletedToday: companion.focusCompletedToday + 1,
          });
        } else {
          soundEffects.play(next.focus.active ? "focus_start" : "focus_stop");
        }
      } catch (cause) {
        setLocalError(errorMessage(cause));
      } finally {
        setFocusBusy(false);
      }
    },
    [
      activityMode,
      companion.focusCompletedToday,
      companion.userNickname,
      companionCtrl,
      focusBusy,
      grantCompanionBond,
      showBubbleMessage,
      w.companion.reactions,
      wellbeing?.focus.active,
    ],
  );

  const handleSelectSantaiMode = useCallback(
    async (event: ReactMouseEvent<HTMLButtonElement>) => {
      event.stopPropagation();
      if (focusBusy) return;
      setFocusBusy(true);
      setLocalError(null);
      try {
        if (wellbeing?.focus.active) {
          const next = await focusStop();
          setWellbeing(next);
        }
        if (companionCtrl.state) {
          await companionCtrl.setMode("santai");
        }
        showBubbleMessage(
          language === "id"
            ? "Mode Santai aktif — desktop bebas normal, notifikasi kalem."
            : "Relaxed Mode active — normal desktop, calm notifications.",
          { reaction: "wink", durationMs: 3200 },
        );
      } catch (cause) {
        setLocalError(errorMessage(cause));
      } finally {
        setFocusBusy(false);
      }
    },
    [companionCtrl, focusBusy, language, showBubbleMessage, wellbeing?.focus.active],
  );

  const clearErrors = useCallback(() => {
    clearWindowError();
    clearTelemetryError();
    setLocalError(null);
  }, [clearTelemetryError, clearWindowError]);

  const snapshot = telemetry?.snapshot ?? null;
  const series = telemetry?.series ?? null;
  const opacityPercent = Math.round(geometry.opacity * 100);
  const widthValue = Math.round(geometry.widthLogical);

  // Build live readings cleanly while keeping Pending vs N/A strictly honest.
  const cpuRaw: Reading<number> = snapshot
    ? cpuUsage(snapshot)
    : { status: "pending" };
  const cpuFreq = snapshot
    ? cpuFrequency(snapshot)
    : { status: "pending" as const };
  const cpuQuip =
    cpuRaw.status !== "available"
      ? null
      : cpuRaw.value >= 90
        ? q.cpuOvertime
        : cpuRaw.value >= 75
          ? q.cpuBusy
          : cpuRaw.value >= 35
            ? q.cpuNormal
            : q.cpuChill;
  const cpuDetailParts: string[] = [];
  if (cpuFreq.status === "available") {
    cpuDetailParts.push(`${(cpuFreq.value / 1000).toFixed(2)} GHz`);
  }
  if (snapshot?.system?.logicalCores) {
    cpuDetailParts.push(`${snapshot.system.logicalCores}T`);
  }
  if (cpuQuip) cpuDetailParts.push(cpuQuip);
  const cpuReading: Reading<string> =
    cpuRaw.status === "available"
      ? { status: "available", value: `${cpuRaw.value.toFixed(0)}%` }
      : cpuRaw;

  const ramRaw: Reading<number> = snapshot
    ? memoryPercent(snapshot)
    : { status: "pending" };
  const ramReading: Reading<string> =
    ramRaw.status === "available"
      ? { status: "available", value: `${ramRaw.value.toFixed(0)}%` }
      : ramRaw;
  const ramQuip =
    ramRaw.status !== "available"
      ? null
      : ramRaw.value >= 92
        ? q.ramGasping
        : ramRaw.value >= 80
          ? q.ramTight
          : ramRaw.value >= 65
            ? q.ramSafe
            : q.ramRoomy;
  const ramDetailParts: string[] = [];
  if (
    snapshot?.memory?.usedBytes.status === "available" &&
    snapshot.memory.totalBytes.status === "available"
  ) {
    ramDetailParts.push(
      `${formatBytes(snapshot.memory.usedBytes.value)} / ${formatBytes(snapshot.memory.totalBytes.value)}`,
    );
  }
  if (ramQuip) ramDetailParts.push(ramQuip);
  const ramDetail = ramDetailParts.join(" · ") || undefined;

  const netRaw = snapshot
    ? networkRates(snapshot)
    : { status: "pending" as const };
  const netReading: Reading<string> =
    netRaw.status === "available"
      ? {
          status: "available",
          value: `↓${formatRateShort(netRaw.value.rxBps)} ↑${formatRateShort(netRaw.value.txBps)}`,
        }
      : netRaw;
  const netDetail =
    netRaw.status !== "available"
      ? undefined
      : netRaw.value.rxBps + netRaw.value.txBps >= 1024 * 1024
        ? q.netFast
        : netRaw.value.rxBps + netRaw.value.txBps > 0
          ? q.netOnline
          : q.netQuiet;

  const diskRaw: Reading<number> = snapshot
    ? storagePercent(snapshot)
    : { status: "pending" };
  const diskReading: Reading<string> =
    diskRaw.status === "available"
      ? { status: "available", value: `${diskRaw.value.toFixed(0)}%` }
      : diskRaw;
  const diskQuip =
    diskRaw.status !== "available"
      ? undefined
      : diskRaw.value >= 90
        ? q.diskPacked
        : diskRaw.value >= 75
          ? q.diskFilling
          : q.diskRoomy;

  const tempRaw: Reading<number> = snapshot
    ? thermalHottest(snapshot)
    : { status: "pending" };
  const tempReading: Reading<string> =
    tempRaw.status === "available"
      ? { status: "available", value: `${tempRaw.value.toFixed(0)}°C` }
      : tempRaw;
  const tempQuip =
    tempRaw.status !== "available"
      ? undefined
      : tempRaw.value >= 88
        ? q.tempLava
        : tempRaw.value >= 78
          ? q.tempHot
          : tempRaw.value >= 60
            ? q.tempWarm
            : q.tempCool;
  const fanRpm =
    snapshot?.thermal?.fanRpm.status === "available"
      ? snapshot.thermal.fanRpm.value
      : null;
  const tempTooltip =
    fanRpm !== null && fanRpm > 0
      ? `${w.tooltips.temp} · ${q.fanFast(fanRpm)}`
      : w.tooltips.temp;

  const batteryRaw: Reading<number> = snapshot
    ? batteryPercent(snapshot)
    : { status: "pending" };
  const charging = snapshot
    ? batteryCharging(snapshot)
    : { status: "pending" as const };
  const isCharging =
    charging.status === "available" && charging.value === "charging";
  const isFull = charging.status === "available" && charging.value === "full";
  let batteryTone: MetricTone = "normal";
  if (!isCharging && batteryRaw.status === "available") {
    if (batteryRaw.value <= 10) batteryTone = "danger";
    else if (batteryRaw.value <= 20) batteryTone = "warn";
  }
  const batteryReading: Reading<string> =
    batteryRaw.status === "available"
      ? {
          status: "available",
          value: isCharging
            ? `${batteryRaw.value.toFixed(0)}% ⚡`
            : `${batteryRaw.value.toFixed(0)}%`,
        }
      : batteryRaw;
  const batteryQuip =
    batteryRaw.status !== "available"
      ? undefined
      : isFull
        ? q.batFull
        : isCharging
          ? q.batCharging
          : batteryRaw.value <= 20
            ? q.batLow
            : batteryRaw.value <= 50
              ? q.batMid
              : q.batGood;

  const breakDue = Boolean(wellbeing?.breakSchedule.reminderPending);
  const focusActive =
    Boolean(wellbeing?.focus.active) || activityMode === "fokus";
  const weatherSnap = companionCtrl.state?.config.weather.enabled
    ? companionCtrl.state.weather
    : null;
  const senseMood = companionCtrl.state?.blaySense.mood ?? null;
  const remainingBreakSecs = wellbeing
    ? Math.max(
        0,
        wellbeing.breakSchedule.intervalSecs -
          wellbeing.breakSchedule.activeSinceResetSecs,
      )
    : 0;
  const breakProgress = wellbeing
    ? ratioPercent(
        wellbeing.breakSchedule.activeSinceResetSecs,
        wellbeing.breakSchedule.intervalSecs,
      )
    : 0;

  const screenValue = !wellbeing
    ? w.pending
    : wellbeing.trackingEnabled
      ? formatHoursMinutes(wellbeing.today.activeSeconds, language)
      : w.paused;
  const screenStatus = wellbeing ? "available" : "pending";
  const screenTone: MetricTone = breakDue ? "warn" : "normal";

  const hasLiveSample =
    cpuRaw.status === "available" || ramRaw.status === "available";
  const verdict = pickVerdict(w, {
    hasSnapshot: hasLiveSample,
    cpu: cpuRaw,
    ram: ramRaw,
    temp: tempRaw,
    battery: batteryRaw,
    isCharging,
    breakDue,
    focusActive,
  });

  const mascotMood: MascotMood = !hasLiveSample
    ? "sleeping"
    : wellbeing?.state === "idle" ||
        wellbeing?.state === "locked" ||
        wellbeing?.state === "asleep"
      ? "sleepy"
      : senseMood === "celebrating"
        ? "celebrating"
        : !isCharging &&
            batteryRaw.status === "available" &&
            batteryRaw.value <= 20
          ? "low_battery"
          : verdict.tone === "danger"
            ? tempRaw.status === "available" && tempRaw.value >= 84
              ? "danger"
              : ramRaw.status === "available" && ramRaw.value >= 90
                ? "high_ram"
                : cpuRaw.status === "available" && cpuRaw.value >= 88
                  ? "high_cpu"
                  : "danger"
            : breakDue
              ? "break_time"
              : verdict.tone === "warn"
                ? "concerned"
                : focusActive
                  ? "focus"
                  : weatherSnap?.isRainingNow || weatherSnap?.rainApproaching
                    ? "rainy"
                    : senseMood === "excited"
                      ? "excited"
                      : "chill";

  // Play one gentle chime (rate-limited by a 5-min cooldown) when transitioning
  // into a critical thermal/battery/load state or break-due state.
  const alertActive = verdict.tone === "danger" || breakDue;
  useEffect(() => {
    if (previousAlertRef.current === false && alertActive) {
      soundEffects.play("alert");
    }
    previousAlertRef.current = alertActive;
  }, [alertActive]);

  // Context-aware charger plug/unplug reaction.
  useEffect(() => {
    if (charging.status !== "available") return;
    if (prevChargingRef.current !== null && prevChargingRef.current !== isCharging) {
      if (isCharging) {
        soundEffects.play("charger");
        showBubbleMessage(
          w.companion.reactions.chargerIn(companion.userNickname),
          { reaction: "celebrate", durationMs: 4400 },
        );
      } else {
        showBubbleMessage(
          w.companion.reactions.chargerOut(companion.userNickname),
          { reaction: "wink", durationMs: 3600 },
        );
      }
    }
    prevChargingRef.current = isCharging;
  }, [
    charging.status,
    companion.userNickname,
    isCharging,
    showBubbleMessage,
    w.companion.reactions,
  ]);

  // Context-aware welcome-back greeting when returning from idle/locked/asleep.
  const currentWellbeingState = wellbeing?.state ?? null;
  useEffect(() => {
    if (!currentWellbeingState) return;
    const prev = prevWellbeingStateRef.current;
    if (
      prev !== null &&
      (prev === "idle" || prev === "locked" || prev === "asleep") &&
      currentWellbeingState === "active"
    ) {
      soundEffects.play("welcome_back");
      showBubbleMessage(
        w.companion.reactions.welcomeBack(companion.userNickname),
        { reaction: "celebrate", durationMs: 5000 },
      );
    }
    prevWellbeingStateRef.current = currentWellbeingState;
  }, [
    companion.userNickname,
    currentWellbeingState,
    showBubbleMessage,
    w.companion.reactions,
  ]);

  const bondRankLabel = w.companion.ranks[bondRankFor(companion.bondPoints)];
  const checkInPrompt =
    contextualGreeting(
      detectTimeMoment(),
      companion.mascotName,
      companion.userNickname,
      language,
    ) ?? w.companion.moodPrompt(companion.userNickname);

  const alertMessage = localError ?? windowError ?? telemetryError;

  if (collapsed) {
    return (
      <section
        aria-label={w.ariaLabel}
        data-composited={transparencySupported ? "true" : "false"}
        data-collapsed="true"
        className="blay-widget relative flex h-screen w-screen select-none items-center overflow-hidden px-2"
        style={{ opacity: transparencySupported ? geometry.opacity : 1 }}
      >
        <div
          role="button"
          tabIndex={0}
          aria-label={w.pillAria}
          title={w.pillTitle}
          data-testid="widget-pill"
          onPointerDown={handleBodyPointerDown}
          onPointerMove={handleBodyPointerMove}
          onPointerUp={handleBodyPointerUp}
          onPointerCancel={handleBodyPointerUp}
          onClick={handlePillClick}
          onKeyDown={handlePillKeyDown}
          className="flex h-full w-full cursor-pointer items-center gap-1.5"
        >
          <BlayMark size={20} mood={mascotMood} />
          <span className="truncate text-[11px] font-bold tracking-tight text-[var(--text-primary)]">
            blay.me
          </span>
          <span className="ml-auto flex items-center gap-1">
            {cpuReading.status === "available" ? (
              <span
                className={[
                  "text-[10px] font-semibold tabular-nums",
                  TONE_TEXT_CLASS[thresholdTone(cpuRaw, 75, 90)],
                ].join(" ")}
              >
                {tempReading.status === "available"
                  ? `${cpuReading.value}·${tempReading.value}`
                  : cpuReading.value}
              </span>
            ) : null}
            <span
              aria-hidden="true"
              title={verdict.badge}
              className={[
                "h-1.5 w-1.5 shrink-0 rounded-full",
                TONE_DOT_CLASS[verdict.tone],
              ].join(" ")}
            />
            <Maximize2
              aria-hidden="true"
              size={12}
              className="shrink-0 text-[var(--text-secondary)]"
            />
          </span>
        </div>
      </section>
    );
  }

  return (
    <section
      aria-label={w.ariaLabel}
      data-composited={transparencySupported ? "true" : "false"}
      data-tone={verdict.tone}
      data-expanded={panelOpen ? "true" : "false"}
      className="blay-widget relative flex h-screen w-screen select-none flex-row overflow-hidden px-3.5 py-2.5"
      style={{ opacity: transparencySupported ? geometry.opacity : 1 }}
    >
      <div className="flex h-full min-h-0 min-w-0 flex-1 flex-col">
      {optionsOpen || panelOpen ? null : (
        <div
          aria-hidden="true"
          data-testid="widget-resize-handle"
          onPointerDown={handleResizePointerDown}
          className="absolute bottom-4 right-0.5 top-11 z-10 w-1 cursor-ew-resize rounded-full bg-[var(--border-strong-color)] opacity-35 transition hover:opacity-90"
        />
      )}

      {/* Full-width draggable top bar */}
      <header
        role="button"
        tabIndex={0}
        aria-label={w.dragAria}
        title={w.dragTitle}
        data-testid="widget-drag-handle"
        onPointerDown={handleHeaderPointerDown}
        onMouseDown={handleHeaderMouseDown}
        onKeyDown={(event) => {
          if (event.key === "Enter" || event.key === " ") {
            event.preventDefault();
            startDragging();
          }
        }}
        className="relative z-10 flex min-h-6 shrink-0 cursor-move items-center justify-between gap-2 pb-1.5"
      >
        <div className="flex min-w-0 items-center gap-2">
          <GripHorizontal
            aria-hidden="true"
            size={13}
            className="shrink-0 text-[var(--text-muted)] opacity-55"
          />
          <span className="truncate text-[13px] font-bold tracking-[-0.02em] text-[var(--text-primary)]">
            blay.me
          </span>
          <span
            data-testid="widget-verdict-badge"
            className={[
              "inline-flex items-center gap-1.5 truncate rounded-full border px-2 py-0.5 text-[10px] font-semibold",
              verdict.tone === "danger"
                ? "border-[var(--danger)]/30 bg-[var(--danger-soft)] text-[var(--danger)]"
                : verdict.tone === "warn"
                  ? "border-[var(--warn)]/30 bg-[var(--warn-soft)] text-[var(--warn)]"
                  : "border-[var(--accent-border)] bg-[var(--accent-soft)] text-[var(--accent)]",
            ].join(" ")}
          >
            <span
              aria-hidden="true"
              className={[
                "h-1.5 w-1.5 shrink-0 rounded-full",
                TONE_DOT_CLASS[verdict.tone],
              ].join(" ")}
            />
            {verdict.badge}
          </span>
        </div>

        <div className="flex shrink-0 items-center gap-0.5">
          {optionsOpen ? (
            <WidgetIconButton
              label={w.closeOptions}
              onClick={() => setOptionsOpen(false)}
            >
              <X aria-hidden="true" size={14} />
            </WidgetIconButton>
          ) : (
            <>
              <WidgetIconButton
                label={soundEnabled ? w.soundOn : w.soundMuted}
                highlight={ambientPlaying}
                onClick={handleToggleSound}
              >
                {soundEnabled ? (
                  <Volume2 aria-hidden="true" size={14} />
                ) : (
                  <VolumeX aria-hidden="true" size={14} />
                )}
              </WidgetIconButton>
              <WidgetIconButton
                label={
                  panelOpen
                    ? language === "id"
                      ? "Tutup Panel Companion"
                      : "Close Companion Panel"
                    : language === "id"
                      ? "Buka Panel Companion"
                      : "Open Companion Panel"
                }
                highlight={panelOpen}
                onClick={toggleDrawer}
              >
                {panelOpen ? (
                  <PanelRightClose aria-hidden="true" size={14} />
                ) : (
                  <PanelRightOpen aria-hidden="true" size={14} />
                )}
              </WidgetIconButton>
              <WidgetIconButton label={w.expand} onClick={openDashboard}>
                <LayoutDashboard aria-hidden="true" size={14} />
              </WidgetIconButton>
              <WidgetIconButton
                label={w.options}
                onClick={() => setOptionsOpen(true)}
              >
                <SlidersHorizontal aria-hidden="true" size={14} />
              </WidgetIconButton>
              <WidgetIconButton
                label={w.hide}
                tooltip={w.hideTooltip}
                onClick={hideWidget}
              >
                <Minus aria-hidden="true" size={14} />
              </WidgetIconButton>
            </>
          )}
        </div>
      </header>

      {optionsOpen ? (
        <div
          className="blay-rule-top relative z-10 flex min-h-0 flex-1 flex-col justify-between gap-2.5 pt-2.5"
          data-testid="widget-options"
          onPointerDown={(event) => event.stopPropagation()}
          onMouseDown={(event) => event.stopPropagation()}
        >
          <div className="min-h-0 flex-1 space-y-2.5 overflow-y-auto pr-0.5">
            <div>
              <div className="mb-1 flex items-center justify-between text-[10px] font-semibold text-[var(--text-secondary)]">
                <span>{w.sizeLabel}</span>
                <span className="tabular-nums text-[var(--text-muted)]">
                  {widthValue} px
                </span>
              </div>
              <div
                role="group"
                aria-label={w.sizePresetsAria}
                className="grid grid-cols-3 gap-1.5"
              >
                {WIDGET_WIDTH_PRESETS.map((preset) => {
                  const active = widthValue === preset.width;
                  const label = w.presets[preset.id];
                  return (
                    <button
                      key={preset.id}
                      type="button"
                      aria-pressed={active}
                      aria-label={`${label} (${preset.width} px)`}
                      onClick={() => setWidth(preset.width)}
                      className={[
                        "min-h-7 rounded-[var(--radius-button)] border px-2 text-[11px] font-semibold transition",
                        active
                          ? "border-[var(--accent-border)] bg-[var(--accent-soft)] text-[var(--accent)]"
                          : "border-[var(--border-strong-color)] bg-[var(--surface-tile)] text-[var(--text-secondary)] hover:bg-[var(--surface-tile-hover)] hover:text-[var(--text-primary)]",
                      ].join(" ")}
                    >
                      {label}
                    </button>
                  );
                })}
              </div>
            </div>

            <label className="block">
              <span className="flex items-center justify-between text-[10px] font-semibold text-[var(--text-secondary)]">
                <span>{w.width}</span>
                <span className="tabular-nums text-[var(--text-primary)]">
                  {widthValue} px
                </span>
              </span>
              <input
                type="range"
                min={WIDGET_WIDTH_MIN}
                max={WIDGET_WIDTH_MAX}
                step={1}
                value={widthValue}
                aria-label={w.width}
                onChange={(event) => setWidth(Number(event.target.value))}
                className="mt-1 h-1.5 w-full accent-[var(--accent)]"
              />
            </label>

            <label className="block">
              <span className="flex items-center justify-between text-[10px] font-semibold text-[var(--text-secondary)]">
                <span>{w.opacity}</span>
                <span className="tabular-nums text-[var(--text-primary)]">
                  {opacityPercent}%
                </span>
              </span>
              <input
                type="range"
                min={WIDGET_OPACITY_MIN}
                max={WIDGET_OPACITY_MAX}
                step={1}
                value={opacityPercent}
                aria-label={w.opacity}
                onChange={(event) =>
                  setOpacityPercent(Number(event.target.value))
                }
                className="mt-1 h-1.5 w-full accent-[var(--accent)]"
              />
            </label>

            <div>
              <div className="mb-1 flex items-center justify-between text-[10px] font-semibold text-[var(--text-secondary)]">
                <span>{w.ambientLabel}</span>
                <button
                  type="button"
                  onClick={() => void handleToggleAmbient()}
                  className={[
                    "inline-flex items-center gap-1 rounded-[var(--radius-button)] border px-2 py-0.5 text-[10px] font-semibold transition",
                    ambientPlaying
                      ? "border-[var(--accent-border)] bg-[var(--accent-soft)] text-[var(--accent)]"
                      : "border-[var(--border-strong-color)] bg-[var(--surface-tile)] text-[var(--text-secondary)] hover:bg-[var(--surface-tile-hover)] hover:text-[var(--text-primary)]",
                  ].join(" ")}
                >
                  {ambientPlaying ? (
                    <Pause aria-hidden="true" size={10} />
                  ) : (
                    <Play aria-hidden="true" size={10} />
                  )}
                  {ambientPlaying ? w.ambientPause : w.ambientPlay}
                </button>
              </div>
              <div className="grid grid-cols-2 gap-1.5">
                {SOUNDSCAPES.map((item) => {
                  const active = ambientScene === item.id;
                  return (
                    <button
                      key={item.id}
                      type="button"
                      aria-pressed={active}
                      onClick={() => handleSelectAmbient(item.id)}
                      className={[
                        "truncate rounded-[var(--radius-button)] border px-2 py-1 text-left text-[10px] font-medium transition",
                        active
                          ? "border-[var(--accent-border)] bg-[var(--accent-soft)] text-[var(--accent)]"
                          : "border-[var(--border-color)] bg-[var(--surface-tile)] text-[var(--text-secondary)] hover:bg-[var(--surface-tile-hover)] hover:text-[var(--text-primary)]",
                      ].join(" ")}
                    >
                      {messages.relax.soundscapes[item.id].label}
                    </button>
                  );
                })}
              </div>
            </div>

            <div className="blay-rule-top space-y-1.5 pt-2">
              <div className="flex items-center justify-between gap-2 text-[10px]">
                <span className="font-semibold text-[var(--text-secondary)]">
                  {w.companion.bondHeading}
                </span>
                <span className="rounded-full bg-[var(--accent-soft)] px-2 py-0.5 text-[9px] font-semibold text-[var(--accent)]">
                  {bondRankLabel}
                </span>
              </div>
              <div className="text-[10px] text-[var(--text-muted)]">
                {w.companion.dayStats(
                  companion.daysTogether,
                  companion.coffeeToday,
                )}
              </div>
              <div className="grid grid-cols-2 gap-1.5">
                <label className="block">
                  <span className="text-[9px] text-[var(--text-muted)]">
                    {w.companion.mascotNameLabel}
                  </span>
                  <input
                    type="text"
                    maxLength={18}
                    defaultValue={companion.mascotName}
                    aria-label={w.companion.mascotNameLabel}
                    onBlur={(event) =>
                      handleUpdateCompanionName("mascotName", event.target.value)
                    }
                    className="blay-input mt-0.5 min-h-7 w-full px-2 py-0.5 text-[10px]"
                  />
                </label>
                <label className="block">
                  <span className="text-[9px] text-[var(--text-muted)]">
                    {w.companion.nicknameLabel}
                  </span>
                  <input
                    type="text"
                    maxLength={18}
                    defaultValue={companion.userNickname}
                    aria-label={w.companion.nicknameLabel}
                    onBlur={(event) =>
                      handleUpdateCompanionName(
                        "userNickname",
                        event.target.value,
                      )
                    }
                    className="blay-input mt-0.5 min-h-7 w-full px-2 py-0.5 text-[10px]"
                  />
                </label>
              </div>
              <button
                type="button"
                onClick={() => {
                  soundEffects.play("blay_greet");
                }}
                className="inline-flex min-h-7 w-full items-center justify-center gap-1.5 rounded-[var(--radius-button)] border border-[var(--accent-border)] bg-[var(--accent-soft)] px-2 text-[10px] font-semibold text-[var(--accent)] transition hover:brightness-110"
              >
                <Volume2 aria-hidden="true" size={11} />
                {w.companion.testVoice}
              </button>
            </div>
          </div>

          <div className="flex items-center gap-1.5 pt-1">
            <button
              type="button"
              aria-pressed={geometry.alwaysOnTop}
              aria-label={w.pinOnTopAria}
              onClick={toggleAlwaysOnTop}
              className={[
                "min-h-7 rounded-[var(--radius-button)] border px-2.5 text-[10px] font-semibold transition",
                geometry.alwaysOnTop
                  ? "border-[var(--accent-border)] bg-[var(--accent-soft)] text-[var(--accent)]"
                  : "border-[var(--border-strong-color)] bg-[var(--surface-tile)] text-[var(--text-secondary)] hover:text-[var(--text-primary)]",
              ].join(" ")}
            >
              {geometry.alwaysOnTop ? w.pinOnTop : w.normalWindow}
            </button>
            <button
              type="button"
              onClick={openDashboard}
              className="min-h-7 flex-1 rounded-[var(--radius-button)] border border-[var(--border-strong-color)] bg-[var(--surface-tile)] px-2.5 text-[10px] font-semibold text-[var(--text-primary)] transition hover:bg-[var(--surface-tile-hover)]"
            >
              {w.openDashboardBtn}
            </button>
            <button
              type="button"
              onClick={hideWidget}
              className="inline-flex min-h-7 items-center gap-1 rounded-[var(--radius-button)] border border-[var(--border-strong-color)] bg-[var(--surface-tile)] px-2 text-[10px] font-semibold text-[var(--text-secondary)] transition hover:bg-[var(--surface-tile-hover)] hover:text-[var(--text-primary)]"
            >
              <EyeOff aria-hidden="true" size={11} />
              {w.hide}
            </button>
          </div>
        </div>
      ) : (
        <div
          role="button"
          tabIndex={0}
          aria-label={w.bodyAria}
          title={w.dragHint}
          data-testid="widget-body"
          onPointerDown={handleBodyPointerDown}
          onPointerMove={handleBodyPointerMove}
          onPointerUp={handleBodyPointerUp}
          onPointerCancel={handleBodyPointerUp}
          onClick={handleBodyClick}
          onKeyDown={handleBodyKeyDown}
          className="relative z-10 flex min-h-0 flex-1 cursor-pointer flex-col justify-between gap-2"
        >
          {/* Hero Companion Stage — unified smoked-glass card with 3D mascot */}
          <div
            className={[
              "blay-widget-surface flex items-center gap-3 px-2.5 py-2 transition-colors duration-200",
              breathingPhase || pokeLine || checkInOpen
                ? "border-[var(--accent-border)] bg-[var(--accent-soft)]"
                : "",
            ].join(" ")}
          >
            <BlayMascot3D
              size={54}
              mood={mascotMood}
              forcedReaction={forcedReaction}
              breathingPhase={breathingPhase}
              interactive
              label={w.mascotAria}
              title={`${companion.mascotName} (${bondRankLabel}) · ${w.mascotHint}`}
              onPoke={handleMascotPoke}
            />
            <div className="min-w-0 flex-1">
              {breathingPhase ? (
                <div
                  data-testid="widget-breathing-guide"
                  className="flex items-center justify-between gap-2"
                >
                  <p className="text-[11px] font-semibold text-[var(--accent)]">
                    {w.companion.breathing[breathingPhase]}
                  </p>
                  <button
                    type="button"
                    onPointerDown={(e) => e.stopPropagation()}
                    onMouseDown={(e) => e.stopPropagation()}
                    onClick={(e) => {
                      e.stopPropagation();
                      stopBreathing(false);
                    }}
                    className="shrink-0 rounded-full border border-[var(--border-strong-color)] bg-[var(--surface-base)] px-2 py-0.5 text-[10px] font-semibold text-[var(--text-secondary)] hover:text-[var(--text-primary)]"
                  >
                    {w.companion.stopBreathe}
                  </button>
                </div>
              ) : checkInOpen ? (
                <div
                  data-testid="widget-checkin"
                  className="space-y-1.5"
                  onPointerDown={(e) => e.stopPropagation()}
                  onMouseDown={(e) => e.stopPropagation()}
                  onClick={(e) => e.stopPropagation()}
                >
                  <p className="truncate text-[10px] font-medium text-[var(--text-primary)]">
                    {checkInPrompt}
                  </p>
                  <div className="flex flex-wrap items-center gap-1">
                    {(["gaspol", "mumet", "ngantuk"] as const).map((key) => (
                      <button
                        key={key}
                        type="button"
                        onClick={(e) => handleCheckInSelect(key, e)}
                        className="rounded-full border border-[var(--border-strong-color)] bg-[var(--surface-base)] px-2 py-0.5 text-[10px] font-semibold text-[var(--text-primary)] transition hover:border-[var(--accent-border)] hover:text-[var(--accent)]"
                      >
                        {w.companion.moods[key].label}
                      </button>
                    ))}
                  </div>
                </div>
              ) : (
                <>
                  <p
                    data-testid="widget-verdict-line"
                    className={[
                      "line-clamp-2 text-[11px] leading-[1.38]",
                      pokeLine
                        ? "font-medium text-[var(--text-primary)]"
                        : "text-[var(--text-secondary)]",
                    ].join(" ")}
                  >
                    {pokeLine ?? verdict.line}
                  </p>
                  <div
                    className="mt-1.5 flex flex-wrap items-center gap-1"
                    onPointerDown={(e) => e.stopPropagation()}
                    onMouseDown={(e) => e.stopPropagation()}
                  >
                    {checkInAction === "mumet" ? (
                      <>
                        <button
                          type="button"
                          onClick={startBreathingBuddy}
                          className="inline-flex items-center gap-1 rounded-full border border-[var(--accent-border)] bg-[var(--surface-base)] px-2 py-0.5 text-[10px] font-semibold text-[var(--accent)] transition hover:brightness-110"
                        >
                          <Wind aria-hidden="true" size={10} />
                          {w.companion.breatheBtn}
                        </button>
                        <button
                          type="button"
                          onClick={(e) => {
                            e.stopPropagation();
                            void startAmbientScene("forest-rain");
                          }}
                          className="inline-flex items-center gap-1 rounded-full border border-[var(--border-strong-color)] bg-[var(--surface-base)] px-2 py-0.5 text-[10px] font-semibold text-[var(--text-secondary)] transition hover:text-[var(--text-primary)]"
                        >
                          <CloudRain aria-hidden="true" size={10} />
                          {w.companion.rainBtn}
                        </button>
                      </>
                    ) : (
                      <>
                        <button
                          type="button"
                          aria-label={w.companion.coffeeAria}
                          onClick={handleTreatCoffee}
                          className="inline-flex items-center gap-1 rounded-full border border-[var(--border-color)] bg-[var(--surface-tile)] px-2 py-0.5 text-[10px] font-medium text-[var(--text-secondary)] transition hover:border-[var(--accent-border)] hover:bg-[var(--surface-tile-hover)] hover:text-[var(--text-primary)]"
                        >
                          <Coffee aria-hidden="true" size={10} />
                          {w.companion.coffeeBtn}
                        </button>
                        <button
                          type="button"
                          aria-label={w.companion.patAria}
                          onClick={handlePatMascot}
                          className="inline-flex items-center gap-1 rounded-full border border-[var(--border-color)] bg-[var(--surface-tile)] px-2 py-0.5 text-[10px] font-medium text-[var(--text-secondary)] transition hover:border-[var(--accent-border)] hover:bg-[var(--surface-tile-hover)] hover:text-[var(--text-primary)]"
                        >
                          <Heart aria-hidden="true" size={10} />
                          {w.companion.patBtn}
                        </button>
                        <button
                          type="button"
                          aria-label={w.companion.checkInAria}
                          onClick={(e) => {
                            e.stopPropagation();
                            setCheckInOpen(true);
                          }}
                          className="inline-flex items-center gap-1 rounded-full border border-[var(--border-color)] bg-[var(--surface-tile)] px-2 py-0.5 text-[10px] font-medium text-[var(--text-secondary)] transition hover:border-[var(--accent-border)] hover:bg-[var(--surface-tile-hover)] hover:text-[var(--text-primary)]"
                        >
                          <MessageCircle aria-hidden="true" size={10} />
                          {w.companion.checkInBtn}
                        </button>
                      </>
                    )}
                  </div>
                </>
              )}
            </div>
          </div>

          {/* Live System Stats — unified smoked-glass telemetry card */}
          <div className="blay-widget-surface divide-y divide-[var(--border-color)] px-3 py-0.5">
            <StatRow
              id="cpu"
              label={w.metrics.cpu}
              tooltip={w.tooltips.cpu}
              reading={cpuReading}
              detail={cpuDetailParts.join(" · ") || undefined}
              tone={thresholdTone(cpuRaw, 75, 90)}
              series={series?.cpuPct ?? []}
              defaultStrokeVar="var(--secondary)"
              language={language}
              pendingText={w.pending}
              naText={w.notAvailable}
            />
            <StatRow
              id="ram"
              label={w.metrics.ram}
              tooltip={w.tooltips.ram}
              reading={ramReading}
              detail={ramDetail}
              tone={thresholdTone(ramRaw, 80, 92)}
              series={series?.memoryPct ?? []}
              defaultStrokeVar="var(--accent)"
              language={language}
              pendingText={w.pending}
              naText={w.notAvailable}
            />
            <StatRow
              id="net"
              label={w.metrics.net}
              tooltip={w.tooltips.net}
              reading={netReading}
              detail={netDetail}
              series={series?.netRxBps ?? []}
              defaultStrokeVar="var(--tertiary)"
              language={language}
              pendingText={w.pending}
              naText={w.notAvailable}
            />
          </div>

          {/* Symmetrical 3-column Disk · Temp · Battery bento tiles */}
          <div className="grid grid-cols-3 gap-2">
            <MiniTile
              id="disk"
              label={w.metrics.disk}
              tooltip={w.tooltips.disk}
              reading={diskReading}
              quip={diskQuip}
              percentBar={diskRaw.status === "available" ? diskRaw.value : null}
              tone={thresholdTone(diskRaw, 85, 93)}
              language={language}
              pendingText={w.pending}
              naText={w.notAvailable}
            />
            <MiniTile
              id="temp"
              label={w.metrics.temp}
              tooltip={tempTooltip}
              reading={tempReading}
              quip={tempQuip}
              percentBar={
                tempRaw.status === "available"
                  ? Math.max(8, Math.min(100, ((tempRaw.value - 20) / 80) * 100))
                  : null
              }
              tone={thresholdTone(tempRaw, 78, 88)}
              language={language}
              pendingText={w.pending}
              naText={w.notAvailable}
            />
            <MiniTile
              id="battery"
              label={w.metrics.battery}
              tooltip={w.tooltips.battery}
              reading={batteryReading}
              quip={batteryQuip}
              percentBar={
                batteryRaw.status === "available" ? batteryRaw.value : null
              }
              tone={batteryTone}
              language={language}
              pendingText={w.pending}
              naText={w.notAvailable}
            />
          </div>

          {/* Grounded Bottom Rhythm Ring + 1-click Focus & Relax controls */}
          <div className="flex shrink-0 items-center justify-between gap-2 pt-0.5">
            <div
              data-metric="screen"
              data-status={screenStatus}
              data-tone={screenTone}
              title={w.tooltips.screen}
              className="flex min-w-0 items-center gap-2"
            >
              <MiniRing
                percent={breakDue ? 100 : breakProgress}
                accentClass={
                  breakDue
                    ? "text-[var(--warn)]"
                    : focusActive
                      ? "text-[var(--secondary)]"
                      : "text-[var(--accent)]"
                }
              />
              <div className="min-w-0">
                <div className="flex items-baseline gap-1.5">
                  <span className="text-[13px] font-bold tabular-nums leading-tight text-[var(--text-primary)]">
                    {screenValue}
                  </span>
                  <span className="text-[9px] font-medium uppercase tracking-[0.06em] text-[var(--text-muted)]">
                    {w.metrics.screen}
                  </span>
                </div>
                <div
                  className={[
                    "truncate text-[10px] leading-tight",
                    breakDue
                      ? "font-semibold text-[var(--warn)]"
                      : focusActive
                        ? "font-semibold text-[var(--secondary)]"
                        : "text-[var(--text-muted)]",
                  ].join(" ")}
                >
                  {breakDue
                    ? w.breakDueShort
                    : focusActive
                      ? companionCtrl.state &&
                        companionCtrl.state.pomodoro.phase !== "idle"
                        ? w.focusActive(
                            formatCountdown(companionCtrl.pomodoroRemainingSecs),
                          )
                        : wellbeing
                          ? w.focusActive(
                              formatCountdown(wellbeing.focus.activeSeconds),
                            )
                          : w.focusStart
                      : wellbeing?.trackingEnabled
                        ? w.breakIn(
                            formatHoursMinutes(remainingBreakSecs, language),
                          )
                        : w.paused}
                </div>
              </div>
            </div>

            <div className="flex shrink-0 items-center gap-1">
              <button
                type="button"
                disabled={focusBusy}
                aria-pressed={focusActive}
                aria-label={focusActive ? w.focusStop : w.focusStart}
                onPointerDown={(event) => event.stopPropagation()}
                onMouseDown={(event) => event.stopPropagation()}
                onClick={(event) => void handleToggleFocus(event)}
                className={[
                  "inline-flex min-h-8 items-center gap-1 rounded-lg border px-2 text-[11px] font-semibold transition",
                  focusActive
                    ? "border-[var(--accent-border)] bg-[var(--accent)] text-[var(--accent-text)]"
                    : "border-[var(--border-strong-color)] bg-[var(--surface-tile)] text-[var(--text-secondary)] hover:bg-[var(--surface-tile-hover)] hover:text-[var(--text-primary)]",
                ].join(" ")}
              >
                {focusActive ? (
                  <Square aria-hidden="true" size={10} />
                ) : (
                  <Flame aria-hidden="true" size={11} />
                )}
                {focusActive ? w.focusStop : w.focusStart}
              </button>
              <button
                type="button"
                disabled={focusBusy}
                aria-pressed={!focusActive}
                aria-label={language === "id" ? "Mode Santai" : "Relaxed Mode"}
                onPointerDown={(event) => event.stopPropagation()}
                onMouseDown={(event) => event.stopPropagation()}
                onClick={(event) => void handleSelectSantaiMode(event)}
                className={[
                  "inline-flex min-h-8 items-center gap-1 rounded-lg border px-2 text-[11px] font-semibold transition",
                  !focusActive
                    ? "border-[var(--accent-border)] bg-[var(--accent-soft)] text-[var(--accent)]"
                    : "border-[var(--border-strong-color)] bg-[var(--surface-tile)] text-[var(--text-secondary)] hover:bg-[var(--surface-tile-hover)] hover:text-[var(--text-primary)]",
                ].join(" ")}
              >
                <Wind aria-hidden="true" size={11} />
                {w.relaxShort}
              </button>
              <button
                type="button"
                aria-label={
                  breakDue
                    ? w.relaxBreakDue
                    : language === "id"
                      ? "Buka Ruang Rehat"
                      : "Open Break Sanctuary"
                }
                title={
                  breakDue
                    ? w.relaxBreakDue
                    : language === "id"
                      ? "Ruang Rehat (layar penuh opsional)"
                      : "Break Sanctuary (optional fullscreen)"
                }
                onPointerDown={(event) => event.stopPropagation()}
                onMouseDown={(event) => event.stopPropagation()}
                onClick={(event) => {
                  event.stopPropagation();
                  openRelax();
                }}
                className={[
                  "grid h-8 w-8 shrink-0 place-items-center rounded-lg border transition",
                  breakDue
                    ? "border-[var(--accent-border)] bg-[var(--accent)] text-[var(--accent-text)]"
                    : "border-[var(--border-color)] bg-[var(--surface-tile)] text-[var(--text-secondary)] hover:bg-[var(--surface-tile-hover)] hover:text-[var(--text-primary)]",
                ].join(" ")}
              >
                <Coffee aria-hidden="true" size={12} />
              </button>
            </div>
          </div>
        </div>
      )}
      </div>

      {panelOpen ? (
        <CompanionPanel
          companion={companionCtrl}
          language={language}
          activeTab={panelTab}
          onSelectTab={setPanelTab}
          onClose={() => setDrawerExpanded(false)}
          onOpenRelax={openRelax}
        />
      ) : null}

      {alertMessage ? (
        <div
          role="alert"
          className="absolute inset-x-2.5 bottom-2 flex items-center justify-between gap-2 rounded-[var(--radius-button)] border border-[var(--danger)] bg-[var(--danger-soft)] px-2 py-1 text-[10px] text-[var(--text-primary)]"
        >
          <span className="truncate">{alertMessage}</span>
          <button
            type="button"
            aria-label={w.dismissError}
            onPointerDown={(event) => event.stopPropagation()}
            onMouseDown={(event) => event.stopPropagation()}
            onClick={(event) => {
              event.stopPropagation();
              clearErrors();
            }}
            className="shrink-0 text-[var(--text-secondary)]"
          >
            <X aria-hidden="true" size={11} />
          </button>
        </div>
      ) : null}
    </section>
  );
}
