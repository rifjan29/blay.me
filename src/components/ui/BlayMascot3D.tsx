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
  | "chill"
  | "focus"
  | "warm"
  | "break"
  | "danger"
  | "sleeping";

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
 * ceramic blay.me robot. Uses layered volumetric SVG shading + CSS 3D tilt +
 * live cursor eye-tracking with zero WebGL/VRAM overhead.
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
  const [tilt, setTilt] = useState({ rx: 0, ry: 0, lookX: 0, lookY: 0 });
  const [hovered, setHovered] = useState(false);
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
    };
  }, []);

  const updateLookFromClient = useCallback((clientX: number, clientY: number) => {
    const el = containerRef.current;
    if (!el) return;
    const rect = el.getBoundingClientRect();
    if (rect.width <= 0 || rect.height <= 0) return;
    const cx = rect.left + rect.width / 2;
    const cy = rect.top + rect.height / 2;
    const nx = Math.max(-1, Math.min(1, (clientX - cx) / (rect.width * 1.4)));
    const ny = Math.max(-1, Math.min(1, (clientY - cy) / (rect.height * 1.4)));
    setTilt({
      rx: -ny * 15,
      ry: nx * 18,
      lookX: nx * 3.4,
      lookY: ny * 2.4,
    });
  }, []);

  // Track pointer across the window subtly while interactive so the mascot
  // feels genuinely alive without needing heavy animation loops.
  useEffect(() => {
    if (!interactive || typeof window === "undefined") return;
    const handleMove = (event: PointerEvent) => {
      updateLookFromClient(event.clientX, event.clientY);
    };
    const handleBlur = () => {
      setTilt({ rx: 0, ry: 0, lookX: 0, lookY: 0 });
    };
    window.addEventListener("pointermove", handleMove, { passive: true });
    window.addEventListener("blur", handleBlur);
    return () => {
      window.removeEventListener("pointermove", handleMove);
      window.removeEventListener("blur", handleBlur);
    };
  }, [interactive, updateLookFromClient]);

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
  const isSleeping = activeState === "sleeping";
  const isCelebrating = activeState === "celebrate";
  const isLove = activeState === "love";
  const isCoffee = activeState === "coffee";
  const isCool = activeState === "cool" || activeState === "focus";
  const isBreak = activeState === "break";
  const isAnnoyed = activeState === "annoyed";
  const isWink = activeState === "wink" || activeState === "chill" || isCoffee;
  const isWarm = activeState === "warm";

  const motionClass = breathingPhase
    ? breathingPhase === "in"
      ? "mascot-breathe-in"
      : breathingPhase === "hold"
        ? "mascot-breathe-hold"
        : "mascot-breathe-out"
    : bounceKey > 0 && effectiveReaction !== null
      ? "mascot-body-bounce"
      : isDanger
        ? "mascot-body-shiver"
        : isSleeping
          ? "mascot-body-sleep"
          : "mascot-body-float";

  const shellGradId = `mascot-shell-${uid}`;
  const limbGradId = `mascot-limb-${uid}`;
  const visorGradId = `mascot-visor-${uid}`;
  const sheenGradId = `mascot-sheen-${uid}`;
  const shadowGradId = `mascot-shadow-${uid}`;
  const glowGradId = `mascot-glow-${uid}`;

  const visorTx = tilt.lookX * 0.45;
  const visorTy = tilt.lookY * 0.45;
  const eyeTx = tilt.lookX;
  const eyeTy = tilt.lookY;
  const antennaTx = -tilt.lookX * 0.4;

  const transformStyle =
    interactive && !breathingPhase
      ? `rotateX(${tilt.rx.toFixed(1)}deg) rotateY(${tilt.ry.toFixed(1)}deg) scale(${hovered ? 1.06 : 1})`
      : undefined;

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
      onPointerDown={handlePointerDown}
      onMouseDown={handleMouseDown}
      onPointerEnter={() => interactive && setHovered(true)}
      onPointerLeave={() => {
        if (!interactive) return;
        setHovered(false);
        setTilt({ rx: 0, ry: 0, lookX: 0, lookY: 0 });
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
        key={bounceKey > 0 && reaction ? `bounce-${bounceKey}` : "idle"}
        className={["h-full w-full transition-transform duration-150 ease-out", motionClass].join(" ")}
        style={{
          transform: transformStyle,
          transformStyle: "preserve-3d",
        }}
      >
        <svg
          viewBox="0 0 100 100"
          width={size}
          height={size}
          className="h-full w-full overflow-visible"
        >
          <defs>
            {/* 3D Ceramic Body Radial Shading */}
            <radialGradient id={shellGradId} cx="34%" cy="24%" r="72%" fx="28%" fy="18%">
              <stop offset="0%" stopColor="var(--mascot-shell-hi)" />
              <stop offset="56%" stopColor="var(--mascot-shell-mid)" />
              <stop offset="86%" stopColor="var(--mascot-shell-lo)" />
              <stop offset="100%" stopColor="var(--mascot-shell-rim)" />
            </radialGradient>

            {/* 3D Limb Shading */}
            <radialGradient id={limbGradId} cx="35%" cy="25%" r="75%">
              <stop offset="0%" stopColor="var(--mascot-shell-hi)" />
              <stop offset="65%" stopColor="var(--mascot-shell-mid)" />
              <stop offset="100%" stopColor="var(--mascot-shell-lo)" />
            </radialGradient>

            {/* Glossy Dark Visor Gradient */}
            <linearGradient id={visorGradId} x1="20%" y1="0%" x2="80%" y2="100%">
              <stop offset="0%" stopColor="var(--mascot-visor-hi)" />
              <stop offset="48%" stopColor="var(--mascot-visor-mid)" />
              <stop offset="100%" stopColor="var(--mascot-visor-lo)" />
            </linearGradient>

            {/* Top Glass Reflection Sheen */}
            <linearGradient id={sheenGradId} x1="0%" y1="0%" x2="0%" y2="100%">
              <stop offset="0%" stopColor="var(--mascot-visor-sheen)" />
              <stop offset="100%" stopColor="transparent" />
            </linearGradient>

            {/* Ground Contact Shadow */}
            <radialGradient id={shadowGradId} cx="50%" cy="50%" r="50%">
              <stop offset="0%" stopColor="var(--mascot-shadow)" />
              <stop offset="100%" stopColor="transparent" />
            </radialGradient>

            {/* Ambient Aura Glow */}
            <radialGradient id={glowGradId} cx="50%" cy="50%" r="50%">
              <stop
                offset="0%"
                stopColor={
                  isDanger
                    ? "var(--danger)"
                    : isBreak || isWarm
                      ? "var(--warn)"
                      : isCool
                        ? "var(--secondary)"
                        : "var(--accent)"
                }
                stopOpacity="0.26"
              />
              <stop offset="100%" stopColor="transparent" />
            </radialGradient>
          </defs>

          {/* Soft ambient halo behind mascot */}
          <circle cx="50" cy="54" r="42" fill={`url(#${glowGradId})`} />

          {/* Ground 3D drop shadow */}
          <ellipse cx="50" cy="91" rx="26" ry="5.5" fill={`url(#${shadowGradId})`} />

          {/* Two iconic tilted antennas on top */}
          <g
            className="mascot-antenna-sway"
            transform={`translate(${antennaTx.toFixed(2)} 0)`}
          >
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
            {/* Tiny specular catchlight on antennas */}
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
            cx={isCelebrating ? "14" : "16.5"}
            cy={isCelebrating ? "48" : isLove ? "64" : "60"}
            rx="7.5"
            ry="9.5"
            transform={
              isCelebrating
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
            cx={isCelebrating ? "86" : isCool ? "85" : "83.5"}
            cy={isCelebrating ? "48" : isCool ? "55" : isLove ? "64" : "60"}
            rx="7.5"
            ry="9.5"
            transform={
              isCelebrating
                ? "rotate(48 86 48)"
                : isCool
                  ? "rotate(32 85 55)"
                  : isLove
                    ? "rotate(-32 83.5 64)"
                    : "rotate(22 83.5 60)"
            }
            fill={`url(#${limbGradId})`}
            stroke="var(--mascot-outline)"
            strokeWidth="2.6"
          />

          {/* Chubby 3D Rounded Ceramic Body */}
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

          {/* 3D Ceramic Specular Highlight on Top-Left Crown */}
          <path
            d="M 27 31 C 31 24.5, 42 23.5, 51 24"
            fill="none"
            stroke="var(--mascot-shell-hi)"
            strokeWidth="3.2"
            strokeLinecap="round"
            opacity="0.92"
          />

          {/* Dark Glossy Visor Faceplate (with subtle parallax shift) */}
          <g transform={`translate(${visorTx.toFixed(2)} ${visorTy.toFixed(2)})`}>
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
            {/* Curved glass reflection along top of visor */}
            <path
              d="M 32 33.5 H 68 C 70.5 33.5 72 35.5 72 38 C 61 42.5 39 42.5 28 38 C 28 35.5 29.5 33.5 32 33.5 Z"
              fill={`url(#${sheenGradId})`}
            />

            {/* Expressive Face (Eye-tracking layer) */}
            <g transform={`translate(${eyeTx.toFixed(2)} ${eyeTy.toFixed(2)})`}>
              {/* Rosy Cheeks */}
              {!isDanger && !isAnnoyed ? (
                <>
                  <ellipse cx="34.5" cy="54.5" rx="3.4" ry="2.1" fill="var(--mascot-blush)" opacity="0.85" />
                  <ellipse cx="65.5" cy="54.5" rx="3.4" ry="2.1" fill="var(--mascot-blush)" opacity="0.85" />
                </>
              ) : null}

              {/* EYES by mood / reaction */}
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
                  {/* Sleek dark 3D sunglasses */}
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
                  {/* Diagonal shine across sunglasses */}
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
              ) : isDanger ? (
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
                  {/* Iconic Gambar 1 wink: round left eye + "<" right wink + happy coral smile */}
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

          {/* Props & Floating Effects matching Gambar 1 */}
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

          {isCelebrating || isCool ? (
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
            <text
              x="81"
              y="26"
              fontSize="16"
              fontWeight="800"
              fill="var(--warn)"
            >
              ?
            </text>
          ) : null}

          {isSleeping && !breathingPhase ? (
            <g className="mascot-zzz-rise">
              <text
                x="74"
                y="26"
                fontSize="11"
                fontWeight="800"
                fill="var(--mascot-zzz)"
              >
                Z
              </text>
              <text
                x="82"
                y="18"
                fontSize="14"
                fontWeight="800"
                fill="var(--mascot-zzz)"
              >
                z
              </text>
            </g>
          ) : null}

          {isCoffee ? (
            <g>
              {/* Steaming coffee mug prop inspired by Gambar 1 */}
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
