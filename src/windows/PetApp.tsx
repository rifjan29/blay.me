import {
  useEffect,
  useRef,
  useState,
  type PointerEvent as ReactPointerEvent,
} from "react";
import {
  DesktopPetMascot,
  type PetMascotHandle,
  type PetPeekVisual,
} from "../components/ui/DesktopPetMascot";
import {
  PetBehaviorEngine,
  isQuietHours,
  localMinuteOfDay,
  type PetAction,
  type PetEnvironment,
  type PetReactionRequest,
  type PeekEdge,
  type PeekStyle,
} from "../features/pet/engine";
import {
  clampPetRect,
  createWalkState,
  defaultPetPosition,
  favoritePetPosition,
  monitorForRect,
  moveToward,
  normalizeCursorLook,
  peekTarget,
  primaryMonitor,
  reverseWalkState,
  stepHorizontalWalk,
  type HorizontalWalkState,
  type PetRect,
} from "../features/pet/motion";
import {
  SmartReactionTracker,
  extractTelemetrySample,
} from "../features/pet/reactions";
import {
  fetchCompanionState,
  petGetState,
  petMove,
  petSetPointerCapture,
  petSetResting,
  windowCommand,
} from "../lib/ipc/commands";
import {
  listenCompanionAlert,
  listenCompanionUpdate,
  listenPetCursor,
  listenSettingsChanged,
  listenTelemetryUpdate,
  listenWellbeingUpdate,
  listenWindowState,
} from "../lib/ipc/events";
import type {
  CompanionStateDto,
  MonitorDto,
  PetCursorEvent,
  PetGeometryDto,
  PetMoveResultDto,
  SettingsDto,
  WellbeingStateDto,
} from "../lib/ipc/types";

interface PetAppProps {
  settings: SettingsDto;
  initialWellbeing: WellbeingStateDto;
  monitors?: MonitorDto[];
  initialCompanion?: CompanionStateDto | null;
}

interface PetGeometryState {
  x: number;
  y: number;
  width: number;
  height: number;
  scaleFactor: number;
  monitorName: string | null;
  monitors: MonitorDto[];
  positioningSupported: boolean;
  cursorTrackingSupported: boolean;
}

interface MotionRuntime {
  actionKey: string;
  kind: PetAction["motion"]["kind"];
  walk: HorizontalWalkState | null;
  targetX: number;
  targetY: number;
  direction: -1 | 1;
}

interface PendingMove {
  x: number;
  y: number;
  allowPartial: boolean;
}

interface GestureState {
  pointerId: number;
  startClientX: number;
  startClientY: number;
  startScreenX: number;
  startScreenY: number;
  useScreen: boolean;
  startWindowX: number;
  startWindowY: number;
  moved: boolean;
  petting: boolean;
}

interface PetControllerApi {
  pointerDown: (event: ReactPointerEvent<HTMLDivElement>) => void;
  pointerMove: (event: ReactPointerEvent<HTMLDivElement>) => void;
  pointerUp: (event: ReactPointerEvent<HTMLDivElement>) => void;
  pointerCancel: (event: ReactPointerEvent<HTMLDivElement>) => void;
}

const TICK_MS = 300;
const HOLD_TO_PET_MS = 450;
const DRAG_THRESHOLD_CSS = 4;
const DOUBLE_TAP_MS = 320;
const DOUBLE_TAP_DISTANCE_CSS = 26;
const PEEK_EXIT_MS = 220;
const PEEK_VISIBLE_FRACTION = 0.58;
const MIN_VISIBLE_LOGICAL = 18;
const VISIT_ENTER_MS = 1100;
const VISIT_ENTER_RUNWAY_MS = 1650;
const VISIT_PRESENT_MS = 6400;
const VISIT_PRESENT_RUNWAY_MS = 4800;
const VISIT_EXIT_MS = 1100;
const VISIT_EXIT_RUNWAY_MS = 1650;
const VISIT_REST_DEFAULT_MS = 75_000;
const VISIT_REST_RELAX_MS = 35_000;
const FALLBACK_MONITORS: MonitorDto[] = [
  {
    name: "primary",
    x: 0,
    y: 0,
    width: 1280,
    height: 720,
    scaleFactor: 1,
    isPrimary: true,
  },
];

function prefersReducedMotion(): boolean {
  if (typeof window === "undefined" || typeof window.matchMedia !== "function") {
    return false;
  }
  return window.matchMedia("(prefers-reduced-motion: reduce)").matches;
}

function documentIsVisible(): boolean {
  if (typeof document === "undefined") return true;
  return document.visibilityState !== "hidden";
}

function buildFallbackGeometry(monitors?: MonitorDto[]): PetGeometryState {
  const list = monitors && monitors.length > 0 ? monitors : FALLBACK_MONITORS;
  const monitor = primaryMonitor(list) ?? FALLBACK_MONITORS[0]!;
  const scale = Math.max(0.25, monitor.scaleFactor || 1);
  const size = Math.round(128 * scale);
  const pos = defaultPetPosition(list, size, size, scale);
  return {
    x: pos.x,
    y: pos.y,
    width: size,
    height: size,
    scaleFactor: scale,
    monitorName: monitor.name,
    monitors: list,
    positioningSupported: true,
    cursorTrackingSupported: false,
  };
}

function motionActionKey(action: PetAction): string {
  return `${action.behaviorId}:${action.startedAt}`;
}

function isContinuousMotion(action: PetAction): boolean {
  switch (action.motion.kind) {
    case "roam":
    case "run":
    case "favorite":
    case "approach":
    case "runaway":
    case "dodge":
      return true;
    default:
      return false;
  }
}

function clampNumber(value: number, min: number, max: number): number {
  return Math.max(min, Math.min(max, value));
}

/**
 * Transparent desktop pet window. Owns the behaviour state machine, native
 * window positioning (through validated Rust IPC), pointer gestures, and smart
 * reactions. Timers only run while the pet is actually visible, and the rAF
 * motion loop only runs while an action is actively moving the window.
 */
