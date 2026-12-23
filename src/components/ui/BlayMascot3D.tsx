import {
  useCallback,
  useEffect,
  useId,
  useRef,
  useState,
  type KeyboardEvent as ReactKeyboardEvent,
  type MouseEvent as ReactMouseEvent,
  type PointerEvent as ReactPointerEvent,
} from "react";

export type MascotMood =
  | "happy"
  | "chill"
  | "sleepy"
  | "sleeping"
  | "focus"
  | "relaxed"
  | "concerned"
  | "warm"
  | "excited"
  | "celebrating"
  | "rainy"
  | "low_battery"
  | "high_cpu"
  | "high_ram"
  | "break_time"
  | "break"
  | "danger";

export type MascotReaction =
  | "celebrate"
  | "love"
  | "cool"
  | "wink"
  | "coffee"
  | "annoyed";

export type BreathingPhase = "in" | "hold" | "out";

interface BlayMascot3DProps {
  mood?: MascotMood;
  forcedReaction?: MascotReaction | null;
  breathingPhase?: BreathingPhase | null;
  size?: number;
  interactive?: boolean;
  label?: string;
  title?: string;
  className?: string;
  onPoke?: (reaction: MascotReaction, pokeCount: number) => void;
}

const REACTION_CYCLE: MascotReaction[] = [
  "celebrate",
  "love",
  "cool",
  "wink",
];

const REACTION_DURATION_MS = 2800;
const POKE_WINDOW_MS = 6500;

/**
 * Lightweight 3D-shaded interactive companion mascot inspired by the chubby
 * ceramic blay.me robot. Uses layered volumetric SVG shading + rAF-throttled
 * CSS-variable eye tracking (zero React re-renders on pointermove) and pauses
 * idle animations whenever the document is hidden/unfocused to minimize CPU.
 */
