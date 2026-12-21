import {
  ArrowLeft,
  Check,
  CloudRain,
  Coffee,
  Droplets,
  LoaderCircle,
  Mountain,
  Pause,
  Play,
  RotateCcw,
  Sparkles,
  TreePine,
  Volume2,
  Waves,
} from "lucide-react";
import { useCallback, useEffect, useRef, useState, type ReactNode } from "react";
import { BlayMascot3D } from "../components/ui/BlayMascot3D";
import {
  AmbientAudioEngine,
  DEFAULT_SOUNDSCAPE,
  SOUNDSCAPES,
  type SoundscapeId,
} from "../features/relax/audio";
import { RelaxScene } from "../features/relax/RelaxScenes";
import { SCENES, type SceneId } from "../features/relax/scenes";
import { useWindowManager } from "../hooks/useWindowManager";
import { useLocale } from "../i18n/LocaleProvider";
import {
  relaxSessionFinish,
  relaxSessionStart,
  relaxSetVolume,
} from "../lib/ipc/commands";
import { errorMessage } from "../lib/ipc/errors";
import { listenWellbeingUpdate } from "../lib/ipc/events";
import type {
  BreakSource,
  SettingsDto,
  WellbeingStateDto,
  WidgetGeometryDto,
} from "../lib/ipc/types";
import { soundEffects } from "../lib/soundEffects";
import { breakSourceLabel, formatCountdown } from "../lib/wellbeing";

interface RelaxAppProps {
  initialGeometry: WidgetGeometryDto;
  settings: SettingsDto;
  initialWellbeing: WellbeingStateDto;
}

interface ActiveBreak {
  startedAtMs: number;
  plannedSeconds: number;
  source: BreakSource | null;
}

const TICK_MS = 250;
/** A larger timer gap means the machine suspended or the window was frozen. */
const SUSPEND_GAP_MS = 3_000;
/** Gently fade top/bottom chrome after brief pointer stillness for zero distraction. */
const CHROME_IDLE_MS = 4_500;

const SCENE_ICONS: Record<SceneId, ReactNode> = {
  forest: <TreePine aria-hidden="true" size={13} />,
  mountain: <Mountain aria-hidden="true" size={13} />,
  ocean: <Waves aria-hidden="true" size={13} />,
  rain: <CloudRain aria-hidden="true" size={13} />,
  lake: <Droplets aria-hidden="true" size={13} />,
};

const SOUND_ICONS: Record<SoundscapeId, ReactNode> = {
  "lofi-chords": <Sparkles aria-hidden="true" size={13} />,
  "forest-rain": <CloudRain aria-hidden="true" size={13} />,
  "ocean-waves": <Waves aria-hidden="true" size={13} />,
  "lake-breeze": <Droplets aria-hidden="true" size={13} />,
};

function sessionFromDto(state: WellbeingStateDto): ActiveBreak | null {
  if (!state.relax.active || state.relax.startedAt === null) return null;
  return {
    startedAtMs: state.relax.startedAt * 1000,
    plannedSeconds:
      state.relax.plannedSeconds > 0 ? state.relax.plannedSeconds : 300,
    source: state.relax.source,
  };
}

function clampVolume(value: number): number {
  if (!Number.isFinite(value)) return 0.6;
  return Math.max(0, Math.min(1, value));
}

function useDocumentHidden(): boolean {
  const [hidden, setHidden] = useState(
    () =>
      typeof document !== "undefined" &&
      document.visibilityState === "hidden",
  );

  useEffect(() => {
    const handleVisibility = () =>
      setHidden(document.visibilityState === "hidden");
    document.addEventListener("visibilitychange", handleVisibility);
    return () =>
      document.removeEventListener("visibilitychange", handleVisibility);
  }, []);

  return hidden;
}

function usePrefersReducedMotion(): boolean {
  const [reduced, setReduced] = useState(() => {
    if (
      typeof window === "undefined" ||
      typeof window.matchMedia !== "function"
    ) {
      return false;
    }
    return window.matchMedia("(prefers-reduced-motion: reduce)").matches;
  });

  useEffect(() => {
    if (
      typeof window === "undefined" ||
      typeof window.matchMedia !== "function"
    ) {
      return;
    }
    const query = window.matchMedia("(prefers-reduced-motion: reduce)");
    const handler = () => setReduced(query.matches);
    query.addEventListener?.("change", handler);
    return () => query.removeEventListener?.("change", handler);
  }, []);

  return reduced;
}

