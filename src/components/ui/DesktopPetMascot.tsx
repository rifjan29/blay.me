import {
  forwardRef,
  useId,
  useImperativeHandle,
  useRef,
} from "react";
import type { PetAction, PeekEdge, PeekStyle } from "../../features/pet/engine";

export interface PetPeekVisual {
  edge: PeekEdge;
  style: PeekStyle;
  phase?: "enter" | "exit";
}

export interface PetMascotHandle {
  /** Moves the eyes/visor/head subtly toward a normalized cursor vector. */
  setLook: (nx: number, ny: number) => void;
  resetLook: () => void;
}

interface DesktopPetMascotProps {
  action: PetAction;
  facing: "left" | "right";
  active: boolean;
  reducedMotion: boolean;
  petting: boolean;
  dragging: boolean;
  affection: number;
  peek: PetPeekVisual | null;
  className?: string;
}

/**
 * The desktop pet's animated body. It intentionally reuses the exact ceramic
 * robot geometry, gradients, visor, antennas, and face language of
 * `BlayMascot3D` so the roaming pet stays visually identical to the mascot in
 * the widget/dashboard, while adding pose, limb, prop, peek, and expression
 * animation for the behavior state machine.
 */
export const DesktopPetMascot = forwardRef<
  PetMascotHandle,
  DesktopPetMascotProps