export function BlayMascot3D({
  mood = "chill",
  forcedReaction = null,
  breathingPhase = null,
  size = 56,
  interactive = false,
  label,
  title,
  className = "",
  onPoke,
}: BlayMascot3DProps) {
  const uid = useId().replace(/:/g, "");
  const containerRef = useRef<HTMLDivElement | null>(null);
  const tiltRef = useRef<HTMLDivElement | null>(null);
  const visorRef = useRef<SVGGElement | null>(null);
  const faceRef = useRef<SVGGElement | null>(null);
  const antennaRef = useRef<SVGGElement | null>(null);
  const rafRef = useRef<number | null>(null);
  const pendingPointerRef = useRef<{ x: number; y: number } | null>(null);

  const [hovered, setHovered] = useState(false);
  const [animPaused, setAnimPaused] = useState(false);
  const [reaction, setReaction] = useState<MascotReaction | null>(null);
  const [bounceKey, setBounceKey] = useState(0);
  const pokeTimesRef = useRef<number[]>([]);
  const pokeIndexRef = useRef(0);
  const reactionTimerRef = useRef<number | null>(null);

  useEffect(() => {
    return () => {
      if (reactionTimerRef.current !== null) {
        window.clearTimeout(reactionTimerRef.current);
      }
      if (rafRef.current !== null) {
        window.cancelAnimationFrame(rafRef.current);
      }
    };
  }, []);

  // Pause idle CSS animations when the widget is hidden or blurred to keep
  // WebKitGTK / Chromium CPU usage near 0% while working in other windows.
  useEffect(() => {
    if (typeof document === "undefined" || typeof window === "undefined") return;
    const syncVisibility = () => {
      setAnimPaused(document.visibilityState === "hidden");
    };
    const onBlur = () => setAnimPaused(true);
    const onFocus = () => setAnimPaused(document.visibilityState === "hidden");
    document.addEventListener("visibilitychange", syncVisibility);
    window.addEventListener("blur", onBlur);
    window.addEventListener("focus", onFocus);
    return () => {
      document.removeEventListener("visibilitychange", syncVisibility);
      window.removeEventListener("blur", onBlur);
      window.removeEventListener("focus", onFocus);
    };
  }, []);

  const applyLookDom = useCallback((nx: number, ny: number, isHover: boolean) => {
    const rx = (-ny * 14).toFixed(1);
    const ry = (nx * 16).toFixed(1);
    const lookX = nx * 3.2;
    const lookY = ny * 2.2;
    if (tiltRef.current) {
      tiltRef.current.style.transform = `rotateX(${rx}deg) rotateY(${ry}deg) scale(${isHover ? 1.06 : 1})`;
    }
    if (visorRef.current) {
      visorRef.current.setAttribute(
        "transform",
        `translate(${(lookX * 0.42).toFixed(2)} ${(lookY * 0.42).toFixed(2)})`,
      );
    }
    if (faceRef.current) {
      faceRef.current.setAttribute(
        "transform",
        `translate(${lookX.toFixed(2)} ${lookY.toFixed(2)})`,
      );
    }
    if (antennaRef.current) {
      antennaRef.current.setAttribute(
        "transform",
        `translate(${(-lookX * 0.35).toFixed(2)} 0)`,
      );
    }
  }, []);

  const resetLookDom = useCallback(() => {
    if (tiltRef.current) {
      tiltRef.current.style.transform = "";
    }
    visorRef.current?.setAttribute("transform", "translate(0 0)");
    faceRef.current?.setAttribute("transform", "translate(0 0)");
    antennaRef.current?.setAttribute("transform", "translate(0 0)");
  }, []);

  // Zero-re-render pointer eye tracking coalesced via requestAnimationFrame.
  useEffect(() => {
    if (!interactive || typeof window === "undefined") return;
    const flush = () => {
      rafRef.current = null;
      const pt = pendingPointerRef.current;
      const el = containerRef.current;
      if (!pt || !el) return;
      const rect = el.getBoundingClientRect();
      if (rect.width <= 0 || rect.height <= 0) return;
      const cx = rect.left + rect.width / 2;
      const cy = rect.top + rect.height / 2;
      const nx = Math.max(-1, Math.min(1, (pt.x - cx) / (rect.width * 1.6)));
      const ny = Math.max(-1, Math.min(1, (pt.y - cy) / (rect.height * 1.6)));
      applyLookDom(nx, ny, hovered);
    };
    const handleMove = (event: PointerEvent) => {
      pendingPointerRef.current = { x: event.clientX, y: event.clientY };
      if (rafRef.current === null) {
        rafRef.current = window.requestAnimationFrame(flush);
      }
    };
    const handleBlur = () => {
      pendingPointerRef.current = null;
      resetLookDom();
    };
    window.addEventListener("pointermove", handleMove, { passive: true });
    window.addEventListener("blur", handleBlur);
    return () => {
      window.removeEventListener("pointermove", handleMove);
      window.removeEventListener("blur", handleBlur);
      if (rafRef.current !== null) {
        window.cancelAnimationFrame(rafRef.current);
        rafRef.current = null;
      }
    };
  }, [interactive, hovered, applyLookDom, resetLookDom]);

  const triggerPoke = useCallback(() => {
    if (!interactive) return;
    const now = Date.now();
    pokeTimesRef.current = pokeTimesRef.current
      .filter((ts) => now - ts <= POKE_WINDOW_MS)
      .concat(now);
    const recentCount = pokeTimesRef.current.length;

    const nextReaction: MascotReaction =
      recentCount >= 4
        ? "annoyed"
        : REACTION_CYCLE[pokeIndexRef.current++ % REACTION_CYCLE.length]!;

    setReaction(nextReaction);
    setBounceKey((k) => k + 1);
    onPoke?.(nextReaction, recentCount);

    if (reactionTimerRef.current !== null) {
      window.clearTimeout(reactionTimerRef.current);
    }
    reactionTimerRef.current = window.setTimeout(() => {
      setReaction(null);
      reactionTimerRef.current = null;
    }, REACTION_DURATION_MS);
  }, [interactive, onPoke]);

  const handlePointerDown = (event: ReactPointerEvent<HTMLDivElement>) => {
    if (!interactive) return;
    event.stopPropagation();
  };

  const handleMouseDown = (event: ReactMouseEvent<HTMLDivElement>) => {
    if (!interactive) return;
    event.stopPropagation();
  };

  const handleClick = (event: ReactMouseEvent<HTMLDivElement>) => {
    if (!interactive) return;
    event.stopPropagation();
    triggerPoke();
  };

  const handleKeyDown = (event: ReactKeyboardEvent<HTMLDivElement>) => {
    if (!interactive) return;
    if (event.key === "Enter" || event.key === " ") {
      event.preventDefault();
      event.stopPropagation();
      triggerPoke();
    }
  };

  const effectiveReaction = forcedReaction ?? reaction;
  const activeState = breathingPhase ? "sleeping" : (effectiveReaction ?? mood);

  const isDanger = activeState === "danger";
  const isHighCpu = activeState === "high_cpu";
  const isHighRam = activeState === "high_ram";
  const isLowBattery = activeState === "low_battery";
  const isSleeping = activeState === "sleeping" || activeState === "sleepy";
  const isCelebrating = activeState === "celebrate" || activeState === "celebrating";
  const isExcited = activeState === "excited";
  const isRainy = activeState === "rainy";
  const isRelaxed = activeState === "relaxed";
  const isLove = activeState === "love";
  const isCoffee = activeState === "coffee";
  const isCool = activeState === "cool" || activeState === "focus";
  const isBreak = activeState === "break" || activeState === "break_time";
  const isAnnoyed = activeState === "annoyed";
  const isWarm = activeState === "warm" || activeState === "concerned";
  const isWink =
    activeState === "wink" ||
    activeState === "chill" ||
    activeState === "happy" ||
    isCoffee ||
    isRainy;

  const isAlertAura = isDanger || isHighCpu || isHighRam || isLowBattery;
  const isWarnAura = isBreak || isWarm;

  const motionClass = breathingPhase
    ? breathingPhase === "in"
      ? "mascot-breathe-in"
      : breathingPhase === "hold"
        ? "mascot-breathe-hold"
        : "mascot-breathe-out"
    : bounceKey > 0 && effectiveReaction !== null
      ? "mascot-body-bounce"
      : isDanger || isHighCpu
        ? "mascot-body-shiver"
        : isSleeping || isLowBattery
          ? "mascot-body-sleep"
          : "mascot-body-float";

  const shellGradId = `mascot-shell-${uid}`;
  const limbGradId = `mascot-limb-${uid}`;
  const visorGradId = `mascot-visor-${uid}`;
  const sheenGradId = `mascot-sheen-${uid}`;
  const shadowGradId = `mascot-shadow-${uid}`;
  const glowGradId = `mascot-glow-${uid}`;

  return (
    <div
      ref={containerRef}
      role={interactive ? "button" : undefined}
      tabIndex={interactive ? 0 : undefined}
      aria-label={interactive ? (label ?? "blay.me mascot") : undefined}
      aria-hidden={interactive ? undefined : true}
      title={title}
      data-testid="blay-mascot-3d"
      data-mood={mood}
      data-reaction={effectiveReaction ?? ""}
      data-breathing={breathingPhase ?? ""}
      data-hovered={hovered ? "true" : "false"}
      data-anim-active={
        !animPaused && (effectiveReaction !== null || breathingPhase !== null)
          ? "true"
          : "false"
      }
      data-anim-paused={animPaused && !hovered && !breathingPhase ? "true" : "false"}
      onPointerDown={handlePointerDown}
      onMouseDown={handleMouseDown}
      onPointerEnter={() => {
        if (!interactive) return;
        setHovered(true);
        setAnimPaused(false);
      }}
      onPointerLeave={() => {
        if (!interactive) return;
        setHovered(false);
        resetLookDom();
      }}
      onClick={handleClick}
      onKeyDown={handleKeyDown}
      style={{ width: size, height: size }}
      className={[
        "mascot-stage relative inline-flex shrink-0 select-none items-center justify-center",
        interactive
          ? "cursor-pointer rounded-full focus-visible:outline-none"
          : "pointer-events-none",
        className,
      ].join(" ")}
    >
      <div
        ref={tiltRef}
        key={bounceKey > 0 && reaction ? `bounce-${bounceKey}` : "idle"}
        className={[
          "h-full w-full transition-transform duration-150 ease-out",
          motionClass,
        ].join(" ")}
        style={{ transformStyle: "preserve-3d" }}
      >
        <svg
          viewBox="0 0 100 100"
          width={size}
          height={size}
          className="h-full w-full overflow-visible"
        >
          <defs>
            <radialGradient id={shellGradId} cx="34%" cy="24%" r="72%" fx="28%" fy="18%">
              <stop offset="0%" stopColor="var(--mascot-shell-hi)" />
              <stop offset="56%" stopColor="var(--mascot-shell-mid)" />
              <stop offset="86%" stopColor="var(--mascot-shell-lo)" />
              <stop offset="100%" stopColor="var(--mascot-shell-rim)" />
            </radialGradient>

            <radialGradient id={limbGradId} cx="35%" cy="25%" r="75%">
              <stop offset="0%" stopColor="var(--mascot-shell-hi)" />
              <stop offset="65%" stopColor="var(--mascot-shell-mid)" />
              <stop offset="100%" stopColor="var(--mascot-shell-lo)" />
            </radialGradient>

            <linearGradient id={visorGradId} x1="20%" y1="0%" x2="80%" y2="100%">
              <stop offset="0%" stopColor="var(--mascot-visor-hi)" />
              <stop offset="48%" stopColor="var(--mascot-visor-mid)" />
              <stop offset="100%" stopColor="var(--mascot-visor-lo)" />
            </linearGradient>

            <linearGradient id={sheenGradId} x1="0%" y1="0%" x2="0%" y2="100%">
              <stop offset="0%" stopColor="var(--mascot-visor-sheen)" />
              <stop offset="100%" stopColor="transparent" />
            </linearGradient>

            <radialGradient id={shadowGradId} cx="50%" cy="50%" r="50%">
              <stop offset="0%" stopColor="var(--mascot-shadow)" />
              <stop offset="100%" stopColor="transparent" />
            </radialGradient>

            <radialGradient id={glowGradId} cx="50%" cy="50%" r="50%">
              <stop
                offset="0%"
                stopColor={
                  isAlertAura
                    ? "var(--danger)"
                    : isWarnAura
                      ? "var(--warn)"
                      : isCool || isRainy
                        ? "var(--secondary)"
                        : "var(--accent)"
                }
                stopOpacity="0.24"
              />
              <stop offset="100%" stopColor="transparent" />
            </radialGradient>
          </defs>

          <circle cx="50" cy="54" r="42" fill={`url(#${glowGradId})`} />
          <ellipse cx="50" cy="91" rx="26" ry="5.5" fill={`url(#${shadowGradId})`} />

          {/* Two iconic tilted antennas */}
          <g ref={antennaRef} className="mascot-antenna-sway">
            <rect
              x="44.5"
              y="7"
              width="5.2"
              height="15"
              rx="2.6"
              transform="rotate(-11 47 16)"
              fill="var(--mascot-antenna)"
            />
            <rect
              x="53.5"
              y="8.5"
              width="5.2"
              height="14"
              rx="2.6"
              transform="rotate(20 56 16)"
              fill="var(--mascot-antenna)"
            />
            <rect
              x="45.8"
              y="9"
              width="1.3"
              height="5"
              rx="0.65"
              transform="rotate(-11 47 16)"
              fill="var(--mascot-visor-sheen)"
            />
            <rect
              x="54.8"
              y="10.2"
              width="1.3"
              height="4.5"
              rx="0.65"
              transform="rotate(20 56 16)"
              fill="var(--mascot-visor-sheen)"
            />
          </g>

          {/* Stubby 3D Feet */}
          <ellipse
            cx="37"
            cy="83.5"
            rx="8.2"
            ry="6.4"
            fill={`url(#${limbGradId})`}
            stroke="var(--mascot-outline)"
            strokeWidth="2.6"
          />
          <ellipse
            cx="63"
            cy="83.5"
            rx="8.2"
            ry="6.4"
            fill={`url(#${limbGradId})`}
            stroke="var(--mascot-outline)"
            strokeWidth="2.6"
          />

          {/* Left Arm */}
          <ellipse
            cx={isCelebrating || isExcited ? "14" : "16.5"}
            cy={isCelebrating || isExcited ? "48" : isLove ? "64" : "60"}
            rx="7.5"
            ry="9.5"
            transform={
              isCelebrating || isExcited
                ? "rotate(-48 14 48)"
                : isLove
                  ? "rotate(32 16.5 64)"
                  : "rotate(-22 16.5 60)"
            }
            fill={`url(#${limbGradId})`}
            stroke="var(--mascot-outline)"
            strokeWidth="2.6"
          />

          {/* Right Arm */}
          <ellipse
            cx={isCelebrating || isExcited ? "86" : isCool || isRainy ? "85" : "83.5"}
            cy={isCelebrating || isExcited ? "48" : isCool || isRainy ? "55" : isLove ? "64" : "60"}
            rx="7.5"
            ry="9.5"
            transform={
              isCelebrating || isExcited
                ? "rotate(48 86 48)"
                : isCool || isRainy
                  ? "rotate(32 85 55)"
                  : isLove
                    ? "rotate(-32 83.5 64)"
                    : "rotate(22 83.5 60)"
            }
            fill={`url(#${limbGradId})`}
            stroke="var(--mascot-outline)"
            strokeWidth="2.6"
          />

          {/* Chubby 3D Ceramic Body */}
          <rect
            x="17.5"
            y="21"
            width="65"
            height="62"
            rx="27"
            fill={`url(#${shellGradId})`}
            stroke="var(--mascot-outline)"
            strokeWidth="2.9"
          />
          <path
            d="M 27 31 C 31 24.5, 42 23.5, 51 24"
            fill="none"
            stroke="var(--mascot-shell-hi)"
            strokeWidth="3.2"
            strokeLinecap="round"
            opacity="0.92"
          />

          {/* Glossy Dark Visor */}
          <g ref={visorRef}>
            <rect
              x="25.5"
              y="30"
              width="49"
              height="38"
              rx="16"
              fill={`url(#${visorGradId})`}
              stroke="var(--mascot-outline)"
              strokeWidth="2.2"
            />
            <path
              d="M 32 33.5 H 68 C 70.5 33.5 72 35.5 72 38 C 61 42.5 39 42.5 28 38 C 28 35.5 29.5 33.5 32 33.5 Z"
              fill={`url(#${sheenGradId})`}
            />

            {/* Expressive Face */}
            <g ref={faceRef}>
              {!isDanger && !isAnnoyed && !isHighCpu && !isHighRam ? (
                <>
                  <ellipse
                    cx="34.5"
                    cy="54.5"
                    rx="3.4"
                    ry="2.1"
                    fill="var(--mascot-blush)"
                    opacity={hovered ? "0.95" : "0.82"}
                  />
                  <ellipse
                    cx="65.5"
                    cy="54.5"
                    rx="3.4"
                    ry="2.1"
                    fill="var(--mascot-blush)"
                    opacity={hovered ? "0.95" : "0.82"}
                  />
                </>
              ) : null}

              {isSleeping ? (
                <>
                  <path
                    d="M 35 49 Q 39 53 43 49"
                    fill="none"
                    stroke="var(--mascot-eye)"
                    strokeWidth="2.6"
                    strokeLinecap="round"
                  />
                  <path
                    d="M 57 49 Q 61 53 65 49"
                    fill="none"
                    stroke="var(--mascot-eye)"
                    strokeWidth="2.6"
                    strokeLinecap="round"
                  />
                  <circle cx="50" cy="54" r="1.4" fill="var(--mascot-mouth)" />
                </>
              ) : isCelebrating ? (
                <>
                  <path
                    d="M 35 44.5 L 42 48.5 L 35 52.5"
                    fill="none"
                    stroke="var(--mascot-eye)"
                    strokeWidth="2.8"
                    strokeLinecap="round"
                    strokeLinejoin="round"
                  />
                  <path
                    d="M 65 44.5 L 58 48.5 L 65 52.5"
                    fill="none"
                    stroke="var(--mascot-eye)"
                    strokeWidth="2.8"
                    strokeLinecap="round"
                    strokeLinejoin="round"
                  />
                  <path
                    d="M 44 52.5 Q 50 62 56 52.5 Z"
                    fill="var(--mascot-mouth)"
                  />
                </>
              ) : isExcited ? (
                <>
                  <circle cx="39" cy="47.5" r="4.6" fill="var(--mascot-eye)" />
                  <circle cx="61" cy="47.5" r="4.6" fill="var(--mascot-eye)" />
                  <circle cx="40.5" cy="45.8" r="1.5" fill="var(--mascot-spark)" />
                  <circle cx="62.5" cy="45.8" r="1.5" fill="var(--mascot-spark)" />
                  <path
                    d="M 43.5 52.5 Q 50 62.5 56.5 52.5 Z"
                    fill="var(--mascot-mouth)"
                  />
                </>
              ) : isRelaxed ? (
                <>
                  <path
                    d="M 35.5 48.5 Q 39.5 45 43.5 48.5"
                    fill="none"
                    stroke="var(--mascot-eye)"
                    strokeWidth="2.5"
                    strokeLinecap="round"
                  />
                  <path
                    d="M 56.5 48.5 Q 60.5 45 64.5 48.5"
                    fill="none"
                    stroke="var(--mascot-eye)"
                    strokeWidth="2.5"
                    strokeLinecap="round"
                  />
                  <path
                    d="M 46 54.5 Q 50 58 54 54.5"
                    fill="none"
                    stroke="var(--mascot-mouth)"
                    strokeWidth="2.3"
                    strokeLinecap="round"
                  />
                </>
              ) : isLove ? (
                <>
                  <path
                    d="M 35 49.5 Q 39 44 43 49.5"
                    fill="none"
                    stroke="var(--mascot-eye)"
                    strokeWidth="2.7"
                    strokeLinecap="round"
                  />
                  <path
                    d="M 57 49.5 Q 61 44 65 49.5"
                    fill="none"
                    stroke="var(--mascot-eye)"
                    strokeWidth="2.7"
                    strokeLinecap="round"
                  />
                  <path
                    d="M 45.5 53 Q 50 58.5 54.5 53 Z"
                    fill="var(--mascot-mouth)"
                  />
                </>
              ) : isCool ? (
                <>
                  <rect
                    x="32"
                    y="42"
                    width="15.5"
                    height="10.5"
                    rx="3.5"
                    fill="var(--mascot-sunglasses)"
                    stroke="var(--mascot-eye)"
                    strokeWidth="1.3"
                  />
                  <rect
                    x="52.5"
                    y="42"
                    width="15.5"
                    height="10.5"
                    rx="3.5"
                    fill="var(--mascot-sunglasses)"
                    stroke="var(--mascot-eye)"
                    strokeWidth="1.3"
                  />
                  <line
                    x1="47.5"
                    y1="45.5"
                    x2="52.5"
                    y2="45.5"
                    stroke="var(--mascot-eye)"
                    strokeWidth="1.5"
                  />
                  <line
                    x1="35"
                    y1="50"
                    x2="41"
                    y2="44"
                    stroke="var(--mascot-sunglasses-shine)"
                    strokeWidth="2"
                    strokeLinecap="round"
                  />
                  <line
                    x1="55.5"
                    y1="50"
                    x2="61.5"
                    y2="44"
                    stroke="var(--mascot-sunglasses-shine)"
                    strokeWidth="2"
                    strokeLinecap="round"
                  />
                  <path
                    d="M 46 56.5 Q 50.5 59.5 54.5 56"
                    fill="none"
                    stroke="var(--mascot-eye)"
                    strokeWidth="2.1"
                    strokeLinecap="round"
                  />
                </>
              ) : isLowBattery ? (
                <>
                  {/* Tired half-lidded eyes */}
                  <line
                    x1="34.5"
                    y1="47.5"
                    x2="43.5"
                    y2="49"
                    stroke="var(--mascot-eye)"
                    strokeWidth="2.6"
                    strokeLinecap="round"
                  />
                  <line
                    x1="65.5"
                    y1="47.5"
                    x2="56.5"
                    y2="49"
                    stroke="var(--mascot-eye)"
                    strokeWidth="2.6"
                    strokeLinecap="round"
                  />
                  <path
                    d="M 46.5 57 Q 50 54.5 53.5 57"
                    fill="none"
                    stroke="var(--warn)"
                    strokeWidth="2.2"
                    strokeLinecap="round"
                  />
                </>
              ) : isHighRam ? (
                <>
                  {/* Dizzy overloaded eyes */}
                  <path
                    d="M 35.5 44.5 L 42.5 51.5 M 42.5 44.5 L 35.5 51.5"
                    stroke="var(--mascot-eye)"
                    strokeWidth="2.4"
                    strokeLinecap="round"
                  />
                  <path
                    d="M 57.5 44.5 L 64.5 51.5 M 64.5 44.5 L 57.5 51.5"
                    stroke="var(--mascot-eye)"
                    strokeWidth="2.4"
                    strokeLinecap="round"
                  />
                  <path
                    d="M 45 56.5 Q 47.5 54 50 56.5 T 55 56.5"
                    fill="none"
                    stroke="var(--warn)"
                    strokeWidth="2.1"
                    strokeLinecap="round"
                  />
                </>
              ) : isDanger || isHighCpu ? (
                <>
                  <circle cx="39" cy="47.5" r="4.6" fill="var(--mascot-eye)" />
                  <circle cx="61" cy="47.5" r="4.6" fill="var(--mascot-eye)" />
                  <circle cx="39" cy="47.5" r="1.8" fill="var(--danger)" />
                  <circle cx="61" cy="47.5" r="1.8" fill="var(--danger)" />
                  <ellipse cx="50" cy="56.5" rx="4.2" ry="3.2" fill="var(--danger)" />
                </>
              ) : isBreak || isWarm ? (
                <>
                  <ellipse cx="39.5" cy="47.5" rx="3.3" ry="4.5" fill="var(--mascot-eye)" />
                  <ellipse cx="60.5" cy="47.5" rx="3.3" ry="4.5" fill="var(--mascot-eye)" />
                  <path
                    d="M 46.5 56.5 Q 50 54.5 53.5 56.5"
                    fill="none"
                    stroke="var(--mascot-eye)"
                    strokeWidth="2.1"
                    strokeLinecap="round"
                  />
                </>
              ) : isAnnoyed ? (
                <>
                  <line
                    x1="35"
                    y1="47.5"
                    x2="43"
                    y2="47.5"
                    stroke="var(--mascot-eye)"
                    strokeWidth="2.8"
                    strokeLinecap="round"
                  />
                  <line
                    x1="57"
                    y1="47.5"
                    x2="65"
                    y2="47.5"
                    stroke="var(--mascot-eye)"
                    strokeWidth="2.8"
                    strokeLinecap="round"
                  />
                  <line
                    x1="46.5"
                    y1="56"
                    x2="53.5"
                    y2="55"
                    stroke="var(--mascot-eye)"
                    strokeWidth="2.2"
                    strokeLinecap="round"
                  />
                </>
              ) : isWink ? (
                <>
                  <ellipse cx="39.5" cy="47.5" rx="3.4" ry="4.8" fill="var(--mascot-eye)" />
                  <path
                    d="M 64.5 44.5 L 57.5 48 L 64.5 51.5"
                    fill="none"
                    stroke="var(--mascot-eye)"
                    strokeWidth="2.8"
                    strokeLinecap="round"
                    strokeLinejoin="round"
                  />
                  <path
                    d="M 44.5 52.5 Q 50 61 55.5 52.5 Z"
                    fill="var(--mascot-mouth)"
                  />
                </>
              ) : null}
            </g>
          </g>

          {/* Umbrella prop when Rainy */}
          {isRainy ? (
            <g>
              <line
                x1="82"
                y1="14"
                x2="82"
                y2="56"
                stroke="var(--mascot-outline)"
                strokeWidth="2.4"
                strokeLinecap="round"
              />
              <path
                d="M 55 18 C 58 3, 96 3, 99 18 Q 88 14 77 18 Q 66 14 55 18 Z"
                fill="var(--mascot-umbrella)"
                stroke="var(--mascot-outline)"
                strokeWidth="2.1"
                strokeLinejoin="round"
              />
              <circle cx="14" cy="22" r="2.2" fill="var(--mascot-raindrop)" />
              <circle cx="9" cy="34" r="1.8" fill="var(--mascot-raindrop)" />
            </g>
          ) : null}

          {/* Sweat drop prop for High CPU */}
          {isHighCpu ? (
            <path
              d="M 80 28 C 80 28 85 35 85 38.5 A 5 5 0 1 1 75 38.5 C 75 35 80 28 80 28 Z"
              fill="var(--mascot-raindrop)"
              stroke="var(--mascot-outline)"
              strokeWidth="1.6"
            />
          ) : null}

          {/* Low battery mini badge */}
          {isLowBattery ? (
            <g>
              <rect
                x="70"
                y="14"
                width="20"
                height="11"
                rx="2.5"
                fill="var(--surface-base)"
                stroke="var(--danger)"
                strokeWidth="1.8"
              />
              <rect x="90" y="17.5" width="2.5" height="4" rx="1" fill="var(--danger)" />
              <rect x="72.5" y="16.5" width="4.5" height="6" rx="1" fill="var(--danger)" />
            </g>
          ) : null}

          {isLove ? (
            <path
              className="mascot-heart-beat"
              d="M 50 79 C 50 79 36 70.5 36 62.5 C 36 58.2 39.4 55.5 43.2 55.5 C 46.2 55.5 48.6 57.2 50 59.5 C 51.4 57.2 53.8 55.5 56.8 55.5 C 60.6 55.5 64 58.2 64 62.5 C 64 70.5 50 79 50 79 Z"
              fill="var(--mascot-heart)"
              stroke="var(--mascot-outline)"
              strokeWidth="2"
            />
          ) : null}

          {isBreak ? (
            <g>
              <path
                d="M 50 58 L 62 78 H 38 Z"
                fill="var(--mascot-alert-bg)"
                stroke="var(--mascot-outline)"
                strokeWidth="2.2"
                strokeLinejoin="round"
              />
              <line
                x1="50"
                y1="65"
                x2="50"
                y2="71.5"
                stroke="var(--mascot-alert-ink)"
                strokeWidth="2.4"
                strokeLinecap="round"
              />
              <circle cx="50" cy="75" r="1.4" fill="var(--mascot-alert-ink)" />
            </g>
          ) : null}

          {isCelebrating || isCool || isExcited ? (
            <g className="mascot-spark-pop">
              <line
                x1="8"
                y1="26"
                x2="15"
                y2="30"
                stroke="var(--mascot-spark)"
                strokeWidth="3"
                strokeLinecap="round"
              />
              <line
                x1="6"
                y1="36"
                x2="13.5"
                y2="36.5"
                stroke="var(--mascot-spark)"
                strokeWidth="3"
                strokeLinecap="round"
              />
              <line
                x1="86"
                y1="26"
                x2="92"
                y2="22"
                stroke="var(--mascot-spark)"
                strokeWidth="3"
                strokeLinecap="round"
              />
            </g>
          ) : null}

          {isDanger ? (
            <g className="mascot-spark-pop">
              <line
                x1="84"
                y1="12"
                x2="82"
                y2="22"
                stroke="var(--danger)"
                strokeWidth="3.2"
                strokeLinecap="round"
              />
              <circle cx="81.2" cy="26.5" r="1.8" fill="var(--danger)" />
              <line
                x1="91"
                y1="15"
                x2="88.5"
                y2="24"
                stroke="var(--danger)"
                strokeWidth="3"
                strokeLinecap="round"
              />
              <circle cx="87.7" cy="28.2" r="1.6" fill="var(--danger)" />
            </g>
          ) : null}

          {isAnnoyed ? (
            <text x="81" y="26" fontSize="16" fontWeight="800" fill="var(--warn)">
              ?
            </text>
          ) : null}

          {isSleeping && !breathingPhase ? (
            <g className="mascot-zzz-rise">
              <text x="74" y="26" fontSize="11" fontWeight="800" fill="var(--mascot-zzz)">
                Z
              </text>
              <text x="82" y="18" fontSize="14" fontWeight="800" fill="var(--mascot-zzz)">
                z
              </text>
            </g>
          ) : null}

          {isCoffee ? (
            <g>
              <path
                className="mascot-steam"
                d="M 76 53 Q 78 49 76 45 M 82 52 Q 84 48 82 44"
                fill="none"
                stroke="var(--mascot-shell-hi)"
                strokeWidth="2"
                strokeLinecap="round"
                opacity="0.85"
              />
              <rect
                x="69"
                y="57"
                width="20"
                height="20"
                rx="4.5"
                fill="var(--mascot-mug)"
                stroke="var(--mascot-outline)"
                strokeWidth="2.3"
              />
              <path
                d="M 89 62 H 92 C 95 62 95 72 92 72 H 89"
                fill="none"
                stroke="var(--mascot-outline)"
                strokeWidth="2.3"
                strokeLinecap="round"
              />
              <ellipse cx="79" cy="60.5" rx="7" ry="2.2" fill="var(--mascot-coffee)" />
            </g>
          ) : null}

          {breathingPhase ? (
            <circle
              cx="50"
              cy="52"
              r="45"
              fill="none"
              stroke="var(--accent)"
              strokeWidth="1.8"
              strokeDasharray="6 4"
              opacity="0.65"
            />
          ) : null}
        </svg>
      </div>
    </div>
  );
}