/**
 * Fullscreen Relax Mode: atmospheric nature photography, opt-in Web Audio
 * lo-fi & nature soundscapes, auto-dimming chrome, and a timestamp-based
 * break timer linked to the persisted break session.
 */
export function RelaxApp({
  initialGeometry,
  settings,
  initialWellbeing,
}: RelaxAppProps) {
  const { language, messages } = useLocale();
  const r = messages.relax;

  useEffect(() => {
    soundEffects.setLanguage(language);
  }, [language]);

  const { closeRelax, error: windowError } = useWindowManager(initialGeometry);
  const [wellbeing, setWellbeing] =
    useState<WellbeingStateDto>(initialWellbeing);
  const [session, setSession] = useState<ActiveBreak | null>(() =>
    sessionFromDto(initialWellbeing),
  );
  const [remainingMs, setRemainingMs] = useState<number | null>(null);
  const [finished, setFinished] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const [scene, setScene] = useState<SceneId>("forest");
  const [soundscape, setSoundscape] =
    useState<SoundscapeId>(DEFAULT_SOUNDSCAPE);
  const [volume, setVolume] = useState(() =>
    clampVolume(settings.wellbeing.relaxVolume),
  );
  const [audioPlaying, setAudioPlaying] = useState(false);
  const [chromeDimmed, setChromeDimmed] = useState(false);

  const documentHidden = useDocumentHidden();
  const reducedMotion = usePrefersReducedMotion();

  const engineRef = useRef<AmbientAudioEngine | null>(null);
  const mountedRef = useRef(true);
  const remainingRef = useRef(0);
  const lastWallRef = useRef(Date.now());
  const finishedRef = useRef(false);
  const finishPromiseRef = useRef<Promise<void> | null>(null);
  const exitingRef = useRef(false);
  const idleTimerRef = useRef<number | null>(null);
  const timerPaused =
    !finished && (wellbeing.state === "asleep" || documentHidden);
  const pausedRef = useRef(timerPaused);

  const breakDurationSeconds = settings.wellbeing.breakDurationMin * 60;
  const noSessionErrorText = r.noSessionError;

  const bumpChromeActivity = useCallback(() => {
    setChromeDimmed(false);
    if (idleTimerRef.current !== null) {
      window.clearTimeout(idleTimerRef.current);
    }
    idleTimerRef.current = window.setTimeout(() => {
      if (mountedRef.current) setChromeDimmed(true);
    }, CHROME_IDLE_MS);
  }, []);

  useEffect(() => {
    bumpChromeActivity();
    return () => {
      if (idleTimerRef.current !== null) {
        window.clearTimeout(idleTimerRef.current);
        idleTimerRef.current = null;
      }
    };
  }, [bumpChromeActivity]);

  // Ensure a persisted break session exists for this Relax window.
  useEffect(() => {
    let active = true;
    relaxSessionStart({
      source: "manual",
      plannedSeconds: breakDurationSeconds,
    })
      .then((next) => {
        if (!active) return;
        setWellbeing(next);
        const found = sessionFromDto(next);
        if (found) {
          setSession(found);
        } else if (!sessionFromDto(initialWellbeing)) {
          setError(noSessionErrorText);
        }
      })
      .catch((cause) => {
        if (active) setError(errorMessage(cause));
      });
    return () => {
      active = false;
    };
  }, [breakDurationSeconds, initialWellbeing, noSessionErrorText]);

  // Keep the latest wellbeing state for suspend detection and cross-window
  // setting/status updates.
  useEffect(() => {
    let active = true;
    let unlisten: (() => void) | undefined;
    listenWellbeingUpdate((next) => {
      if (!active) return;
      setWellbeing(next);
      setSession((current) => current ?? sessionFromDto(next));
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

  useEffect(() => {
    mountedRef.current = true;
    return () => {
      mountedRef.current = false;
      engineRef.current?.dispose();
      engineRef.current = null;
    };
  }, []);

  // Seed the timer from the persisted start timestamp whenever a session is
  // attached.
  useEffect(() => {
    if (!session) return;
    const now = Date.now();
    const totalMs = session.plannedSeconds * 1000;
    const elapsed = Math.max(0, now - session.startedAtMs);
    const remaining = Math.max(0, totalMs - elapsed);
    remainingRef.current = remaining;
    lastWallRef.current = now;
    setRemainingMs(remaining);
  }, [session]);

  const completeSession = useCallback((): Promise<void> => {
    if (finishPromiseRef.current) return finishPromiseRef.current;
    finishedRef.current = true;
    setFinished(true);
    setChromeDimmed(false);
    const operation = (async () => {
      try {
        const next = await relaxSessionFinish({ reason: "timer_finished" });
        setWellbeing(next);
      } catch (cause) {
        setError(errorMessage(cause));
      }
    })();
    finishPromiseRef.current = operation;
    return operation;
  }, []);

  // Timestamp-based countdown. It excludes large timer gaps (suspend) and
  // pauses entirely while the wellbeing engine reports the machine asleep.
  useEffect(() => {
    if (!session || finished) return;
    const timer = window.setInterval(() => {
      const now = Date.now();
      const last = lastWallRef.current;
      lastWallRef.current = now;
      if (pausedRef.current) return;
      const delta = now - last;
      if (delta <= 0 || delta > SUSPEND_GAP_MS) return;
      const next = Math.max(0, remainingRef.current - delta);
      remainingRef.current = next;
      setRemainingMs(next);
      if (next <= 0) void completeSession();
    }, TICK_MS);
    return () => window.clearInterval(timer);
  }, [session, finished, completeSession]);

  useEffect(() => {
    pausedRef.current = timerPaused;
    lastWallRef.current = Date.now();
    if (timerPaused) {
      const engine = engineRef.current;
      if (engine?.isPlaying) {
        engine.pause();
        setAudioPlaying(false);
      }
    }
  }, [timerPaused]);

  const handleVolumeChange = useCallback(
    (percent: number) => {
      bumpChromeActivity();
      const next = clampVolume(percent / 100);
      setVolume(next);
      engineRef.current?.setVolume(next);
      void relaxSetVolume(next).catch((cause) => {
        if (mountedRef.current) setError(errorMessage(cause));
      });
    },
    [bumpChromeActivity],
  );

  const chooseSoundscape = (next: SoundscapeId) => {
    bumpChromeActivity();
    setSoundscape(next);
    const engine = engineRef.current;
    if (!engine) return;
    try {
      engine.setSoundscape(next);
    } catch (cause) {
      setAudioPlaying(false);
      setError(errorMessage(cause));
    }
  };

  const toggleAudio = async () => {
    bumpChromeActivity();
    if (audioPlaying) {
      engineRef.current?.pause();
      setAudioPlaying(false);
      return;
    }
    setError(null);
    try {
      let engine = engineRef.current;
      if (!engine) {
        engine = new AmbientAudioEngine(volume, soundscape);
        engineRef.current = engine;
      } else {
        engine.setVolume(volume);
        engine.setSoundscape(soundscape);
      }
      await engine.play();
      if (!mountedRef.current) return;
      setAudioPlaying(true);
    } catch (cause) {
      if (mountedRef.current) {
        setAudioPlaying(false);
        setError(errorMessage(cause));
      }
    }
  };

  const handleResetTimer = useCallback(() => {
    bumpChromeActivity();
    if (!session) return;
    const resetMs = session.plannedSeconds * 1000;
    if (finishedRef.current) {
      finishedRef.current = false;
      finishPromiseRef.current = null;
      setFinished(false);
      void relaxSessionStart({
        source: "manual",
        plannedSeconds: session.plannedSeconds,
      })
        .then((next) => {
          if (!mountedRef.current) return;
          setWellbeing(next);
          const fresh = sessionFromDto(next);
          if (fresh) {
            setSession(fresh);
          } else {
            remainingRef.current = resetMs;
            lastWallRef.current = Date.now();
            setRemainingMs(resetMs);
          }
        })
        .catch((cause) => {
          if (mountedRef.current) setError(errorMessage(cause));
        });
      return;
    }
    remainingRef.current = resetMs;
    lastWallRef.current = Date.now();
    setRemainingMs(resetMs);
  }, [bumpChromeActivity, session]);

  const handleExit = useCallback(async () => {
    if (exitingRef.current) return;
    exitingRef.current = true;
    try {
      const engine = engineRef.current;
      if (engine?.isPlaying) {
        engine.pause();
        setAudioPlaying(false);
      }
      if (finishPromiseRef.current) {
        await finishPromiseRef.current;
      } else if (!finishedRef.current && session) {
        try {
          const next = await relaxSessionFinish({ reason: "exited" });
          setWellbeing(next);
        } catch (cause) {
          setError(errorMessage(cause));
        }
      }
      closeRelax();
    } finally {
      exitingRef.current = false;
    }
  }, [closeRelax, session]);

  useEffect(() => {
    const handleKeyDown = (event: KeyboardEvent) => {
      bumpChromeActivity();
      if (event.key !== "Escape") return;
      event.preventDefault();
      void handleExit();
    };
    window.addEventListener("keydown", handleKeyDown);
    return () => window.removeEventListener("keydown", handleKeyDown);
  }, [bumpChromeActivity, handleExit]);

  const totalMs = (session?.plannedSeconds ?? 300) * 1000;
  const displayMs =
    remainingMs ??
    (session
      ? Math.max(
          0,
          session.plannedSeconds * 1000 -
            Math.max(0, Date.now() - session.startedAtMs),
        )
      : totalMs);
  const displaySeconds = Math.ceil(Math.max(0, displayMs) / 1000);
  const progressPercent = Math.max(
    0,
    Math.min(100, Math.round(((totalMs - displayMs) / totalMs) * 100)),
  );
  const motionEnabled = !reducedMotion && !documentHidden && !timerPaused;
  const sourceLabel = session?.source
    ? breakSourceLabel(session.source, language)
    : breakSourceLabel("manual", language);
  const combinedError = error ?? windowError;
  const chromeFadeClass =
    chromeDimmed && !finished && !combinedError
      ? "opacity-20 hover:opacity-100 focus-within:opacity-100"
      : "opacity-100";

  return (
    <main
      aria-label={r.eyebrow}
      data-relax-paused={timerPaused ? "true" : "false"}
      data-relax-motion={motionEnabled ? "on" : "off"}
      onPointerMove={bumpChromeActivity}
      onPointerDown={bumpChromeActivity}
      className="relative h-screen w-screen overflow-hidden bg-[var(--relax-backdrop)] text-[var(--relax-ink)]"
    >
      <div className="absolute inset-0">
        <RelaxScene scene={scene} />
      </div>
      <div
        aria-hidden="true"
        style={{ background: "var(--relax-vignette)" }}
        className="pointer-events-none absolute inset-0"
      />
      <div
        aria-hidden="true"
        className="pointer-events-none absolute inset-0 bg-gradient-to-b from-[var(--relax-scrim-top)] via-transparent to-[var(--relax-scrim-bottom)]"
      />

      <div className="relative z-10 flex h-full flex-col justify-between gap-4 px-5 py-5 sm:px-8 sm:py-6">
        <header
          className={[
            "flex flex-wrap items-center justify-between gap-3 transition-opacity duration-700",
            chromeFadeClass,
          ].join(" ")}
        >
          <div className="relax-text-glow">
            <div className="inline-flex items-center gap-1.5 text-[10px] font-semibold uppercase tracking-[0.18em] text-[var(--relax-ink-muted)]">
              <Sparkles aria-hidden="true" size={11} />
              {r.eyebrow}
            </div>
            <div className="mt-0.5 flex flex-wrap items-baseline gap-x-2 gap-y-0.5">
              <h1 className="text-[15px] font-semibold tracking-tight text-[var(--relax-ink)]">
                {r.heading}
              </h1>
              <span
                aria-hidden="true"
                className="text-[11px] text-[var(--relax-ink-muted)]"
              >
                ·
              </span>
              <p className="text-[11px] text-[var(--relax-ink-muted)]">
                {sourceLabel}
              </p>
            </div>
          </div>

          <div className="flex items-center gap-2">
            <span className="relax-pill hidden items-center gap-1.5 rounded-full px-2.5 py-1 text-[10px] font-medium text-[var(--relax-ink-muted)] sm:inline-flex">
              <kbd className="font-mono text-[10px] font-semibold text-[var(--relax-ink)]">
                Esc
              </kbd>
              {r.escHint}
            </span>
            <button
              type="button"
              onClick={() => void handleExit()}
              className="relax-pill inline-flex min-h-8 items-center gap-1.5 rounded-full px-3.5 text-[12px] font-semibold text-[var(--relax-ink)]"
            >
              <ArrowLeft aria-hidden="true" size={13} />
              {finished ? r.returnDesktop : r.exitRelax}
            </button>
          </div>
        </header>

        {combinedError ? (
          <div
            role="alert"
            className="relax-dock pointer-events-auto mx-auto flex w-full max-w-lg items-start justify-between gap-3 rounded-2xl border-[var(--danger)] px-4 py-2.5 text-[12px] text-[var(--relax-ink)]"
          >
            <span>{combinedError}</span>
            <button
              type="button"
              aria-label={r.dismissError}
              onClick={() => setError(null)}
              className="text-[11px] font-semibold text-[var(--danger)]"
            >
              {messages.toast.dismiss}
            </button>
          </div>
        ) : null}

        <div className="flex flex-1 items-center justify-center">
          {session ? (
            <section
              aria-labelledby="relax-timer-heading"
              className="pointer-events-auto flex w-[min(92vw,30rem)] flex-col items-center text-center"
            >
              <div className="mb-3 flex justify-center drop-shadow-lg">
                <BlayMascot3D
                  size={60}
                  mood={finished ? "chill" : "sleeping"}
                  interactive
                  label={messages.widget.mascotAria}
                  title={messages.widget.mascotHint}
                  onPoke={(reaction) => {
                    bumpChromeActivity();
                    soundEffects.play(reaction);
                  }}
                />
              </div>

              <div className="relax-pill inline-flex items-center gap-1.5 rounded-full px-3 py-1 text-[11px] font-medium text-[var(--relax-ink-soft)]">
                {finished ? (
                  <Check aria-hidden="true" size={12} />
                ) : (
                  <Coffee aria-hidden="true" size={12} />
                )}
                {finished
                  ? r.statusComplete
                  : timerPaused
                    ? r.statusPaused
                    : r.statusInProgress}
              </div>

              <div
                role="timer"
                aria-label={r.eyebrow}
                className="relax-timer-glow mt-4 text-[68px] font-semibold leading-none tracking-[-0.03em] tabular-nums text-[var(--relax-ink)] sm:text-[84px]"
              >
                {formatCountdown(finished ? 0 : displaySeconds)}
              </div>

              <div
                role="progressbar"
                aria-label={r.statusInProgress}
                aria-valuemin={0}
                aria-valuemax={100}
                aria-valuenow={finished ? 100 : progressPercent}
                className="mt-5 h-[3px] w-full max-w-[16rem] overflow-hidden rounded-full bg-[var(--relax-track)]"
              >
                <div
                  className="h-full rounded-full bg-[var(--relax-ink)] transition-[width] duration-300"
                  style={{ width: `${finished ? 100 : progressPercent}%` }}
                />
              </div>

              <h2
                id="relax-timer-heading"
                className="relax-text-glow mt-4 text-[16px] font-semibold tracking-tight text-[var(--relax-ink)]"
              >
                {finished
                  ? r.titleComplete
                  : timerPaused
                    ? r.titlePaused
                    : r.titleInProgress}
              </h2>

              <p className="relax-text-glow mt-1.5 max-w-md text-[12px] leading-relaxed text-[var(--relax-ink-soft)]">
                {finished
                  ? r.bodyComplete
                  : timerPaused
                    ? r.bodyPaused
                    : r.bodyInProgress}
              </p>

              <div
                className={[
                  "mt-5 transition-opacity duration-700",
                  chromeFadeClass,
                ].join(" ")}
              >
                <button
                  type="button"
                  onClick={handleResetTimer}
                  className="relax-pill inline-flex min-h-8 items-center gap-1.5 rounded-full px-3.5 text-[11px] font-medium text-[var(--relax-ink-soft)]"
                >
                  <RotateCcw aria-hidden="true" size={12} />
                  {r.resetTimer}
                </button>
              </div>
            </section>
          ) : (
            <section
              role="status"
              className="relax-dock flex items-center gap-2.5 rounded-full px-4 py-2.5 text-[12px] text-[var(--relax-ink-soft)]"
            >
              <LoaderCircle
                aria-hidden="true"
                size={15}
                className="animate-spin text-[var(--relax-ink)]"
              />
              {r.preparing}
            </section>
          )}
        </div>

        <div
          className={[
            "pointer-events-auto flex justify-center transition-opacity duration-700",
            chromeFadeClass,
          ].join(" ")}
        >
          <section
            aria-label={r.sceneLabel}
            className="relax-dock w-full max-w-[56rem] rounded-2xl px-3.5 py-2.5"
          >
            <div className="flex flex-col gap-2.5 lg:flex-row lg:items-center lg:justify-between">
              <div
                role="group"
                aria-label={r.sceneLabel}
                className="flex flex-wrap items-center gap-1"
              >
                {SCENES.map((item) => {
                  const copy = r.scenes[item.id];
                  const active = scene === item.id;
                  return (
                    <button
                      key={item.id}
                      type="button"
                      aria-pressed={active}
                      title={copy.description}
                      onClick={() => {
                        bumpChromeActivity();
                        setScene(item.id);
                      }}
                      className={[
                        "inline-flex min-h-7 items-center gap-1.5 rounded-full border px-2.5 text-[11px] font-medium transition",
                        active
                          ? "relax-pill-active"
                          : "border-transparent text-[var(--relax-ink-muted)] hover:bg-[var(--relax-pill-hover)] hover:text-[var(--relax-ink)]",
                      ].join(" ")}
                    >
                      {SCENE_ICONS[item.id]}
                      {copy.label}
                    </button>
                  );
                })}
              </div>

              <div
                aria-hidden="true"
                className="hidden h-5 w-px shrink-0 bg-[var(--relax-border)] lg:block"
              />

              <div className="flex flex-wrap items-center gap-2">
                <button
                  type="button"
                  aria-label={audioPlaying ? r.pauseSound : r.playSound}
                  aria-pressed={audioPlaying}
                  title={r.audioHint}
                  onClick={() => void toggleAudio()}
                  className={[
                    "inline-flex min-h-7 items-center gap-1.5 rounded-full border px-3 text-[11px] font-semibold transition",
                    audioPlaying
                      ? "relax-pill-active"
                      : "relax-pill text-[var(--relax-ink)]",
                  ].join(" ")}
                >
                  {audioPlaying ? (
                    <Pause aria-hidden="true" size={12} />
                  ) : (
                    <Play aria-hidden="true" size={12} />
                  )}
                  {audioPlaying ? r.pauseSound : r.playSound}
                </button>

                <div
                  role="group"
                  aria-label={r.soundscapeLabel}
                  className="flex flex-wrap items-center gap-1"
                >
                  {SOUNDSCAPES.map((item) => {
                    const copy = r.soundscapes[item.id];
                    const active = soundscape === item.id;
                    return (
                      <button
                        key={item.id}
                        type="button"
                        aria-pressed={active}
                        title={copy.description}
                        onClick={() => chooseSoundscape(item.id)}
                        className={[
                          "inline-flex min-h-7 items-center gap-1 rounded-full border px-2.5 text-[11px] font-medium transition",
                          active
                            ? "relax-pill-active"
                            : "border-transparent text-[var(--relax-ink-muted)] hover:bg-[var(--relax-pill-hover)] hover:text-[var(--relax-ink)]",
                        ].join(" ")}
                      >
                        {SOUND_ICONS[item.id]}
                        {copy.label}
                      </button>
                    );
                  })}
                </div>

                <label
                  title={r.audioHint}
                  className="ml-auto flex items-center gap-1.5 text-[11px] text-[var(--relax-ink-muted)]"
                >
                  <Volume2
                    aria-hidden="true"
                    size={13}
                    className="shrink-0 text-[var(--relax-ink-soft)]"
                  />
                  <span className="sr-only">{r.volumeLabel}</span>
                  <input
                    type="range"
                    min={0}
                    max={100}
                    step={1}
                    value={Math.round(volume * 100)}
                    aria-label={r.volumeLabel}
                    onChange={(event) =>
                      handleVolumeChange(Number(event.target.value))
                    }
                    className="w-20 accent-[var(--accent)] sm:w-24"
                  />
                  <output className="w-8 shrink-0 text-right text-[10px] tabular-nums text-[var(--relax-ink-muted)]">
                    {Math.round(volume * 100)}%
                  </output>
                </label>
              </div>
            </div>
          </section>
        </div>
      </div>
    </main>
  );
}
