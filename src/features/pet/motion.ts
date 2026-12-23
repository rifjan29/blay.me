import type { MonitorDto } from "../../lib/ipc/types";
import type { PeekEdge } from "./engine";

export interface PetRect {
  x: number;
  y: number;
  width: number;
  height: number;
}

export interface ClampResult extends PetRect {
  clampedX: boolean;
  clampedY: boolean;
  monitorName: string | null;
  scaleFactor: number;
}

export function primaryMonitor(monitors: MonitorDto[]): MonitorDto | null {
  return monitors.find((monitor) => monitor.isPrimary) ?? monitors[0] ?? null;
}

export function monitorForRect(
  monitors: MonitorDto[],
  x: number,
  y: number,
  width: number,
  height: number,
): MonitorDto | null {
  const fallback = primaryMonitor(monitors);
  if (monitors.length === 0) return fallback;
  const centerX = x + width / 2;
  const centerY = y + height / 2;
  const containsCenter = monitors.find(
    (monitor) =>
      centerX >= monitor.x &&
      centerX < monitor.x + monitor.width &&
      centerY >= monitor.y &&
      centerY < monitor.y + monitor.height,
  );
  if (containsCenter) return containsCenter;
  const containsPoint = monitors.find(
    (monitor) =>
      x >= monitor.x &&
      x < monitor.x + monitor.width &&
      y >= monitor.y &&
      y < monitor.y + monitor.height,
  );
  return containsPoint ?? fallback;
}

/**
 * Mirrors the Rust `resolve_pet_position` clamp so the frontend can predict
 * edges during a rAF walk without waiting for IPC round-trips. The Rust side
 * remains the single authority: every move is still clamped again in Rust.
 */
export function clampPetRect(
  desiredX: number,
  desiredY: number,
  width: number,
  height: number,
  monitors: MonitorDto[],
  allowPartial: boolean,
  minVisiblePx: number,
  fallbackScale = 1,
): ClampResult {
  const safeWidth = Math.max(1, Math.round(width));
  const safeHeight = Math.max(1, Math.round(height));
  const monitor = monitorForRect(
    monitors,
    desiredX,
    desiredY,
    safeWidth,
    safeHeight,
  );
  if (!monitor) {
    return {
      x: Math.round(desiredX),
      y: Math.round(desiredY),
      width: safeWidth,
      height: safeHeight,
      clampedX: false,
      clampedY: false,
      monitorName: null,
      scaleFactor: fallbackScale,
    };
  }
  const left = monitor.x;
  const top = monitor.y;
  const right = left + monitor.width;
  const bottom = top + monitor.height;
  const visible = Math.min(
    safeWidth,
    safeHeight,
    Math.max(2, Math.round(minVisiblePx)),
  );
  const [lowX, highX, lowY, highY] = allowPartial
    ? [
        left - safeWidth + visible,
        right - visible,
        top - safeHeight + visible,
        bottom - visible,
      ]
    : [
        left,
        Math.max(left, right - safeWidth),
        top,
        Math.max(top, bottom - safeHeight),
      ];
  const x = Math.max(lowX, Math.min(highX, Math.round(desiredX)));
  const y = Math.max(lowY, Math.min(highY, Math.round(desiredY)));
  return {
    x,
    y,
    width: safeWidth,
    height: safeHeight,
    clampedX: x !== Math.round(desiredX),
    clampedY: y !== Math.round(desiredY),
    monitorName: monitor.name,
    scaleFactor: monitor.scaleFactor,
  };
}

export function defaultPetPosition(
  monitors: MonitorDto[],
  width: number,
  height: number,
  scaleFactor: number,
): { x: number; y: number } {
  const monitor = primaryMonitor(monitors);
  if (!monitor) return { x: 0, y: 0 };
  const margin = Math.round(32 * Math.max(0.25, scaleFactor));
  return {
    x: monitor.x + Math.max(0, monitor.width - width - margin),
    y: monitor.y + Math.max(0, monitor.height - height - margin),
  };
}

export function favoritePetPosition(
  monitors: MonitorDto[],
  width: number,
  height: number,
  scaleFactor: number,
): { x: number; y: number } {
  const monitor = primaryMonitor(monitors);
  if (!monitor) return { x: 0, y: 0 };
  const margin = Math.round(48 * Math.max(0.25, scaleFactor));
  // A cozy lower-left spot opposite the default bottom-right resting place.
  return {
    x: monitor.x + Math.min(margin, Math.max(0, monitor.width - width)),
    y: monitor.y + Math.max(0, monitor.height - height - margin),
  };
}