export function PetApp({
  settings,
  initialWellbeing,
  monitors,
  initialCompanion = null,
}: PetAppProps) {
  const [engine] = useState(() => new PetBehaviorEngine(Date.now()));
  const [tracker] = useState(() => new SmartReactionTracker());
  const [action, setAction] = useState<PetAction>(() => engine.current);
  const [facing, setFacing] = useState<"left" | "right">("right");
  const [petting, setPetting] = useState(false);
  const [dragging, setDragging] = useState(false);
  const [affection, setAffection] = useState(0);
  const [peekVisual, setPeekVisual] = useState<PetPeekVisual | null>(null);
  const [reducedMotion, setReducedMotion] = useState(prefersReducedMotion);
  const [desktopEnabled, setDesktopEnabled] = useState(
    settings.desktopPet.enabled,
  );
  const [windowVisible, setWindowVisible] = useState(true);
  const [documentVisible, setDocumentVisible] = useState(documentIsVisible);
  const [visitPhase, setVisitPhase] = useState<
    "enter" | "present" | "exit" | "resting"
  >(() => (prefersReducedMotion() ? "present" : "enter"));
  const [visitDir, setVisitDir] = useState<"ltr" | "rtl">("ltr");
  const [runwayMode, setRunwayMode] = useState(false);

  const mascotRef = useRef<PetMascotHandle | null>(null);
  const actionRef = useRef<PetAction>(action);
  const apiRef = useRef<PetControllerApi | null>(null);
  const initialRef = useRef({
    settings,
    initialWellbeing,
    monitors,
    initialCompanion,
  });

  const visualActive = desktopEnabled && windowVisible && documentVisible;

  useEffect(() => {
    let disposed = false;
    const unlisteners: Array<() => void> = [];
    const track = (promise: Promise<() => void>) => {
      promise
        .then((stop) => {
          if (disposed) stop();
          else unlisteners.push(stop);
        })
        .catch(() => {
          /* Browser preview mode has no event bridge. */
        });
    };

    const initial = initialRef.current;
    let currentSettings = initial.settings;
    let currentWellbeing = initial.initialWellbeing;
    let companion: CompanionStateDto | null = initial.initialCompanion;
    let companionPrimed = false;
    let focusMode =
      companion?.config.activityMode === "fokus" ||
      currentWellbeing.focus.active;
    let relaxActive = currentWellbeing.relax.active;
    let dndActive = Boolean(currentWellbeing.dndActive);
    let reduced = prefersReducedMotion();
    let docVisible = documentIsVisible();
    let winVisible = initial.settings.desktopPet.enabled;
    const geometry = buildFallbackGeometry(initial.monitors);
    let geometryReady = false;

    let facingLocal: "left" | "right" = "right";
    let tickTimer: number | null = null;
    let rafId: number | null = null;
    let lastFrame = 0;
    let motion: MotionRuntime | null = null;
    let pendingMove: PendingMove | null = null;
    let moveInFlight = false;
    let lastSentX: number | null = null;
    let lastSentY: number | null = null;
    let lastSentPartial = false;
    let geometrySyncInFlight = false;

    let peekRuntime: { restoreX: number; restoreY: number } | null = null;
    let peekPhase: "enter" | "exit" | null = null;
    let peekExitTimer: number | null = null;

    let visitPhaseLocal: "enter" | "present" | "exit" | "resting" = reduced
      ? "present"
      : "enter";
    let visitDirLocal: "ltr" | "rtl" = "ltr";
    let visitTimer: number | null = null;
    let pendingWakeReaction: PetReactionRequest | null = null;

    let gesture: GestureState | null = null;
    let holdTimer: number | null = null;
    let pettingLocal = false;
    let draggingLocal = false;
    let lastTap: { time: number; x: number; y: number } | null = null;

    let cursorX: number | null = null;
    let cursorY: number | null = null;
    let cursorLastX: number | null = null;
    let cursorLastY: number | null = null;
    let cursorLastAt = 0;
    let lastLookX = 0;
    let lastLookY = 0;

    const raf =
      typeof window !== "undefined" &&
      typeof window.requestAnimationFrame === "function"
        ? window.requestAnimationFrame.bind(window)
        : (callback: FrameRequestCallback) =>
            window.setTimeout(() => callback(Date.now()), 16);
    const cancelRaf =
      typeof window !== "undefined" &&
      typeof window.cancelAnimationFrame === "function"
        ? window.cancelAnimationFrame.bind(window)
        : (id: number) => window.clearTimeout(id);

    const isActive = () =>
      !disposed &&
      currentSettings.desktopPet.enabled &&
      winVisible &&
      docVisible;

    const minVisiblePx = () =>
      Math.max(
        2,
        Math.round(MIN_VISIBLE_LOGICAL * Math.max(0.25, geometry.scaleFactor)),
      );

    const monitorAndBounds = () => {
      const monitor =
        monitorForRect(
          geometry.monitors,
          geometry.x,
          geometry.y,
          geometry.width,
          geometry.height,
        ) ?? primaryMonitor(geometry.monitors);
      if (!monitor) {
        return {
          monitor: null,
          bounds: { minX: geometry.x, maxX: geometry.x },
        };
      }
      return {
        monitor,
        bounds: {
          minX: monitor.x,
          maxX: Math.max(monitor.x, monitor.x + monitor.width - geometry.width),
        },
      };
    };

    // ---------------------------------------------------------------------
    // Cursor look / eye tracking
    // ---------------------------------------------------------------------

    const applyLookToMascot = (lookX: number, lookY: number) => {
      lastLookX = clampNumber(lookX, -1, 1);
      lastLookY = clampNumber(lookY, -1, 1);
      const sign = facingLocal === "left" ? -1 : 1;
      mascotRef.current?.setLook(lastLookX * sign, lastLookY);
    };

    const cursorInfo = () => {
      if (
        cursorX === null ||
        cursorY === null ||
        !currentSettings.desktopPet.cursorInteraction
      ) {
        return {
          lookX: 0,
          lookY: 0,
          over: false,
          near: false,
          inside: false,
        };
      }
      const centerX = geometry.x + geometry.width / 2;
      const centerY = geometry.y + geometry.height / 2;
      const look = normalizeCursorLook(
        cursorX,
        cursorY,
        centerX,
        centerY,
        geometry.width * 0.85,
        geometry.height * 0.85,
      );
      const relX = cursorX - geometry.x;
      const relY = cursorY - geometry.y;
      const inside =
        relX >= 0 &&
        relY >= 0 &&
        relX < geometry.width &&
        relY < geometry.height;
      // Mirrors the Rust hitbox (central ~78% of the transparent window).
      const insetX = (geometry.width * 11) / 100;
      const insetY = (geometry.height * 8) / 100;
      const over =
        inside &&
        relX >= insetX &&
        relY >= insetY &&
        relX < geometry.width - insetX &&
        relY < geometry.height - insetY;
      const dx = cursorX - centerX;
      const dy = cursorY - centerY;
      const near =
        inside ||
        (Math.abs(dx) <= geometry.width * 2.2 &&
          Math.abs(dy) <= geometry.height * 2.2);
      return { lookX: look.lookX, lookY: look.lookY, over, near, inside };
    };

    const refreshLook = () => {
      if (!isActive() || !currentSettings.desktopPet.cursorInteraction) return;
      const info = cursorInfo();
      applyLookToMascot(info.lookX, info.lookY);
    };

    // ---------------------------------------------------------------------
    // Environment + action transitions
    // ---------------------------------------------------------------------

    const buildEnv = (now: number): PetEnvironment => {
      const info = cursorInfo();
      return {
        settings: currentSettings.desktopPet,
        focusMode,
        relaxActive,
        reducedMotion: reduced,
        dndActive,
        minuteOfDay: localMinuteOfDay(new Date(now)),
        visible: isActive(),
        cursorOver: info.over,
        cursorNear: info.near,
      };
    };

    const updateFacing = (next: "left" | "right") => {
      if (facingLocal === next) return;
      facingLocal = next;
      setFacing(next);
      applyLookToMascot(lastLookX, lastLookY);
    };

    const stopMotionLoop = () => {
      if (rafId !== null) {
        cancelRaf(rafId);
        rafId = null;
      }
      lastFrame = 0;
    };

    const prepareMotion = (current: PetAction) => {
      const key = motionActionKey(current);
      if (motion && motion.actionKey === key) return;
      if (!isContinuousMotion(current)) {
        motion = null;
        return;
      }
      const { monitor, bounds } = monitorAndBounds();
      if (!monitor) {
        motion = null;
        return;
      }
      const scale = Math.max(0.25, geometry.scaleFactor || 1);
      const roamingSpeed = clampNumber(
        currentSettings.desktopPet.roamingSpeed || 1,
        0.25,
        4,
      );
      const kind = current.motion.kind;
      if (kind === "roam" || kind === "run") {
        let direction: -1 | 1 = Math.random() < 0.5 ? -1 : 1;
        if (geometry.x <= bounds.minX + 1) direction = 1;
        else if (geometry.x >= bounds.maxX - 1) direction = -1;
        else if (roamingSpeed >= 0) {
          // Direction is randomized above so roaming does not feel scripted.
        }
        const segment =
          (kind === "run" ? 190 : 115) *
          scale *
          (0.75 + Math.random() * 0.5);
        const walk = createWalkState(
          geometry.x,
          bounds,
          direction,
          Math.max(24, segment),
        );
        motion = {
          actionKey: key,
          kind,
          walk,
          targetX: geometry.x,
          targetY: geometry.y,
          direction: walk.direction,
        };
        return;
      }
      if (kind === "favorite") {
        const target = favoritePetPosition(
          geometry.monitors,
          geometry.width,
          geometry.height,
          scale,
        );
        const clamped = clampPetRect(
          target.x,
          target.y,
          geometry.width,
          geometry.height,
          geometry.monitors,
          false,
          minVisiblePx(),
          scale,
        );
        motion = {
          actionKey: key,
          kind,
          walk: null,
          targetX: clamped.x,
          targetY: clamped.y,
          direction: clamped.x >= geometry.x ? 1 : -1,
        };
        return;
      }
      if (kind === "approach") {
        const targetX =
          cursorX !== null
            ? clampNumber(
                cursorX - geometry.width / 2,
                bounds.minX,
                bounds.maxX,
              )
            : geometry.x;
        motion = {
          actionKey: key,
          kind,
          walk: null,
          targetX,
          targetY: geometry.y,
          direction: targetX >= geometry.x ? 1 : -1,
        };
        return;
      }
      // runaway / dodge: move away from the cursor (or to open space).
      let direction: -1 | 1 = facingLocal === "right" ? 1 : -1;
      if (cursorX !== null) {
        const dx = geometry.x + geometry.width / 2 - cursorX;
        direction = dx >= 0 ? 1 : -1;
      }
      const distance = (kind === "dodge" ? 170 : 230) * scale;
      let targetX = clampNumber(
        geometry.x + direction * distance,
        bounds.minX,
        bounds.maxX,
      );
      if (Math.abs(targetX - geometry.x) < 8) {
        direction = direction === 1 ? -1 : 1;
        targetX = clampNumber(
          geometry.x + direction * distance,
          bounds.minX,
          bounds.maxX,
        );
      }
      motion = {
        actionKey: key,
        kind,
        walk: null,
        targetX,
        targetY: geometry.y,
        direction,
      };
    };

    // ---------------------------------------------------------------------
    // Native window move queue (serialized + coalesced)
    // ---------------------------------------------------------------------

    const flushMove = () => {
      if (moveInFlight || !pendingMove) return;
      const next = pendingMove;
      pendingMove = null;
      lastSentX = next.x;
      lastSentY = next.y;
      lastSentPartial = next.allowPartial;
      moveInFlight = true;
      let request: Promise<PetMoveResultDto>;
      try {
        request = petMove(next.x, next.y, next.allowPartial);
      } catch {
        moveInFlight = false;
        return;
      }
      Promise.resolve(request)
        .then((result) => {
          if (disposed || !result || typeof result !== "object") return;
          const changedSize =
            result.width !== geometry.width ||
            result.height !== geometry.height ||
            result.scaleFactor !== geometry.scaleFactor;
          geometry.width = result.width || geometry.width;
          geometry.height = result.height || geometry.height;
          geometry.scaleFactor = result.scaleFactor || geometry.scaleFactor;
          geometry.monitorName = result.monitorName;
          if (changedSize) {
            const clamped = clampPetRect(
              geometry.x,
              geometry.y,
              geometry.width,
              geometry.height,
              geometry.monitors,
              false,
              minVisiblePx(),
              geometry.scaleFactor,
            );
            geometry.x = clamped.x;
            geometry.y = clamped.y;
          }
          const shouldAdopt =
            (next.allowPartial && !gesture) ||
            ((result.clampedX || result.clampedY) && !gesture);
          if (shouldAdopt) {
            geometry.x = result.x;
            geometry.y = result.y;
            if (
              motion?.walk &&
              result.clampedX &&
              !next.allowPartial &&
              !gesture
            ) {
              const { bounds } = monitorAndBounds();
              motion.walk = reverseWalkState(motion.walk, result.x, bounds);
              motion.direction = motion.walk.direction;
            }
          }
          refreshLook();
        })
        .catch(() => {
          /* Hidden pet / browser preview: next tick retries as needed. */
        })
        .finally(() => {
          moveInFlight = false;
          if (!disposed && pendingMove) flushMove();
        });
    };

    const queueMove = (x: number, y: number, allowPartial = false) => {
      if (!geometry.positioningSupported) return;
      const roundedX = Math.round(x);
      const roundedY = Math.round(y);
      if (
        !pendingMove &&
        roundedX === lastSentX &&
        roundedY === lastSentY &&
        allowPartial === lastSentPartial
      ) {
        return;
      }
      pendingMove = { x: roundedX, y: roundedY, allowPartial };
      flushMove();
    };

    // ---------------------------------------------------------------------
    // Peek orchestration (partial off-screen placement + CSS emergence)
    // ---------------------------------------------------------------------

    const finishPeekExit = () => {
      const restore = peekRuntime;
      peekRuntime = null;
      peekPhase = null;
      setPeekVisual(null);
      if (!restore) return;
      const clamped = clampPetRect(
        restore.restoreX,
        restore.restoreY,
        geometry.width,
        geometry.height,
        geometry.monitors,
        false,
        minVisiblePx(),
        geometry.scaleFactor,
      );
      geometry.x = clamped.x;
      geometry.y = clamped.y;
      queueMove(clamped.x, clamped.y, false);
      refreshLook();
      ensureMotionLoop();
    };

    const exitPeek = (immediate = false) => {
      if (!peekRuntime) {
        peekPhase = null;
        setPeekVisual(null);
        return;
      }
      if (peekPhase === "exit" && peekExitTimer !== null) return;
      if (peekExitTimer !== null) {
        window.clearTimeout(peekExitTimer);
        peekExitTimer = null;
      }
      if (immediate || reduced || !isActive()) {
        finishPeekExit();
        return;
      }
      peekPhase = "exit";
      setPeekVisual((current) =>
        current ? { ...current, phase: "exit" } : current,
      );
      peekExitTimer = window.setTimeout(() => {
        peekExitTimer = null;
        if (disposed) return;
        finishPeekExit();
      }, PEEK_EXIT_MS);
    };

    const enterPeek = (current: PetAction) => {
      if (!isActive() || gesture) return;
      if (peekExitTimer !== null) {
        window.clearTimeout(peekExitTimer);
        peekExitTimer = null;
      }
      if (!peekRuntime) {
        peekRuntime = { restoreX: geometry.x, restoreY: geometry.y };
      }
      const edge: PeekEdge =
        current.peekEdge ?? current.motion.edge ?? "top";
      const style: PeekStyle =
        current.peekStyle ?? current.motion.peekStyle ?? "eyes";
      peekPhase = "enter";
      setPeekVisual({ edge, style, phase: "enter" });
      const monitor =
        monitorForRect(
          geometry.monitors,
          geometry.x,
          geometry.y,
          geometry.width,
          geometry.height,
        ) ?? primaryMonitor(geometry.monitors);
      if (!monitor) return;
      const visiblePx = Math.max(
        2,
        Math.round(
          Math.min(geometry.width, geometry.height) * PEEK_VISIBLE_FRACTION,
        ),
      );
      const rect: PetRect = {
        x: geometry.x,
        y: geometry.y,
        width: geometry.width,
        height: geometry.height,
      };
      const target = peekTarget(
        edge,
        rect,
        monitor,
        geometry.width,
        geometry.height,
        visiblePx,
      );
      const clamped = clampPetRect(
        target.x,
        target.y,
        geometry.width,
        geometry.height,
        geometry.monitors,
        true,
        minVisiblePx(),
        geometry.scaleFactor,
      );
      geometry.x = clamped.x;
      geometry.y = clamped.y;
      queueMove(clamped.x, clamped.y, true);
      refreshLook();
    };

    // ---------------------------------------------------------------------
    // Motion stepping
    // ---------------------------------------------------------------------

    const stepMotion = (dtMs: number) => {
      const current = actionRef.current;
      if (!motion || !isContinuousMotion(current)) return;
      const dt = Math.max(0, Math.min(0.05, dtMs / 1000));
      if (dt <= 0) return;
      const scale = Math.max(0.25, geometry.scaleFactor || 1);
      const roamingSpeed = clampNumber(
        currentSettings.desktopPet.roamingSpeed || 1,
        0.25,
        4,
      );
      const { bounds } = monitorAndBounds();
      const kind = motion.kind;
      let dx = 0;

      if (kind === "roam" || kind === "run") {
        const isRun = kind === "run";
        const speed = Math.max(8, (isRun ? 130 : 54) * roamingSpeed * scale);
        const accel = Math.max(24, (isRun ? 560 : 300) * roamingSpeed * scale);
        if (!motion.walk) {
          motion.walk = createWalkState(
            geometry.x,
            bounds,
            motion.direction,
            100 * scale,
          );
        }
        let walk = stepHorizontalWalk(motion.walk, dtMs, {
          maxSpeed: speed,
          accel,
          bounds,
          pauseAtTurnMs: isRun ? 140 : 260,
        });
        dx = walk.x - geometry.x;
        const clamped = clampPetRect(
          walk.x,
          geometry.y,
          geometry.width,
          geometry.height,
          geometry.monitors,
          false,
          minVisiblePx(),
          scale,
        );
        if (clamped.clampedX) {
          walk = reverseWalkState(walk, clamped.x, bounds);
          dx = walk.x - geometry.x;
        }
        motion.walk = walk;
        motion.direction = walk.direction;
        geometry.x = clamped.x;
        geometry.y = clamped.y;
        updateFacing(walk.direction >= 0 ? "right" : "left");
      } else if (kind === "favorite") {
        const speed = 68 * roamingSpeed * scale;
        const next = moveToward(
          geometry.x,
          geometry.y,
          motion.targetX,
          motion.targetY,
          speed * dt,
        );
        dx = next.x - geometry.x;
        const clamped = clampPetRect(
          next.x,
          next.y,
          geometry.width,
          geometry.height,
          geometry.monitors,
          false,
          minVisiblePx(),
          scale,
        );
        geometry.x = clamped.x;
        geometry.y = clamped.y;
        if (Math.abs(dx) > 0.2) updateFacing(dx > 0 ? "right" : "left");
      } else if (kind === "approach") {
        const targetX =
          cursorX !== null
            ? clampNumber(
                cursorX - geometry.width / 2,
                bounds.minX,
                bounds.maxX,
              )
            : motion.targetX;
        motion.targetX = targetX;
        const speed = 78 * roamingSpeed * scale;
        const next = moveToward(
          geometry.x,
          geometry.y,
          targetX,
          geometry.y,
          speed * dt,
        );
        dx = next.x - geometry.x;
        const clamped = clampPetRect(
          next.x,
          next.y,
          geometry.width,
          geometry.height,
          geometry.monitors,
          false,
          minVisiblePx(),
          scale,
        );
        geometry.x = clamped.x;
        geometry.y = clamped.y;
        if (Math.abs(dx) > 0.2) updateFacing(dx > 0 ? "right" : "left");
      } else {
        const isDodge = kind === "dodge";
        const speed =
          (isDodge
            ? 150 *
              (0.7 +
                0.6 *
                  clampNumber(
                    currentSettings.desktopPet.interactionIntensity,
                    0,
                    1,
                  ))
            : 112 * roamingSpeed) * scale;
        const next = moveToward(
          geometry.x,
          geometry.y,
          motion.targetX,
          geometry.y,
          speed * dt,
        );
        dx = next.x - geometry.x;
        const clamped = clampPetRect(
          next.x,
          next.y,
          geometry.width,
          geometry.height,
          geometry.monitors,
          false,
          minVisiblePx(),
          scale,
        );
        geometry.x = clamped.x;
        geometry.y = clamped.y;
        updateFacing(motion.direction >= 0 ? "right" : "left");
      }

      queueMove(geometry.x, geometry.y, false);
      refreshLook();
    };

    const motionFrame = (timestamp: number) => {
      rafId = null;
      if (disposed) return;
      const current = actionRef.current;
      if (
        !isActive() ||
        reduced ||
        gesture ||
        peekPhase !== null ||
        !isContinuousMotion(current)
      ) {
        return;
      }
      if (lastFrame === 0) lastFrame = timestamp;
      const dtMs = Math.max(0, Math.min(50, timestamp - lastFrame));
      lastFrame = timestamp;
      prepareMotion(current);
      if (dtMs > 0) stepMotion(dtMs);
      if (
        isActive() &&
        !reduced &&
        !gesture &&
        peekPhase === null &&
        isContinuousMotion(actionRef.current)
      ) {
        rafId = raf(motionFrame);
      }
    };

    function ensureMotionLoop() {
      if (disposed || rafId !== null) return;
      const current = actionRef.current;
      if (
        !isActive() ||
        reduced ||
        gesture ||
        peekPhase !== null ||
        !isContinuousMotion(current)
      ) {
        return;
      }
      prepareMotion(current);
      lastFrame = 0;
      rafId = raf(motionFrame);
    }

    // ---------------------------------------------------------------------
    // Engine tick + action synchronization
    // ---------------------------------------------------------------------

    function syncAction(next: PetAction) {
      if (next === actionRef.current) return;
      const previous = actionRef.current;
      actionRef.current = next;
      setAction(next);
      const changed =
        previous.startedAt !== next.startedAt ||
        previous.behaviorId !== next.behaviorId;
      const previousPeek = previous.activity === "peek";
      const nextPeek = next.activity === "peek";
      if (nextPeek) {
        if (
          !previousPeek ||
          changed ||
          previous.peekEdge !== next.peekEdge ||
          previous.peekStyle !== next.peekStyle
        ) {
          enterPeek(next);
        }
      } else if (previousPeek) {
        exitPeek();
      }
      if (changed) {
        stopMotionLoop();
        motion = null;
      }
      if (isContinuousMotion(next)) ensureMotionLoop();
    }

    function tick() {
      if (disposed) return;
      if (!isActive() || !geometryReady) return;
      if (gesture) return;
      const now = Date.now();
      const next = engine.tick(now, buildEnv(now));
      syncAction(next);
      if (isContinuousMotion(actionRef.current)) ensureMotionLoop();
      else if (rafId === null) stopMotionLoop();
    }

    const applyReaction = (reaction: PetReactionRequest, now: number) => {
      if (!isActive()) return;
      const next = engine.triggerReaction(now, buildEnv(now), reaction);
      if (next) syncAction(next);
    };

    // ---------------------------------------------------------------------
    // Geometry sync (bootstrap, monitor changes, reset from Settings)
    // ---------------------------------------------------------------------

    // ---------------------------------------------------------------------
    // Cameo visit lifecycle (walk in -> greet/react -> walk out -> hide)
    // ---------------------------------------------------------------------

    const clearVisitTimer = () => {
      if (visitTimer !== null) {
        window.clearTimeout(visitTimer);
        visitTimer = null;
      }
    };

    const computeRestDurationMs = (): number | null => {
      const quiet = isQuietHours(
        currentSettings.desktopPet,
        localMinuteOfDay(new Date(Date.now())),
      );
      if (focusMode || dndActive || quiet) {
        // Stay hidden quietly during Focus, DND, or Quiet Hours until an
        // important alert wakes the pet or Focus/DND ends.
        return null;
      }
      const base = relaxActive ? VISIT_REST_RELAX_MS : VISIT_REST_DEFAULT_MS;
      const speed = clampNumber(
        currentSettings.desktopPet.roamingSpeed || 1,
        0.5,
        2.5,
      );
      return Math.round(base / speed);
    };

    function enterResting() {
      clearVisitTimer();
      visitPhaseLocal = "resting";
      setVisitPhase("resting");
      stopMotionLoop();
      if (tickTimer !== null) {
        window.clearInterval(tickTimer);
        tickTimer = null;
      }
      const restMs = computeRestDurationMs();
      void Promise.resolve(petSetResting(true, restMs)).catch(() => {});
    }

    function startExitWalk() {
      if (
        disposed ||
        !isActive() ||
        visitPhaseLocal === "exit" ||
        visitPhaseLocal === "resting"
      ) {
        return;
      }
      if (gesture !== null) {
        clearVisitTimer();
        visitTimer = window.setTimeout(startExitWalk, 1500);
        return;
      }
      clearVisitTimer();
      if (peekRuntime || peekPhase !== null) exitPeek(true);
      stopMotionLoop();
      if (reduced) {
        enterResting();
        return;
      }
      visitPhaseLocal = "exit";
      setVisitPhase("exit");
      updateFacing(visitDirLocal === "ltr" ? "right" : "left");
      const exitMs = geometry.positioningSupported
        ? VISIT_EXIT_MS
        : VISIT_EXIT_RUNWAY_MS;
      visitTimer = window.setTimeout(() => {
        visitTimer = null;
        if (!disposed) enterResting();
      }, exitMs);
    }

    function enterPresentPhase() {
      clearVisitTimer();
      visitPhaseLocal = "present";
      setVisitPhase("present");
      const now = Date.now();
      if (pendingWakeReaction) {
        const queued = pendingWakeReaction;
        pendingWakeReaction = null;
        applyReaction(queued, now);
      } else if (
        !gesture &&
        !focusMode &&
        !reduced &&
        actionRef.current.state === "IDLE"
      ) {
        const greeting = engine.triggerReaction(now, buildEnv(now), {
          key: "visit_wave",
          state: "HAPPY",
          activity: "wave",
          expression: "happy",
          prop: "heart",
          durationMs: 2400,
          priority: 50,
          important: false,
        });
        if (greeting) syncAction(greeting);
      }
      const presentMs = geometry.positioningSupported
        ? VISIT_PRESENT_MS
        : VISIT_PRESENT_RUNWAY_MS;
      visitTimer = window.setTimeout(() => {
        visitTimer = null;
        startExitWalk();
      }, presentMs);
    }

    function startVisit(flipDirection: boolean) {
      clearVisitTimer();
      if (flipDirection) {
        visitDirLocal = visitDirLocal === "ltr" ? "rtl" : "ltr";
        setVisitDir(visitDirLocal);
      }
      updateFacing(visitDirLocal === "ltr" ? "right" : "left");
      if (reduced) {
        enterPresentPhase();
        return;
      }
      visitPhaseLocal = "enter";
      setVisitPhase("enter");
      const enterMs = geometry.positioningSupported
        ? VISIT_ENTER_MS
        : VISIT_ENTER_RUNWAY_MS;
      visitTimer = window.setTimeout(() => {
        visitTimer = null;
        if (!disposed && isActive()) enterPresentPhase();
      }, enterMs);
    }

    const applyGeometryDto = (
      dto: PetGeometryDto,
      adoptPosition: boolean,
    ) => {
      if (!dto) return;
      if (dto.monitors && dto.monitors.length > 0) {
        geometry.monitors = dto.monitors;
      }
      geometry.width = dto.width || geometry.width;
      geometry.height = dto.height || geometry.height;
      geometry.scaleFactor = dto.scaleFactor || geometry.scaleFactor;
      geometry.monitorName = dto.monitorName;
      geometry.positioningSupported = dto.positioningSupported;
      geometry.cursorTrackingSupported = dto.cursorTrackingSupported;
      setRunwayMode(!dto.positioningSupported);
      if (
        adoptPosition &&
        !gesture &&
        peekRuntime === null &&
        !isContinuousMotion(actionRef.current)
      ) {
        geometry.x = dto.x;
        geometry.y = dto.y;
      }
      refreshLook();
    };

    const syncGeometry = (adoptPosition: boolean) => {
      if (geometrySyncInFlight) return;
      geometrySyncInFlight = true;
      let request: Promise<PetGeometryDto>;
      try {
        request = petGetState();
      } catch {
        geometrySyncInFlight = false;
        return;
      }
      Promise.resolve(request)
        .then((dto) => {
          if (disposed || !dto) return;
          applyGeometryDto(dto, adoptPosition);
        })
        .catch(() => {
          /* Browser preview / hidden pet. */
        })
        .finally(() => {
          geometrySyncInFlight = false;
        });
    };

    // ---------------------------------------------------------------------
    // Activity lifecycle (pause when hidden/disabled, resume on restore)
    // ---------------------------------------------------------------------

    const cancelGesture = () => {
      if (holdTimer !== null) {
        window.clearTimeout(holdTimer);
        holdTimer = null;
      }
      if (gesture) {
        gesture = null;
        void Promise.resolve(petSetPointerCapture(false)).catch(() => {});
      }
      if (draggingLocal) {
        draggingLocal = false;
        setDragging(false);
      }
      if (pettingLocal) {
        pettingLocal = false;
        setPetting(false);
      }
    };

    function updateActivity() {
      if (disposed) return;
      const active = isActive();
      if (!geometryReady || !active) {
        if (tickTimer !== null) {
          window.clearInterval(tickTimer);
          tickTimer = null;
        }
        stopMotionLoop();
        if (!active) {
          clearVisitTimer();
          cancelGesture();
          if (peekRuntime || peekPhase !== null) exitPeek(true);
          mascotRef.current?.resetLook();
        }
        return;
      }
      if (tickTimer === null) {
        tickTimer = window.setInterval(tick, TICK_MS);
        tick();
      }
      ensureMotionLoop();
    }

    // ---------------------------------------------------------------------
    // Pointer gesture API (click / double-click / drag / petting)
    // ---------------------------------------------------------------------

    const readPointerPosition = (
      event: ReactPointerEvent<HTMLDivElement>,
      state: GestureState,
    ) => ({
      x: state.useScreen ? event.screenX : event.clientX,
      y: state.useScreen ? event.screenY : event.clientY,
    });

    const pointerDown = (event: ReactPointerEvent<HTMLDivElement>) => {
      if (!isActive() || disposed) return;
      if (!currentSettings.desktopPet.cursorInteraction) return;
      if (event.button === 2) {
        event.preventDefault?.();
        startExitWalk();
        return;
      }
      if (event.button !== undefined && event.button !== 0) return;
      if (gesture) return;
      const pointerId = event.pointerId ?? 1;
      const useScreen =
        Number.isFinite(event.screenX) &&
        Number.isFinite(event.screenY) &&
        (event.screenX !== 0 || event.screenY !== 0 || event.clientX === 0);
      gesture = {
        pointerId,
        startClientX: event.clientX,
        startClientY: event.clientY,
        startScreenX: event.screenX,
        startScreenY: event.screenY,
        useScreen,
        startWindowX: geometry.x,
        startWindowY: geometry.y,
        moved: false,
        petting: false,
      };
      try {
        event.currentTarget.setPointerCapture?.(pointerId);
      } catch {
        /* Pointer capture is best-effort in webviews/tests. */
      }
      void Promise.resolve(petSetPointerCapture(true)).catch(() => {});
      stopMotionLoop();
      if (holdTimer !== null) window.clearTimeout(holdTimer);
      holdTimer = window.setTimeout(() => {
        holdTimer = null;
        if (disposed || !gesture || gesture.moved || gesture.petting) return;
        if (!isActive()) return;
        gesture.petting = true;
        pettingLocal = true;
        setPetting(true);
        const now = Date.now();
        const next = engine.triggerInteraction(
          now,
          buildEnv(now),
          "pet",
        );
        if (next) syncAction(next);
      }, HOLD_TO_PET_MS);
    };

    const pointerMove = (event: ReactPointerEvent<HTMLDivElement>) => {
      if (disposed) return;
      if (!gesture || (event.pointerId ?? 1) !== gesture.pointerId) {
        // Local eye-tracking fallback (also useful in browser preview).
        if (
          isActive() &&
          currentSettings.desktopPet.cursorInteraction &&
          !gesture
        ) {
          const target = event.currentTarget;
          const rect =
            typeof target.getBoundingClientRect === "function"
              ? target.getBoundingClientRect()
              : null;
          const width =
            rect && rect.width > 0
              ? rect.width
              : window.innerWidth || geometry.width || 128;
          const height =
            rect && rect.height > 0
              ? rect.height
              : window.innerHeight || geometry.height || 128;
          const localX = event.clientX - (rect?.left ?? 0);
          const localY = event.clientY - (rect?.top ?? 0);
          const look = normalizeCursorLook(
            localX,
            localY,
            width / 2,
            height / 2,
            width * 0.75,
            height * 0.75,
          );
          applyLookToMascot(look.lookX, look.lookY);
        }
        return;
      }
      if (gesture.petting) return;
      const point = readPointerPosition(event, gesture);
      const startX = gesture.useScreen
        ? gesture.startScreenX
        : gesture.startClientX;
      const startY = gesture.useScreen
        ? gesture.startScreenY
        : gesture.startClientY;
      const dx = point.x - startX;
      const dy = point.y - startY;
      if (!gesture.moved) {
        if (Math.hypot(dx, dy) < DRAG_THRESHOLD_CSS) return;
        gesture.moved = true;
        if (holdTimer !== null) {
          window.clearTimeout(holdTimer);
          holdTimer = null;
        }
        // Starting a drag cancels any in-progress edge peek without snapping
        // the window back under the pointer.
        if (peekRuntime || peekPhase !== null) {
          if (peekExitTimer !== null) {
            window.clearTimeout(peekExitTimer);
            peekExitTimer = null;
          }
          peekRuntime = null;
          peekPhase = null;
          setPeekVisual(null);
          const now = Date.now();
          const interrupted = engine.interrupt(now, buildEnv(now));
          if (interrupted) syncAction(interrupted);
        }
        draggingLocal = true;
        setDragging(true);
      }
      const scale =
        geometry.scaleFactor ||
        (typeof window !== "undefined" ? window.devicePixelRatio : 1) ||
        1;
      const desiredX = gesture.startWindowX + dx * scale;
      const desiredY = gesture.startWindowY + dy * scale;
      const clamped = clampPetRect(
        desiredX,
        desiredY,
        geometry.width,
        geometry.height,
        geometry.monitors,
        false,
        minVisiblePx(),
        scale,
      );
      geometry.x = clamped.x;
      geometry.y = clamped.y;
      if (Math.abs(dx) > 2) updateFacing(dx >= 0 ? "right" : "left");
      queueMove(clamped.x, clamped.y, false);
      refreshLook();
    };

    const finishPointer = (
      event: ReactPointerEvent<HTMLDivElement>,
      cancelled: boolean,
    ) => {
      if (disposed) return;
      if (!gesture || (event.pointerId ?? 1) !== gesture.pointerId) return;
      if (holdTimer !== null) {
        window.clearTimeout(holdTimer);
        holdTimer = null;
      }
      const finished = gesture;
      try {
        event.currentTarget.releasePointerCapture?.(finished.pointerId);
      } catch {
        /* best-effort */
      }
      void Promise.resolve(petSetPointerCapture(false)).catch(() => {});
      gesture = null;
      const wasDragging = draggingLocal;
      if (draggingLocal) {
        draggingLocal = false;
        setDragging(false);
      }
      const wasPetting = finished.petting;
      const now = Date.now();
      if (wasPetting) {
        pettingLocal = false;
        setPetting(false);
        setAffection((value) => value + 1);
        const next = engine.triggerInteraction(now, buildEnv(now), "pet_end");
        if (next) syncAction(next);
      } else if (!wasDragging && !cancelled) {
        const isDouble =
          lastTap !== null &&
          now - lastTap.time <= DOUBLE_TAP_MS &&
          Math.hypot(
            finished.startClientX - lastTap.x,
            finished.startClientY - lastTap.y,
          ) <= DOUBLE_TAP_DISTANCE_CSS;
        if (isDouble) {
          lastTap = null;
          const next = engine.triggerInteraction(
            now,
            buildEnv(now),
            "double_click",
          );
          if (next) syncAction(next);
          void Promise.resolve(windowCommand("open_dashboard")).catch(() => {});
        } else {
          lastTap = {
            time: now,
            x: finished.startClientX,
            y: finished.startClientY,
          };
          const next = engine.triggerInteraction(now, buildEnv(now), "click");
          if (next) syncAction(next);
        }
      }
      if (isActive()) {
        tick();
        ensureMotionLoop();
      }
    };

    const pointerUp = (event: ReactPointerEvent<HTMLDivElement>) =>
      finishPointer(event, false);
    const pointerCancel = (event: ReactPointerEvent<HTMLDivElement>) =>
      finishPointer(event, true);

    apiRef.current = {
      pointerDown,
      pointerMove,
      pointerUp,
      pointerCancel,
    };

    // ---------------------------------------------------------------------
    // External events (settings, telemetry, companion, wellbeing, cursor)
    // ---------------------------------------------------------------------

    const setCompanion = (next: CompanionStateDto | null) => {
      const wasFocus = focusMode;
      companion = next;
      if (!next) {
        focusMode = currentWellbeing.focus.active;
      } else {
        focusMode =
          next.config.activityMode === "fokus" || currentWellbeing.focus.active;
      }
      if (
        wasFocus &&
        !focusMode &&
        visitPhaseLocal === "resting" &&
        currentSettings.desktopPet.enabled
      ) {
        void Promise.resolve(petSetResting(false)).catch(() => {});
      }
      if (!next) return;
      if (!companionPrimed) {
        companionPrimed = true;
        tracker.primeCompanion(next.pomodoro.completedCycles);
        return;
      }
      const now = Date.now();
      const reaction = tracker.evaluateCompanion(now, {
        completedCycles: next.pomodoro.completedCycles,
        weatherRainingNow: next.weather?.isRainingNow ?? false,
      });
      if (reaction) {
        if (isActive()) applyReaction(reaction, now);
        else pendingWakeReaction = reaction;
      }
    };

    const handleSettingsChanged = (next: SettingsDto) => {
      if (disposed) return;
      const wasEnabled = currentSettings.desktopPet.enabled;
      currentSettings = next;
      const enabled = next.desktopPet.enabled;
      setDesktopEnabled(enabled);
      if (!enabled) {
        clearVisitTimer();
        cancelGesture();
        stopMotionLoop();
        if (peekRuntime || peekPhase !== null) exitPeek(true);
        const now = Date.now();
        const interrupted = engine.interrupt(now, buildEnv(now));
        if (interrupted) syncAction(interrupted);
        mascotRef.current?.resetLook();
      }
      if (!next.desktopPet.cursorInteraction) {
        cursorX = null;
        cursorY = null;
        cursorLastX = null;
        cursorLastY = null;
        mascotRef.current?.resetLook();
      } else if (isActive()) {
        tick();
      }
      updateActivity();
      if (!wasEnabled && enabled && geometryReady && isActive()) {
        startVisit(false);
      }
    };

    const handleWindowState = (state: {
      petVisible?: boolean;
    }) => {
      if (disposed) return;
      const wasVisible = winVisible;
      if (typeof state.petVisible === "boolean") {
        winVisible = state.petVisible;
        setWindowVisible(state.petVisible);
      }
      updateActivity();
      if (isActive() && winVisible) {
        // Monitor hotplugs and Settings → Reset mascot position change native
        // geometry without a dedicated event, so resync opportunistically.
        syncGeometry(!isContinuousMotion(actionRef.current) && !gesture);
        if (!wasVisible && geometryReady) {
          startVisit(true);
        }
      }
    };

    const handleWellbeing = (next: WellbeingStateDto) => {
      if (disposed) return;
      const wasQuiet = focusMode || dndActive;
      currentWellbeing = next;
      focusMode = next.focus.active || companion?.config.activityMode === "fokus";
      relaxActive = next.relax.active;
      dndActive = Boolean(next.dndActive);
      const now = Date.now();
      const reaction = tracker.evaluateWellbeing(now, next);
      if (reaction) {
        if (isActive()) applyReaction(reaction, now);
        else pendingWakeReaction = reaction;
      } else if (
        wasQuiet &&
        !focusMode &&
        !dndActive &&
        visitPhaseLocal === "resting" &&
        currentSettings.desktopPet.enabled
      ) {
        void Promise.resolve(petSetResting(false)).catch(() => {});
      }
      if (isActive()) tick();
    };

    const handleTelemetry = (update: Parameters<typeof extractTelemetrySample>[0]) => {
      if (disposed) return;
      if (!isActive()) return;
      const now = Date.now();
      const reaction = tracker.evaluateTelemetry(
        now,
        extractTelemetrySample(update),
      );
      if (reaction) applyReaction(reaction, now);
    };

    const handleCompanionUpdate = (next: CompanionStateDto) => {
      if (disposed) return;
      setCompanion(next);
      updateActivity();
      if (isActive()) tick();
    };

    const handleCompanionAlert = (alert: Parameters<SmartReactionTracker["evaluateAlert"]>[1]) => {
      if (disposed) return;
      const now = Date.now();
      const reaction = tracker.evaluateAlert(now, alert);
      if (reaction) {
        if (isActive()) applyReaction(reaction, now);
        else pendingWakeReaction = reaction;
      }
    };

    const handlePetCursor = (event: PetCursorEvent) => {
      if (disposed) return;
      if (!currentSettings.desktopPet.cursorInteraction || !isActive()) {
        cursorX = null;
        cursorY = null;
        cursorLastX = null;
        cursorLastY = null;
        mascotRef.current?.resetLook();
        return;
      }
      const now = Date.now();
      const prevOver = cursorInfo().over;
      const prevX = cursorLastX;
      const prevY = cursorLastY;
      const prevAt = cursorLastAt;
      cursorX = event.x;
      cursorY = event.y;
      const info = cursorInfo();
      applyLookToMascot(info.lookX, info.lookY);
      if (!gesture) {
        if (info.over && !prevOver) {
          const next = engine.triggerInteraction(
            now,
            buildEnv(now),
            "cursor_over",
          );
          if (next) syncAction(next);
        }
        if (
          prevX !== null &&
          prevY !== null &&
          prevAt > 0 &&
          now > prevAt &&
          now - prevAt < 400
        ) {
          const speed =
            Math.hypot(event.x - prevX, event.y - prevY) / (now - prevAt);
          const threshold = 2.2 * Math.max(0.25, geometry.scaleFactor || 1);
          if (info.near && speed >= threshold) {
            const next = engine.triggerInteraction(
              now,
              buildEnv(now),
              "fast_cursor",
            );
            if (next) syncAction(next);
          }
        }
      }
      cursorLastX = event.x;
      cursorLastY = event.y;
      cursorLastAt = now;
    };

    // ---------------------------------------------------------------------
    // Listeners + bootstrap
    // ---------------------------------------------------------------------

    const handleVisibilityChange = () => {
      if (disposed) return;
      docVisible = documentIsVisible();
      setDocumentVisible(docVisible);
      updateActivity();
      if (isActive()) tick();
    };
    document.addEventListener("visibilitychange", handleVisibilityChange);

    let motionQuery: MediaQueryList | null = null;
    const handleMotionChange = () => {
      if (disposed) return;
      reduced = prefersReducedMotion();
      setReducedMotion(reduced);
      if (reduced) {
        cancelGesture();
        stopMotionLoop();
        if (peekRuntime || peekPhase !== null) exitPeek(true);
        const now = Date.now();
        const next = engine.tick(now, buildEnv(now));
        syncAction(next);
      }
      updateActivity();
      if (isActive()) tick();
    };
    if (typeof window !== "undefined" && typeof window.matchMedia === "function") {
      motionQuery = window.matchMedia("(prefers-reduced-motion: reduce)");
      reduced = motionQuery.matches;
      motionQuery.addEventListener?.("change", handleMotionChange);
    }

    track(listenSettingsChanged(handleSettingsChanged));
    track(listenWindowState(handleWindowState));
    track(listenWellbeingUpdate(handleWellbeing));
    track(listenTelemetryUpdate(handleTelemetry));
    track(listenCompanionUpdate(handleCompanionUpdate));
    track(listenCompanionAlert(handleCompanionAlert));
    track(listenPetCursor(handlePetCursor));

    // Prime notification trackers so startup state is not treated as a new
    // event (avoids spurious break/focus-complete celebrations on launch).
    const mountNow = Date.now();
    tracker.evaluateWellbeing(mountNow, currentWellbeing);
    if (initial.initialCompanion) {
      companionPrimed = true;
      tracker.primeCompanion(
        initial.initialCompanion.pomodoro.completedCycles,
      );
    } else {
      let request: Promise<CompanionStateDto>;
      try {
        request = fetchCompanionState();
      } catch {
        request = Promise.reject(new Error("unavailable"));
      }
      Promise.resolve(request)
        .then((next) => {
          if (!disposed && next) setCompanion(next);
        })
        .catch(() => {
          /* Optional companion module may be unavailable. */
        });
    }

    const finishGeometryInit = () => {
      if (disposed || geometryReady) return;
      geometryReady = true;
      updateActivity();
      if (isActive()) {
        startVisit(false);
      }
    };
    let geometryRequest: Promise<PetGeometryDto>;
    try {
      geometryRequest = petGetState();
    } catch {
      geometryRequest = Promise.reject(new Error("unavailable"));
    }
    Promise.resolve(geometryRequest)
      .then((dto) => {
        if (disposed || !dto) return;
        applyGeometryDto(dto, true);
      })
      .catch(() => {
        /* Browser preview keeps the fallback virtual geometry. */
      })
      .finally(finishGeometryInit);

    return () => {
      disposed = true;
      if (tickTimer !== null) {
        window.clearInterval(tickTimer);
        tickTimer = null;
      }
      if (rafId !== null) {
        cancelRaf(rafId);
        rafId = null;
      }
      if (holdTimer !== null) {
        window.clearTimeout(holdTimer);
        holdTimer = null;
      }
      if (peekExitTimer !== null) {
        window.clearTimeout(peekExitTimer);
        peekExitTimer = null;
      }
      clearVisitTimer();
      document.removeEventListener("visibilitychange", handleVisibilityChange);
      motionQuery?.removeEventListener?.("change", handleMotionChange);
      if (gesture) {
        void Promise.resolve(petSetPointerCapture(false)).catch(() => {});
        gesture = null;
      }
      apiRef.current = null;
      for (const stop of unlisteners) {
        try {
          stop();
        } catch {
          /* ignore listener teardown errors */
        }
      }
      unlisteners.length = 0;
    };
  }, [engine, tracker]);

  const handlePointerDown = (event: ReactPointerEvent<HTMLDivElement>) =>
    apiRef.current?.pointerDown(event);
  const handlePointerMove = (event: ReactPointerEvent<HTMLDivElement>) =>
    apiRef.current?.pointerMove(event);
  const handlePointerUp = (event: ReactPointerEvent<HTMLDivElement>) =>
    apiRef.current?.pointerUp(event);
  const handlePointerCancel = (event: ReactPointerEvent<HTMLDivElement>) =>
    apiRef.current?.pointerCancel(event);

  return (
    <div
      className="pet-root"
      data-testid="pet-window"
      data-active={visualActive ? "true" : "false"}
      data-reduced-motion={reducedMotion ? "true" : "false"}
      data-petting={petting ? "true" : "false"}
      data-dragging={dragging ? "true" : "false"}
      data-visit-phase={visitPhase}
      data-visit-dir={visitDir}
      data-runway={runwayMode ? "true" : "false"}
      onContextMenu={(event) => event.preventDefault()}
      onPointerDown={handlePointerDown}
      onPointerMove={handlePointerMove}
      onPointerUp={handlePointerUp}
      onPointerCancel={handlePointerCancel}
    >
      <div className="pet-stage-runner">
        <DesktopPetMascot
          ref={mascotRef}
          action={action}
          facing={facing}
          active={visualActive && !reducedMotion}
          reducedMotion={reducedMotion}
          petting={petting}
          dragging={dragging}
          affection={affection}
          peek={peekVisual}
          className="h-full w-full"
        />
      </div>
    </div>
  );
}