>(function DesktopPetMascot(
  {
    action,
    facing,
    active,
    reducedMotion,
    petting,
    dragging,
    affection,
    peek,
    className = "",
  },
  ref,
) {
  const uid = useId().replace(/:/g, "");
  const tiltRef = useRef<HTMLDivElement | null>(null);
  const visorRef = useRef<SVGGElement | null>(null);
  const faceRef = useRef<SVGGElement | null>(null);
  const antennaRef = useRef<SVGGElement | null>(null);

  const shellGradId = `pet-shell-${uid}`;
  const limbGradId = `pet-limb-${uid}`;
  const visorGradId = `pet-visor-${uid}`;
  const sheenGradId = `pet-sheen-${uid}`;
  const shadowGradId = `pet-shadow-${uid}`;
  const glowGradId = `pet-glow-${uid}`;

  useImperativeHandle(
    ref,
    () => ({
      setLook(nx: number, ny: number) {
        const x = Math.max(-1, Math.min(1, nx));
        const y = Math.max(-1, Math.min(1, ny));
        if (tiltRef.current) {
          tiltRef.current.style.transform = `rotateX(${(-y * 9).toFixed(1)}deg) rotateY(${(x * 13).toFixed(1)}deg)`;
        }
        if (visorRef.current) {
          visorRef.current.setAttribute(
            "transform",
            `translate(${(x * 1.35).toFixed(2)} ${(y * 0.95).toFixed(2)})`,
          );
        }
        if (faceRef.current) {
          faceRef.current.setAttribute(
            "transform",
            `translate(${(x * 3.2).toFixed(2)} ${(y * 2.35).toFixed(2)})`,
          );
        }
        if (antennaRef.current) {
          antennaRef.current.setAttribute(
            "transform",
            `translate(${(-x * 1.15).toFixed(2)} ${(y * 0.35).toFixed(2)})`,
          );
        }
      },
      resetLook() {
        if (tiltRef.current) tiltRef.current.style.transform = "";
        visorRef.current?.setAttribute("transform", "translate(0 0)");
        faceRef.current?.setAttribute("transform", "translate(0 0)");
        antennaRef.current?.setAttribute("transform", "translate(0 0)");
      },
    }),
    [],
  );

  const expression = action.expression;
  const prop = action.prop;

  const isSleeping = expression === "sleeping";
  const isWaking = expression === "waking";
  const isStretch = expression === "stretch";
  const isSurprised = expression === "surprised";
  const isExcited = expression === "excited";
  const isHappy = expression === "happy" || expression === "petting";
  const isPetting = expression === "petting" || petting;
  const isCurious = expression === "curious";
  const isThinking = expression === "thinking";
  const isPlayful = expression === "playful";
  const isShy = expression === "shy";
  const isRelaxed = expression === "relaxed";
  const isFocused = expression === "focused";
  const isConcerned = expression === "concerned";
  const isHighCpu = expression === "high_cpu";
  const isHighRam = expression === "high_ram";
  const isLowBattery = expression === "low_battery";
  const isRainy = expression === "rainy";
  const isPrayer = expression === "prayer";
  const isJump = expression === "jump";

  const isAlert = isHighCpu || isHighRam || isLowBattery || isSurprised;
  const isWarn = isConcerned || isPrayer || isRainy;
  const blushOpacity = isShy || isPetting ? "0.96" : isHappy || isExcited ? "0.9" : "0.72";
  const heartCount = isPetting ? Math.min(3, 2 + Math.floor(affection / 4)) : 1;

  return (
    <div
      className={[
        "pet-mascot relative h-full w-full select-none",
        className,
      ].join(" ")}
      data-testid="pet-mascot"
      data-active={active ? "true" : "false"}
      data-reduced-motion={reducedMotion ? "true" : "false"}
      data-state={action.state}
      data-activity={action.activity}
      data-expression={expression}
      data-prop={prop ?? ""}
      data-petting={isPetting ? "true" : "false"}
      data-dragging={dragging ? "true" : "false"}
    >
      <div
        className="pet-peek-track h-full w-full"
        data-peek={peek ? "true" : "false"}
        data-peek-phase={peek?.phase ?? ""}
        data-peek-edge={peek?.edge ?? ""}
        data-peek-style={peek?.style ?? ""}
      >
        <div className="pet-facing h-full w-full" data-facing={facing}>
          <div className="pet-motion h-full w-full">
            <div
              ref={tiltRef}
              className="pet-tilt h-full w-full"
              style={{ transformStyle: "preserve-3d" }}
            >
              <svg
                viewBox="0 0 100 100"
                className="pet-svg h-full w-full overflow-visible"
                aria-hidden="true"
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
                        isAlert
                          ? "var(--danger)"
                          : isWarn
                            ? "var(--warn)"
                            : isFocused || isRainy
                              ? "var(--secondary)"
                              : "var(--accent)"
                      }
                      stopOpacity="0.24"
                    />
                    <stop offset="100%" stopColor="transparent" />
                  </radialGradient>
                </defs>

                <circle cx="50" cy="54" r="42" fill={`url(#${glowGradId})`} />
                <ellipse cx="50" cy="91" rx="25" ry="5" fill={`url(#${shadowGradId})`} />

                {/* Iconic tilted antennas, separated so look-shift and wiggle compose. */}
                <g ref={antennaRef}>
                  <g className="pet-antenna-wiggle">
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
                </g>

                {/* Stubby 3D feet, grouped for walk/run cycles. */}
                <g className="pet-foot pet-foot-left">
                  <ellipse
                    cx="37"
                    cy="83.5"
                    rx="8.2"
                    ry="6.4"
                    fill={`url(#${limbGradId})`}
                    stroke="var(--mascot-outline)"
                    strokeWidth="2.6"
                  />
                </g>
                <g className="pet-foot pet-foot-right">
                  <ellipse
                    cx="63"
                    cy="83.5"
                    rx="8.2"
                    ry="6.4"
                    fill={`url(#${limbGradId})`}
                    stroke="var(--mascot-outline)"
                    strokeWidth="2.6"
                  />
                </g>

                {/* Stubby arms */}
                <g className="pet-arm pet-arm-left">
                  <ellipse
                    cx="16.5"
                    cy="60"
                    rx="7.5"
                    ry="9.5"
                    fill={`url(#${limbGradId})`}
                    stroke="var(--mascot-outline)"
                    strokeWidth="2.6"
                  />
                </g>
                <g className="pet-arm pet-arm-right">
                  <ellipse
                    cx="83.5"
                    cy="60"
                    rx="7.5"
                    ry="9.5"
                    fill={`url(#${limbGradId})`}
                    stroke="var(--mascot-outline)"
                    strokeWidth="2.6"
                  />
                </g>

                {/* Ceramic body */}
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

                {/* Glossy visor and expressive face */}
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

                  <g ref={faceRef}>
                    <g className="pet-blink">
                      {!isConcerned && !isHighCpu && !isHighRam ? (
                        <>
                          <ellipse
                            cx="34.5"
                            cy="55.5"
                            rx="3.6"
                            ry="2.2"
                            fill="var(--mascot-blush)"
                            opacity={blushOpacity}
                          />
                          <ellipse
                            cx="65.5"
                            cy="55.5"
                            rx="3.6"
                            ry="2.2"
                            fill="var(--mascot-blush)"
                            opacity={blushOpacity}
                          />
                        </>
                      ) : null}

                      {isSleeping || isPrayer ? (
                        <>
                          <path
                            d="M 35 48.5 Q 39 52.5 43 48.5"
                            fill="none"
                            stroke="var(--mascot-eye)"
                            strokeWidth="2.6"
                            strokeLinecap="round"
                          />
                          <path
                            d="M 57 48.5 Q 61 52.5 65 48.5"
                            fill="none"
                            stroke="var(--mascot-eye)"
                            strokeWidth="2.6"
                            strokeLinecap="round"
                          />
                          {isSleeping ? (
                            <circle cx="50" cy="55" r="1.5" fill="var(--mascot-mouth)" />
                          ) : (
                            <path
                              d="M 46.5 54.5 Q 50 57 53.5 54.5"
                              fill="none"
                              stroke="var(--mascot-mouth)"
                              strokeWidth="2"
                              strokeLinecap="round"
                            />
                          )}
                        </>
                      ) : isWaking ? (
                        <>
                          <path
                            d="M 35 49 Q 39 52.5 43 49"
                            fill="none"
                            stroke="var(--mascot-eye)"
                            strokeWidth="2.5"
                            strokeLinecap="round"
                          />
                          <ellipse cx="60.5" cy="48" rx="3.2" ry="3.8" fill="var(--mascot-eye)" />
                          <circle cx="50" cy="55" r="1.7" fill="var(--mascot-mouth)" />
                        </>
                      ) : isStretch ? (
                        <>
                          <path
                            d="M 35 49 Q 39.5 44.5 44 49"
                            fill="none"
                            stroke="var(--mascot-eye)"
                            strokeWidth="2.6"
                            strokeLinecap="round"
                          />
                          <path
                            d="M 56 49 Q 60.5 44.5 65 49"
                            fill="none"
                            stroke="var(--mascot-eye)"
                            strokeWidth="2.6"
                            strokeLinecap="round"
                          />
                          <ellipse cx="50" cy="55.5" rx="3.2" ry="4" fill="var(--mascot-mouth)" />
                        </>
                      ) : isExcited ? (
                        <>
                          <circle cx="39" cy="47.5" r="4.5" fill="var(--mascot-eye)" />
                          <circle cx="61" cy="47.5" r="4.5" fill="var(--mascot-eye)" />
                          <circle cx="40.4" cy="46" r="1.5" fill="var(--mascot-spark)" />
                          <circle cx="62.4" cy="46" r="1.5" fill="var(--mascot-spark)" />
                          <path d="M 43.5 52.5 Q 50 62 56.5 52.5 Z" fill="var(--mascot-mouth)" />
                        </>
                      ) : isSurprised ? (
                        <>
                          <circle cx="39" cy="47" r="4.6" fill="var(--mascot-eye)" />
                          <circle cx="61" cy="47" r="4.6" fill="var(--mascot-eye)" />
                          <circle cx="39" cy="47" r="1.8" fill="var(--mascot-visor-lo)" />
                          <circle cx="61" cy="47" r="1.8" fill="var(--mascot-visor-lo)" />
                          <ellipse cx="50" cy="56" rx="3.4" ry="4.2" fill="var(--mascot-mouth)" />
                        </>
                      ) : isHighCpu ? (
                        <>
                          <circle cx="39" cy="48" r="4.2" fill="var(--mascot-eye)" />
                          <circle cx="61" cy="48" r="4.2" fill="var(--mascot-eye)" />
                          <circle cx="39" cy="48" r="1.8" fill="var(--danger)" />
                          <circle cx="61" cy="48" r="1.8" fill="var(--danger)" />
                          <ellipse cx="50" cy="56.5" rx="3.8" ry="3" fill="var(--danger)" />
                        </>
                      ) : isHighRam ? (
                        <>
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
                      ) : isLowBattery ? (
                        <>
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
                      ) : isConcerned ? (
                        <>
                          <path
                            d="M 35.5 44.5 L 42.5 46.5 M 64.5 44.5 L 57.5 46.5"
                            stroke="var(--mascot-eye)"
                            strokeWidth="2"
                            strokeLinecap="round"
                          />
                          <ellipse cx="39.5" cy="49" rx="3.2" ry="4" fill="var(--mascot-eye)" />
                          <ellipse cx="60.5" cy="49" rx="3.2" ry="4" fill="var(--mascot-eye)" />
                          <path
                            d="M 46.5 56.5 Q 50 54 53.5 56.5"
                            fill="none"
                            stroke="var(--mascot-eye)"
                            strokeWidth="2.1"
                            strokeLinecap="round"
                          />
                        </>
                      ) : isShy ? (
                        <>
                          <ellipse cx="38" cy="49.5" rx="2.7" ry="3.6" fill="var(--mascot-eye)" />
                          <ellipse cx="59" cy="49.5" rx="2.7" ry="3.6" fill="var(--mascot-eye)" />
                          <path
                            d="M 46 55.5 Q 48.5 57 50 55.5 T 54 55.5"
                            fill="none"
                            stroke="var(--mascot-mouth)"
                            strokeWidth="2"
                            strokeLinecap="round"
                          />
                        </>
                      ) : isPlayful ? (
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
                          <path d="M 44.5 52.5 Q 50 61 55.5 52.5 Z" fill="var(--mascot-mouth)" />
                        </>
                      ) : isCurious ? (
                        <>
                          <ellipse cx="39" cy="48" rx="3.8" ry="5" fill="var(--mascot-eye)" />
                          <ellipse cx="61" cy="48" rx="3.8" ry="5" fill="var(--mascot-eye)" />
                          <circle cx="50" cy="55.5" r="2" fill="var(--mascot-mouth)" />
                        </>
                      ) : isThinking ? (
                        <>
                          <path
                            d="M 35.5 48.5 H 43.5"
                            stroke="var(--mascot-eye)"
                            strokeWidth="2.6"
                            strokeLinecap="round"
                          />
                          <path
                            d="M 57.5 46.5 H 64.5"
                            stroke="var(--mascot-eye)"
                            strokeWidth="2.6"
                            strokeLinecap="round"
                          />
                          <path
                            d="M 46.5 56 L 53.5 56"
                            stroke="var(--mascot-eye)"
                            strokeWidth="2.1"
                            strokeLinecap="round"
                          />
                        </>
                      ) : isFocused ? (
                        <>
                          <rect x="34.5" y="46" width="9" height="4.2" rx="2.1" fill="var(--mascot-eye)" />
                          <rect x="56.5" y="46" width="9" height="4.2" rx="2.1" fill="var(--mascot-eye)" />
                          <path
                            d="M 46 55.5 H 54"
                            stroke="var(--mascot-eye)"
                            strokeWidth="2"
                            strokeLinecap="round"
                          />
                        </>
                      ) : isHappy ? (
                        <>
                          <path
                            d="M 35 49.5 Q 39 43.5 43 49.5"
                            fill="none"
                            stroke="var(--mascot-eye)"
                            strokeWidth="2.7"
                            strokeLinecap="round"
                          />
                          <path
                            d="M 57 49.5 Q 61 43.5 65 49.5"
                            fill="none"
                            stroke="var(--mascot-eye)"
                            strokeWidth="2.7"
                            strokeLinecap="round"
                          />
                          <path d="M 44.5 53 Q 50 59 55.5 53 Z" fill="var(--mascot-mouth)" />
                        </>
                      ) : isRelaxed || isRainy ? (
                        <>
                          <path
                            d="M 35.5 48.5 Q 39.5 44.5 43.5 48.5"
                            fill="none"
                            stroke="var(--mascot-eye)"
                            strokeWidth="2.5"
                            strokeLinecap="round"
                          />
                          <path
                            d="M 56.5 48.5 Q 60.5 44.5 64.5 48.5"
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
                      ) : isJump ? (
                        <>
                          <ellipse cx="39" cy="47.5" rx="3.8" ry="4.6" fill="var(--mascot-eye)" />
                          <ellipse cx="61" cy="47.5" rx="3.8" ry="4.6" fill="var(--mascot-eye)" />
                          <path d="M 45 54 Q 50 60 55 54 Z" fill="var(--mascot-mouth)" />
                        </>
                      ) : (
                        <>
                          <ellipse cx="39.5" cy="47.8" rx="3.3" ry="4.4" fill="var(--mascot-eye)" />
                          <ellipse cx="60.5" cy="47.8" rx="3.3" ry="4.4" fill="var(--mascot-eye)" />
                          <path
                            d="M 45.5 54.5 Q 50 58 54.5 54.5"
                            fill="none"
                            stroke="var(--mascot-mouth)"
                            strokeWidth="2.3"
                            strokeLinecap="round"
                          />
                        </>
                      )}
                    </g>
                  </g>
                </g>

                {prop === "umbrella" ? (
                  <g className="pet-prop pet-prop-umbrella">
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
                    <circle cx="13" cy="21" r="2" fill="var(--mascot-raindrop)" />
                    <circle cx="8" cy="32" r="1.6" fill="var(--mascot-raindrop)" />
                  </g>
                ) : null}

                {prop === "sweat" ? (
                  <path
                    className="pet-prop pet-prop-sweat"
                    d="M 80 26 C 80 26 85 33 85 36.5 A 5 5 0 1 1 75 36.5 C 75 33 80 26 80 26 Z"
                    fill="var(--mascot-raindrop)"
                    stroke="var(--mascot-outline)"
                    strokeWidth="1.6"
                  />
                ) : null}

                {prop === "battery" ? (
                  <g className="pet-prop pet-prop-battery">
                    <rect
                      x="68"
                      y="12"
                      width="22"
                      height="12"
                      rx="2.6"
                      fill="var(--mascot-visor-mid)"
                      stroke="var(--danger)"
                      strokeWidth="1.8"
                    />
                    <rect x="90" y="15.5" width="2.5" height="5" rx="1" fill="var(--danger)" />
                    <rect x="70.5" y="14.5" width="4.5" height="7" rx="1" fill="var(--danger)" />
                  </g>
                ) : null}

                {prop === "prayer" ? (
                  <g className="pet-prop pet-prop-prayer">
                    <path
                      d="M 42 79 C 42 71 46 65 50 60 C 54 65 58 71 58 79 C 55 83 45 83 42 79 Z"
                      fill={`url(#${limbGradId})`}
                      stroke="var(--mascot-outline)"
                      strokeWidth="2.2"
                      strokeLinejoin="round"
                    />
                    <line
                      x1="50"
                      y1="63"
                      x2="50"
                      y2="80"
                      stroke="var(--mascot-outline)"
                      strokeWidth="1.6"
                      strokeLinecap="round"
                      opacity="0.7"
                    />
                  </g>
                ) : null}

                {prop === "heart" ? (
                  <g className="pet-prop pet-prop-heart">
                    {Array.from({ length: heartCount }, (_, index) => (
                      <path
                        key={index}
                        className="pet-heart"
                        style={{ animationDelay: `${index * 180}ms` }}
                        transform={`translate(${index * 10 - 4} ${index * -6})`}
                        d="M 74 40 C 74 40 64 34 64 27.5 C 64 23.8 66.8 21.5 70 21.5 C 72.3 21.5 73.6 22.8 74 24.5 C 74.4 22.8 75.7 21.5 78 21.5 C 81.2 21.5 84 23.8 84 27.5 C 84 34 74 40 74 40 Z"
                        fill="var(--mascot-heart)"
                        stroke="var(--mascot-outline)"
                        strokeWidth="1.7"
                      />
                    ))}
                  </g>
                ) : null}

                {prop === "sparks" ? (
                  <g className="pet-prop pet-prop-sparks">
                    <line x1="7" y1="26" x2="14" y2="30" />
                    <line x1="5" y1="36" x2="12.5" y2="36.5" />
                    <line x1="86" y1="26" x2="93" y2="22" />
                    <line x1="88" y1="34" x2="95" y2="35" />
                  </g>
                ) : null}

                {prop === "zzz" ? (
                  <g className="pet-prop pet-prop-zzz">
                    <text x="74" y="27" fontSize="11" fontWeight="800" fill="var(--mascot-zzz)">
                      Z
                    </text>
                    <text x="83" y="19" fontSize="14" fontWeight="800" fill="var(--mascot-zzz)">
                      z
                    </text>
                  </g>
                ) : null}

                {prop === "question" ? (
                  <text
                    className="pet-prop pet-prop-symbol"
                    x="79"
                    y="27"
                    fontSize="17"
                    fontWeight="800"
                    fill="var(--warn)"
                  >
                    ?
                  </text>
                ) : null}

                {prop === "exclamation" ? (
                  <text
                    className="pet-prop pet-prop-symbol"
                    x="79"
                    y="28"
                    fontSize="19"
                    fontWeight="800"
                    fill="var(--danger)"
                  >
                    !
                  </text>
                ) : null}
              </svg>
            </div>
          </div>
        </div>
      </div>
    </div>
  );
});