export function peekTarget(
  edge: PeekEdge,
  current: PetRect,
  monitor: MonitorDto,
  width: number,
  height: number,
  minVisiblePx: number,
): { x: number; y: number } {
  const visible = Math.min(
    width,
    height,
    Math.max(2, Math.round(minVisiblePx)),
  );
  const left = monitor.x;
  const top = monitor.y;
  const right = left + monitor.width;
  const bottom = top + monitor.height;
  const clampedX = Math.max(left, Math.min(Math.max(left, right - width), current.x));
  const clampedY = Math.max(top, Math.min(Math.max(top, bottom - height), current.y));
  switch (edge) {
    case "top":
      return { x: clampedX, y: top - height + visible };
    case "bottom":
      return { x: clampedX, y: bottom - visible };
    case "left":
      return { x: left - width + visible, y: clampedY };
    case "right":
      return { x: right - visible, y: clampedY };
    default:
      return { x: clampedX, y: clampedY };
  }
}

export function moveToward(
  currentX: number,
  currentY: number,
  targetX: number,
  targetY: number,
  maxDistance: number,
): { x: number; y: number; arrived: boolean } {
  const dx = targetX - currentX;
  const dy = targetY - currentY;
  const distance = Math.hypot(dx, dy);
  if (distance <= maxDistance || distance < 0.0001) {
    return { x: targetX, y: targetY, arrived: true };
  }
  const ratio = maxDistance / distance;
  return {
    x: currentX + dx * ratio,
    y: currentY + dy * ratio,
    arrived: false,
  };
}

export function normalizeCursorLook(
  cursorX: number,
  cursorY: number,
  centerX: number,
  centerY: number,
  radiusX: number,
  radiusY: number,
): { lookX: number; lookY: number } {
  const safeRadiusX = Math.max(1, radiusX);
  const safeRadiusY = Math.max(1, radiusY);
  return {
    lookX: Math.max(-1, Math.min(1, (cursorX - centerX) / safeRadiusX)),
    lookY: Math.max(-1, Math.min(1, (cursorY - centerY) / safeRadiusY)),
  };
}

// ---------------------------------------------------------------------------
// Natural horizontal locomotion (acceleration, deceleration, turning)
// ---------------------------------------------------------------------------

export interface HorizontalWalkState {
  x: number;
  vx: number;
  direction: -1 | 1;
  targetX: number;
  segmentDistance: number;
  pauseMs: number;
}

export interface HorizontalBounds {
  minX: number;
  maxX: number;
}

export interface HorizontalWalkOptions {
  maxSpeed: number;
  accel: number;
  bounds: HorizontalBounds;
  /** Pause at each turn/arrival before walking again. */
  pauseAtTurnMs?: number;
}

function clampNumber(value: number, min: number, max: number): number {
  return Math.max(min, Math.min(max, value));
}

function nextTargetFor(
  x: number,
  direction: -1 | 1,
  distance: number,
  bounds: HorizontalBounds,
): number {
  const span = Math.max(0, bounds.maxX - bounds.minX);
  const step = Math.min(Math.max(1, distance), span);
  return clampNumber(x + direction * step, bounds.minX, bounds.maxX);
}

/**
 * Creates a horizontal walk state. If the requested direction points straight
 * into a screen boundary the direction is flipped so the pet always begins by
 * walking on-screen.
 */
export function createWalkState(
  x: number,
  bounds: HorizontalBounds,
  direction: -1 | 1,
  segmentDistance: number,
): HorizontalWalkState {
  const span = Math.max(0, bounds.maxX - bounds.minX);
  let dir = direction;
  if (span <= 1) {
    return {
      x: clampNumber(x, bounds.minX, bounds.maxX),
      vx: 0,
      direction: dir,
      targetX: clampNumber(x, bounds.minX, bounds.maxX),
      segmentDistance,
      pauseMs: 0,
    };
  }
  if (dir === 1 && x >= bounds.maxX - 0.5) dir = -1;
  if (dir === -1 && x <= bounds.minX + 0.5) dir = 1;
  const safeX = clampNumber(x, bounds.minX, bounds.maxX);
  return {
    x: safeX,
    vx: 0,
    direction: dir,
    targetX: nextTargetFor(safeX, dir, segmentDistance, bounds),
    segmentDistance,
    pauseMs: 0,
  };
}

/**
 * Advances one animation frame of horizontal walking. The velocity ramps up
 * with `accel`, ramps down as it nears its segment target, pauses briefly at
 * turns, and never leaves `bounds`.
 */
export function stepHorizontalWalk(
  state: HorizontalWalkState,
  dtMs: number,
  options: HorizontalWalkOptions,
): HorizontalWalkState {
  const dt = Math.max(0, Math.min(0.1, dtMs / 1000));
  const bounds: HorizontalBounds = {
    minX: options.bounds.minX,
    maxX: Math.max(options.bounds.minX, options.bounds.maxX),
  };
  const maxSpeed = Math.max(0, options.maxSpeed);
  const accel = Math.max(1, options.accel);
  const pauseAtTurn = options.pauseAtTurnMs ?? 240;
  const span = bounds.maxX - bounds.minX;

  if (span <= 1) {
    return {
      ...state,
      x: bounds.minX,
      vx: 0,
      pauseMs: 0,
      targetX: bounds.minX,
    };
  }

  let pauseMs = state.pauseMs;
  if (pauseMs > 0) {
    pauseMs = Math.max(0, pauseMs - dtMs);
    return { ...state, vx: 0, pauseMs };
  }

  let x = clampNumber(state.x, bounds.minX, bounds.maxX);
  let vx = state.vx;
  let direction = state.direction;
  const targetX = state.targetX;

  const distance = targetX - x;
  const dir: -1 | 1 = distance >= 0 ? 1 : -1;
  direction = dir;
  const absDistance = Math.abs(distance);
  const speed = Math.abs(vx);
  const stoppingDistance = (speed * speed) / (2 * accel);

  if (absDistance <= stoppingDistance || absDistance <= 1.5) {
    const dv = accel * dt;
    vx = vx > 0 ? Math.max(0, vx - dv) : Math.min(0, vx + dv);
  } else {
    const desired = dir * maxSpeed;
    const dv = accel * dt;
    if (vx < desired) vx = Math.min(desired, vx + dv);
    else if (vx > desired) vx = Math.max(desired, vx - dv);
  }

  x += vx * dt;

  if (x <= bounds.minX) {
    x = bounds.minX;
    const nextDir: -1 | 1 = 1;
    return {
      ...state,
      x,
      vx: 0,
      direction: nextDir,
      targetX: nextTargetFor(x, nextDir, state.segmentDistance, bounds),
      pauseMs: pauseAtTurn,
    };
  }
  if (x >= bounds.maxX) {
    x = bounds.maxX;
    const nextDir: -1 | 1 = -1;
    return {
      ...state,
      x,
      vx: 0,
      direction: nextDir,
      targetX: nextTargetFor(x, nextDir, state.segmentDistance, bounds),
      pauseMs: pauseAtTurn,
    };
  }

  const crossedTarget =
    (dir === 1 && x >= targetX - 0.01) || (dir === -1 && x <= targetX + 0.01);
  if (crossedTarget || absDistance <= 1.5) {
    x = clampNumber(targetX, bounds.minX, bounds.maxX);
    const nextDir: -1 | 1 = direction === 1 ? -1 : 1;
    return {
      ...state,
      x,
      vx: 0,
      direction: nextDir,
      targetX: nextTargetFor(x, nextDir, state.segmentDistance, bounds),
      pauseMs: pauseAtTurn,
    };
  }

  return {
    ...state,
    x,
    vx,
    direction,
    targetX,
    pauseMs,
  };
}

/** Explicitly reverses a walk (used when the native clamp reports a boundary). */
export function reverseWalkState(
  state: HorizontalWalkState,
  x: number,
  bounds: HorizontalBounds,
): HorizontalWalkState {
  const span = Math.max(0, bounds.maxX - bounds.minX);
  const safeX = clampNumber(x, bounds.minX, bounds.maxX);
  if (span <= 1) {
    return { ...state, x: safeX, vx: 0, targetX: safeX };
  }
  let direction: -1 | 1 = state.direction === 1 ? -1 : 1;
  if (direction === 1 && safeX >= bounds.maxX - 0.5) direction = -1;
  if (direction === -1 && safeX <= bounds.minX + 0.5) direction = 1;
  return {
    ...state,
    x: safeX,
    vx: 0,
    direction,
    targetX: nextTargetFor(safeX, direction, state.segmentDistance, bounds),
    pauseMs: 180,
  };
}
