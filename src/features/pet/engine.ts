import type { DesktopPetSettingsDto, PetStateName } from "../../lib/ipc/types";

export const PET_STATES: PetStateName[] = [
  "IDLE",
  "WALKING",
  "RUNNING",
  "SITTING",
  "SLEEPING",
  "WAKING_UP",
  "STRETCHING",
  "JUMPING",
  "HAPPY",
  "CURIOUS",
  "THINKING",
  "SURPRISED",
  "PLAYFUL",
  "SHY",
  "EXCITED",
  "RELAXED",
  "FOCUSED",
  "CONCERNED",
];

export type PetState = PetStateName;

export type PetExpression =
  | "idle"
  | "happy"
  | "sleepy"
  | "sleeping"
  | "waking"
  | "stretch"
  | "jump"
  | "curious"
  | "thinking"
  | "surprised"
  | "playful"
  | "shy"
  | "excited"
  | "relaxed"
  | "focused"
  | "concerned"
  | "rainy"
  | "low_battery"
  | "high_cpu"
  | "high_ram"
  | "prayer"
  | "petting";

export type PetProp =
  | "umbrella"
  | "sweat"
  | "heart"
  | "sparks"
  | "zzz"
  | "battery"
  | "prayer"
  | "question"
  | "exclamation"
  | null;

export type PetActivity =
  | "none"
  | "bounce"
  | "walk"
  | "run"
  | "favorite_spot"
  | "approach_cursor"
  | "runaway"
  | "peek"
  | "sit"
  | "lie"
  | "sleep"
  | "wake"
  | "stretch"
  | "jump"
  | "look_cursor"
  | "look_around"
  | "antenna_play"
  | "wave"
  | "think"
  | "shy"
  | "relax"
  | "focus"
  | "petting"
  | "dodge"
  | "celebrate"
  | "greeting"
  | "prayer"
  | "rainy"
  | "low_battery"
  | "high_cpu"
  | "high_ram"
  | "concerned"
  | "focus_complete"
  | "break"
  | "system_normal";

export type PeekEdge = "top" | "left" | "right" | "bottom";
export type PeekStyle = "eyes" | "antenna" | "wave";

export interface PetMotionIntent {
  kind:
    | "none"
    | "roam"
    | "run"
    | "favorite"
    | "approach"
    | "runaway"
    | "peek"
    | "dodge"
    | "jump";
  edge?: PeekEdge;
  peekStyle?: PeekStyle;
  targetCursor?: boolean;
  avoidCursor?: boolean;
}

export interface PetEnvironment {
  settings: DesktopPetSettingsDto;
  /** Focus mode from Companion activityMode or an active wellbeing focus session. */
  focusMode: boolean;
  /** Relax window/session active: livelier roaming, surprises, and greetings. */
  relaxActive: boolean;
  reducedMotion: boolean;
  /** OS Do Not Disturb reading when available. */
  dndActive: boolean;
  /** Local minute of day (0..1439) for quiet-hours evaluation. */
  minuteOfDay: number;
  visible: boolean;
  cursorOver: boolean;
  cursorNear: boolean;
}

export interface PetPolicy {
  subtleOnly: boolean;
  focusOnly: boolean;
  quietHours: boolean;
  dnd: boolean;
  allowRoaming: boolean;
  allowSurprises: boolean;
  allowRandom: boolean;
  allowCursor: boolean;
  lively: boolean;
  idleMinMs: number;
  idleMaxMs: number;
}

export interface PetAction {
  state: PetState;
  activity: PetActivity;
  behaviorId: string;
  expression: PetExpression;
  prop: PetProp;
  priority: number;
  interruptible: boolean;
  durationMs: number;
  startedAt: number;
  expiresAt: number;
  motion: PetMotionIntent;
  peekEdge?: PeekEdge;
  peekStyle?: PeekStyle;
  label?: string;
}

export interface PetStateSpec {
  priority: number;
  interruptible: boolean;
  expression: PetExpression;
  prop: PetProp;
  minDurationMs: number;
  maxDurationMs: number;
  description: string;
}

/**
 * Entry/main/exit metadata for every central state. The UI uses `expression`
 * and `prop` as the entry/main pose; exit transitions are defined by `tick`
 * (most return to IDLE, SLEEPING exits via WAKING_UP, peeks resume their
 * previous activity).
 */
export const PET_STATE_SPECS: Record<PetState, PetStateSpec> = {
  IDLE: { priority: 0, interruptible: true, expression: "idle", prop: null, minDurationMs: 2500, maxDurationMs: 12000, description: "Neutral breathing idle; the default return state." },
  WALKING: { priority: 35, interruptible: true, expression: "happy", prop: null, minDurationMs: 2800, maxDurationMs: 7500, description: "Accelerated side-to-side wander with a walk cycle." },
  RUNNING: { priority: 45, interruptible: true, expression: "excited", prop: null, minDurationMs: 1800, maxDurationMs: 4200, description: "Quick playful dash with faster limb cycle." },
  SITTING: { priority: 12, interruptible: true, expression: "relaxed", prop: null, minDurationMs: 7000, maxDurationMs: 20000, description: "Settled sit with occasional blink and antenna sway." },
  SLEEPING: { priority: 28, interruptible: false, expression: "sleeping", prop: "zzz", minDurationMs: 12000, maxDurationMs: 26000, description: "Eyes closed, breathing slowed, Zzz drifting." },
  WAKING_UP: { priority: 42, interruptible: true, expression: "waking", prop: null, minDurationMs: 700, maxDurationMs: 1100, description: "One eye opens, antenna stretches, then resumes." },
  STRETCHING: { priority: 40, interruptible: true, expression: "stretch", prop: null, minDurationMs: 1900, maxDurationMs: 3200, description: "Arms up, body lengthens, then settles." },
  JUMPING: { priority: 48, interruptible: true, expression: "jump", prop: null, minDurationMs: 750, maxDurationMs: 1150, description: "Squash, hop, squash landing." },
  HAPPY: { priority: 55, interruptible: true, expression: "happy", prop: "heart", minDurationMs: 1600, maxDurationMs: 3000, description: "Happy eyes and wave or petting reaction." },
  CURIOUS: { priority: 30, interruptible: true, expression: "curious", prop: "question", minDurationMs: 2200, maxDurationMs: 5200, description: "Head tilt, wide eyes, looking around or at cursor." },
  THINKING: { priority: 26, interruptible: true, expression: "thinking", prop: "question", minDurationMs: 3500, maxDurationMs: 7500, description: "Eyes lift up, small pensive mouth, gentle antenna tap." },
  SURPRISED: { priority: 64, interruptible: true, expression: "surprised", prop: "exclamation", minDurationMs: 900, maxDurationMs: 1400, description: "Wide eyes, small O mouth, quick dodge or shiver." },
  PLAYFUL: { priority: 52, interruptible: true, expression: "playful", prop: null, minDurationMs: 2600, maxDurationMs: 4800, description: "Wink and antenna play or playful runaway." },
  SHY: { priority: 32, interruptible: true, expression: "shy", prop: null, minDurationMs: 1600, maxDurationMs: 3600, description: "Blush deepens, eyes glance away, antenna curls." },
  EXCITED: { priority: 70, interruptible: true, expression: "excited", prop: "sparks", minDurationMs: 1800, maxDurationMs: 3400, description: "Spark eyes, bounce, celebration." },
  RELAXED: { priority: 14, interruptible: true, expression: "relaxed", prop: null, minDurationMs: 7000, maxDurationMs: 16000, description: "Soft arc eyes, steady breathing." },
  FOCUSED: { priority: 18, interruptible: true, expression: "focused", prop: null, minDurationMs: 16000, maxDurationMs: 30000, description: "Subtle focused idle used in Focus mode." },
  CONCERNED: { priority: 60, interruptible: true, expression: "concerned", prop: "sweat", minDurationMs: 2600, maxDurationMs: 4600, description: "Worried brows, sweat drop, small shiver." },
};

interface BehaviorDef {
  id: string;
  state: PetState;
  activity: PetActivity;
  expression: PetExpression;
  prop: PetProp;
  weight: number;
  cooldownMs: number;
  minMs: number;
  maxMs: number;
  motion: PetMotionIntent;
  requires: (env: PetEnvironment, policy: PetPolicy) => boolean;
}

const randomBehavior = (env: PetEnvironment, policy: PetPolicy) =>
  policy.allowRandom && env.settings.enabled;
const roamingBehavior = (env: PetEnvironment, policy: PetPolicy) =>
  policy.allowRoaming && env.settings.enabled;
const cursorBehavior = (env: PetEnvironment, policy: PetPolicy) =>
  policy.allowCursor && env.settings.enabled;

const BEHAVIORS: BehaviorDef[] = [
  {
    id: "walk",
    state: "WALKING",
    activity: "walk",
    expression: "happy",
    prop: null,
    weight: 18,
    cooldownMs: 7000,
    minMs: 2800,
    maxMs: 7500,
    motion: { kind: "roam" },
    requires: roamingBehavior,
  },
  {
    id: "run",
    state: "RUNNING",
    activity: "run",
    expression: "excited",
    prop: null,
    weight: 6,
    cooldownMs: 24000,
    minMs: 1800,
    maxMs: 4200,
    motion: { kind: "run" },
    requires: roamingBehavior,
  },
  {
    id: "favorite_spot",
    state: "WALKING",
    activity: "favorite_spot",
    expression: "happy",
    prop: null,
    weight: 4,
    cooldownMs: 75000,
    minMs: 3500,
    maxMs: 7000,
    motion: { kind: "favorite" },
    requires: roamingBehavior,
  },
  {
    id: "approach_cursor",
    state: "CURIOUS",
    activity: "approach_cursor",
    expression: "curious",
    prop: null,
    weight: 5,
    cooldownMs: 22000,
    minMs: 2400,
    maxMs: 4500,
    motion: { kind: "approach", targetCursor: true },
    requires: (env, policy) =>
      cursorBehavior(env, policy) && roamingBehavior(env, policy) && env.cursorNear,
  },
  {
    id: "playful_runaway",
    state: "PLAYFUL",
    activity: "runaway",
    expression: "playful",
    prop: null,
    weight: 5,
    cooldownMs: 38000,
    minMs: 1800,
    maxMs: 3400,
    motion: { kind: "runaway", avoidCursor: true },
    requires: (env, policy) =>
      roamingBehavior(env, policy) &&
      cursorBehavior(env, policy) &&
      env.cursorOver,
  },
  {
    id: "sit",
    state: "SITTING",
    activity: "sit",
    expression: "relaxed",
    prop: null,
    weight: 9,
    cooldownMs: 16000,
    minMs: 7000,
    maxMs: 20000,
    motion: { kind: "none" },
    requires: randomBehavior,
  },
  {
    id: "lie",
    state: "RELAXED",
    activity: "lie",
    expression: "relaxed",
    prop: null,
    weight: 4,
    cooldownMs: 28000,
    minMs: 6000,
    maxMs: 14000,
    motion: { kind: "none" },
    requires: randomBehavior,
  },
  {
    id: "sleep",
    state: "SLEEPING",
    activity: "sleep",
    expression: "sleeping",
    prop: "zzz",
    weight: 4,
    cooldownMs: 70000,
    minMs: 12000,
    maxMs: 26000,
    motion: { kind: "none" },
    requires: randomBehavior,
  },
  {
    id: "stretch",
    state: "STRETCHING",
    activity: "stretch",
    expression: "stretch",
    prop: null,
    weight: 7,
    cooldownMs: 30000,
    minMs: 1900,
    maxMs: 3200,
    motion: { kind: "none" },
    requires: randomBehavior,
  },
  {
    id: "jump",
    state: "JUMPING",
    activity: "jump",
    expression: "jump",
    prop: null,
    weight: 4,
    cooldownMs: 28000,
    minMs: 750,
    maxMs: 1150,
    motion: { kind: "jump" },
    requires: randomBehavior,
  },
  {
    id: "look_around",
    state: "CURIOUS",
    activity: "look_around",
    expression: "curious",
    prop: "question",
    weight: 11,
    cooldownMs: 8000,
    minMs: 2200,
    maxMs: 5200,
    motion: { kind: "none" },
    requires: randomBehavior,
  },
  {
    id: "antenna_play",
    state: "PLAYFUL",
    activity: "antenna_play",
    expression: "playful",
    prop: null,
    weight: 6,
    cooldownMs: 22000,
    minMs: 2600,
    maxMs: 4800,
    motion: { kind: "none" },
    requires: randomBehavior,
  },
  {
    id: "wave",
    state: "HAPPY",
    activity: "wave",
    expression: "happy",
    prop: "heart",
    weight: 7,
    cooldownMs: 20000,
    minMs: 1600,
    maxMs: 3000,
    motion: { kind: "none" },
    requires: randomBehavior,
  },
  {
    id: "greeting",
    state: "HAPPY",
    activity: "greeting",
    expression: "happy",
    prop: "sparks",
    weight: 3,
    cooldownMs: 60000,
    minMs: 2000,
    maxMs: 3400,
    motion: { kind: "none" },
    requires: (env, policy) => randomBehavior(env, policy) && policy.lively,
  },
  {
    id: "excited_hop",
    state: "EXCITED",
    activity: "celebrate",
    expression: "excited",
    prop: "sparks",
    weight: 3,
    cooldownMs: 52000,
    minMs: 1600,
    maxMs: 2800,
    motion: { kind: "none" },
    requires: randomBehavior,
  },
  {
    id: "think",
    state: "THINKING",
    activity: "think",
    expression: "thinking",
    prop: "question",
    weight: 5,
    cooldownMs: 30000,
    minMs: 3500,
    maxMs: 7500,
    motion: { kind: "none" },
    requires: randomBehavior,
  },
  {
    id: "shy",
    state: "SHY",
    activity: "shy",
    expression: "shy",
    prop: null,
    weight: 3,
    cooldownMs: 36000,
    minMs: 1600,
    maxMs: 3600,
    motion: { kind: "none" },
    requires: randomBehavior,
  },
  {
    id: "relax",
    state: "RELAXED",
    activity: "relax",
    expression: "relaxed",
    prop: null,
    weight: 5,
    cooldownMs: 24000,
    minMs: 7000,
    maxMs: 16000,
    motion: { kind: "none" },
    requires: randomBehavior,
  },
  {
    id: "peek",
    state: "CURIOUS",
    activity: "peek",
    expression: "curious",
    prop: null,
    weight: 12,
    cooldownMs: 32000,
    minMs: 4600,
    maxMs: 7600,
    motion: { kind: "peek" },
    requires: (env, policy) =>
      policy.allowSurprises &&
      env.settings.enabled &&
      env.settings.surpriseFrequency > 0,
  },
];

const PEEK_EDGES: PeekEdge[] = ["top", "left", "right", "bottom"];
const PEEK_STYLES: PeekStyle[] = ["eyes", "antenna", "wave"];

function randomRange(
  rng: () => number,
  min: number,
  max: number,
): number {
  const clamped = Math.min(1, Math.max(0, rng()));
  return Math.round(min + (max - min) * clamped);
}

export function isQuietHours(
  settings: DesktopPetSettingsDto,
  minuteOfDay: number,
): boolean {
  if (!settings.quietHoursEnabled) return false;
  const start = ((Math.round(settings.quietHoursStartMin) % 1440) + 1440) % 1440;
  const end = ((Math.round(settings.quietHoursEndMin) % 1440) + 1440) % 1440;
  if (start === end) return false;
  const minute = ((Math.floor(minuteOfDay) % 1440) + 1440) % 1440;
  return start < end
    ? minute >= start && minute < end
    : minute >= start || minute < end;
}

export function localMinuteOfDay(date: Date = new Date()): number {
  return date.getHours() * 60 + date.getMinutes();
}

export function derivePolicy(env: PetEnvironment): PetPolicy {
  const quietHours = isQuietHours(env.settings, env.minuteOfDay);
  const dnd = quietHours || env.dndActive;
  const focusOnly = env.focusMode;
  const subtleOnly = focusOnly || dnd || env.reducedMotion || !env.settings.enabled;
  const lively = env.relaxActive && !subtleOnly;
  const baseMin = focusOnly ? 14000 : dnd ? 12000 : env.reducedMotion ? 9000 : 5500;
  const baseMax = focusOnly ? 28000 : dnd ? 30000 : env.reducedMotion ? 18000 : 12500;
  return {
    subtleOnly,
    focusOnly,
    quietHours,
    dnd,
    allowRoaming:
      !subtleOnly && env.settings.enabled && env.settings.freeRoaming,
    allowSurprises:
      !subtleOnly && env.settings.enabled && env.settings.screenEdgeSurprises,
    allowRandom:
      !subtleOnly && env.settings.enabled && env.settings.randomBehaviors,
    allowCursor:
      !subtleOnly && env.settings.enabled && env.settings.cursorInteraction,
    lively,
    idleMinMs: lively ? 2800 : baseMin,
    idleMaxMs: lively ? 7200 : baseMax,
  };
}

function idleAction(
  now: number,
  _env: PetEnvironment,
  policy: PetPolicy,
  rng: () => number,
  expression: PetExpression = "idle",
  state: PetState = "IDLE",
  behaviorId = "idle",
  activity: PetActivity = "none",
): PetAction {
  const durationMs = randomRange(rng, policy.idleMinMs, policy.idleMaxMs);
  const spec = PET_STATE_SPECS[state];
  return {
    state,
    activity,
    behaviorId,
    expression,
    prop: null,
    priority: spec.priority,
    interruptible: true,
    durationMs,
    startedAt: now,
    expiresAt: now + durationMs,
    motion: { kind: "none" },
  };
}

function canInterrupt(
  current: PetAction,
  incomingPriority: number,
  force: boolean,
  now: number,
): boolean {
  if (now >= current.expiresAt) return true;
  if (current.state === "IDLE") return true;
  if (force) return true;
  if (!current.interruptible) return incomingPriority > current.priority + 30;
  return incomingPriority > current.priority;
}

export interface PetReactionRequest {
  key: string;
  state: PetState;
  activity: PetActivity;
  expression: PetExpression;
  prop: PetProp;
  durationMs: number;
  priority: number;
  important: boolean;
  label?: string;
  motion?: PetMotionIntent;
}

export type PetInteractionKind =
  | "click"
  | "double_click"
  | "pet"
  | "pet_end"
  | "fast_cursor"
  | "cursor_over";

/**
 * Pure, deterministic state machine + weighted behavior scheduler for the
 * desktop pet. No DOM, timers, or IPC here; `PetApp` drives it with a single
 * low-frequency loop and only starts a rAF motion loop while an action moves.
 */
export class PetBehaviorEngine {
  private action: PetAction;
  private readonly rng: () => number;
  private cooldowns = new Map<string, number>();
  private interactionCooldowns = new Map<string, number>();
  private lastBehaviorId = "";
  private lastPeekEdge: PeekEdge | null = null;
  private lastPeekStyle: PeekStyle | null = null;
  private afterWake: PetAction | null = null;
  private resumeAfterPeek: PetAction | null = null;

  constructor(now: number, rng: () => number = Math.random) {
    this.rng = rng;
    this.action = {
      ...idleAction(
        now,
        {} as PetEnvironment,
        {
          subtleOnly: false,
          focusOnly: false,
          quietHours: false,
          dnd: false,
          allowRoaming: true,
          allowSurprises: true,
          allowRandom: true,
          allowCursor: true,
          lively: false,
          idleMinMs: 2500,
          idleMaxMs: 5000,
        },
        () => 0.5,
      ),
      durationMs: 3000,
      expiresAt: now + 3000,
    };
  }

  get current(): PetAction {
    return this.action;
  }

  /** True while the action intends to move the native window. */
  isMoving(): boolean {
    const kind = this.action.motion.kind;
    return (
      kind !== "none" &&
      kind !== "jump" &&
      kind !== "peek" &&
      this.action.activity !== "petting"
    );
  }

  tick(now: number, env: PetEnvironment): PetAction {
    if (!env.visible) return this.action;
    const policy = derivePolicy(env);

    // Focus mode: stop roaming/surprises/random behaviors and hold a subtle
    // focused idle, except while an important external reaction is playing.
    if (policy.focusOnly) {
      const queuedImportantWake =
        this.action.state === "WAKING_UP" &&
        this.afterWake !== null &&
        this.afterWake.priority >= 60;
      if (queuedImportantWake && now >= this.action.expiresAt) {
        this.finishAction(now, env, policy);
        return this.action;
      }
      const importantReaction =
        (this.action.behaviorId.startsWith("reaction:") && this.action.priority >= 60) ||
        queuedImportantWake;
      const externalReaction =
        importantReaction && now < this.action.expiresAt;
      if (!externalReaction && this.action.state !== "FOCUSED") {
        this.enterFocused(now);
      } else if (
        !externalReaction &&
        this.action.state === "FOCUSED" &&
        now >= this.action.expiresAt
      ) {
        this.enterFocused(now);
      }
      return this.action;
    }

    if (this.action.state === "FOCUSED") {
      this.enterIdle(now, env, policy);
    }

    // Reduced motion / quiet hours / DND: cancel roaming and surprises but let
    // already-running subtle expressions finish naturally.
    if (policy.subtleOnly) {
      if (
        this.action.priority < 60 &&
        (this.action.motion.kind !== "none" ||
          this.action.activity === "peek" ||
          this.action.activity === "petting" ||
          this.action.activity === "runaway")
      ) {
        this.enterIdle(now, env, policy);
        return this.action;
      }
    }

    if (now >= this.action.expiresAt) {
      this.finishAction(now, env, policy);
      return this.action;
    }

    return this.action;
  }

  /** Immediately returns to idle/focused (used for drags and setting changes). */
  interrupt(now: number, env: PetEnvironment): PetAction {
    const policy = derivePolicy(env);
    if (policy.focusOnly || !env.settings.enabled) {
      this.enterFocused(now);
    } else {
      this.enterIdle(now, env, policy);
    }
    this.afterWake = null;
    return this.action;
  }

  triggerInteraction(
    now: number,
    env: PetEnvironment,
    kind: PetInteractionKind,
  ): PetAction | null {
    const policy = derivePolicy(env);
    switch (kind) {
      case "click":
        return this.triggerClick(now, env);
      case "double_click":
        return this.triggerDoubleClick(now, env, policy);
      case "pet":
        return this.triggerPetting(now, env, policy);
      case "pet_end":
        return this.triggerPetEnd(now, env, policy);
      case "fast_cursor":
        return this.triggerFastCursor(now, env, policy);
      case "cursor_over":
        return this.triggerCursorOver(now, env, policy);
      default:
        return null;
    }
  }

  triggerReaction(
    now: number,
    env: PetEnvironment,
    reaction: PetReactionRequest,
  ): PetAction | null {
    if (!env.settings.smartReactions || !env.settings.enabled) return null;
    const policy = derivePolicy(env);
    if (policy.subtleOnly && !reaction.important) return null;
    const action: PetAction = {
      state: reaction.state,
      activity: reaction.activity,
      behaviorId: `reaction:${reaction.key}`,
      expression: reaction.expression,
      prop: reaction.prop,
      priority: reaction.priority,
      interruptible: true,
      durationMs: reaction.durationMs,
      startedAt: now,
      expiresAt: now + reaction.durationMs,
      motion:
        env.reducedMotion && reaction.motion?.kind === "dodge"
          ? { kind: "none" }
          : (reaction.motion ?? { kind: "none" }),
      label: reaction.label,
    };
    if (this.action.state === "SLEEPING" && !reaction.important && reaction.priority < 55) {
      return null;
    }
    if (
      !canInterrupt(
        this.action,
        reaction.priority,
        reaction.important,
        now,
      )
    ) {
      return null;
    }
    if (this.action.state === "SLEEPING") {
      this.startWaking(now, action);
      return this.action;
    }
    this.cancelPeekResume();
    this.action = action;
    return this.action;
  }

  private triggerClick(
    now: number,
    env: PetEnvironment,
  ): PetAction | null {
    const action: PetAction = {
      state: "HAPPY",
      activity: "bounce",
      behaviorId: "interaction:click",
      expression: env.reducedMotion ? "happy" : "happy",
      prop: null,
      priority: 55,
      interruptible: true,
      durationMs: env.reducedMotion ? 650 : 900,
      startedAt: now,
      expiresAt: now + (env.reducedMotion ? 650 : 900),
      motion: { kind: "none" },
    };
    if (this.action.state === "SLEEPING") {
      this.startWaking(now, action);
      return this.action;
    }
    if (!canInterrupt(this.action, action.priority, false, now)) {
      return null;
    }
    this.cancelPeekResume();
    this.action = action;
    return this.action;
  }

  private triggerDoubleClick(
    now: number,
    env: PetEnvironment,
    policy: PetPolicy,
  ): PetAction | null {
    const duration = env.reducedMotion ? 1400 : 2200;
    const action: PetAction = {
      state: "EXCITED",
      activity: "celebrate",
      behaviorId: "interaction:double_click",
      expression: "excited",
      prop: "sparks",
      priority: 72,
      interruptible: true,
      durationMs: duration,
      startedAt: now,
      expiresAt: now + duration,
      motion: { kind: "none" },
    };
    if (this.action.state === "SLEEPING" && !policy.focusOnly) {
      this.startWaking(now, action);
      return this.action;
    }
    if (!canInterrupt(this.action, action.priority, true, now)) {
      return null;
    }
    this.cancelPeekResume();
    this.action = action;
    return this.action;
  }

  private triggerPetting(
    now: number,
    env: PetEnvironment,
    policy: PetPolicy,
  ): PetAction | null {
    if (!env.settings.cursorInteraction) return null;
    if (policy.focusOnly || policy.dnd || env.reducedMotion) {
      // In subtle modes a gentle happy acknowledgement is still allowed once
      // per gesture, but no petting loop/squish motion.
      if (!env.settings.cursorInteraction) return null;
    }
    if (!env.settings.cursorInteraction) return null;
    const durationMs = env.reducedMotion ? 700 : 1800;
    const action: PetAction = {
      state: "HAPPY",
      activity: "petting",
      behaviorId: "interaction:pet",
      expression: "petting",
      prop: "heart",
      priority: 56,
      interruptible: true,
      durationMs,
      startedAt: now,
      expiresAt: now + durationMs,
      motion: { kind: "none" },
    };
    if (this.action.state === "SLEEPING") {
      this.startWaking(now, action);
      return this.action;
    }
    if (
      this.action.activity === "petting" ||
      canInterrupt(this.action, action.priority, true, now)
    ) {
      this.cancelPeekResume();
      this.action = action;
      return this.action;
    }
    return null;
  }

  private triggerPetEnd(
    now: number,
    env: PetEnvironment,
    _policy: PetPolicy,
  ): PetAction | null {
    if (this.action.activity !== "petting") return null;
    const duration = env.reducedMotion ? 700 : 1500;
    const action: PetAction = {
      state: "SHY",
      activity: "shy",
      behaviorId: "interaction:pet_end",
      expression: "shy",
      prop: null,
      priority: PET_STATE_SPECS.SHY.priority,
      interruptible: true,
      durationMs: duration,
      startedAt: now,
      expiresAt: now + duration,
      motion: { kind: "none" },
    };
    this.action = action;
    return this.action;
  }

  private triggerFastCursor(
    now: number,
    env: PetEnvironment,
    policy: PetPolicy,
  ): PetAction | null {
    if (!env.settings.cursorInteraction) return null;
    if (!policy.allowCursor) return null;
    const cooldownUntil = this.interactionCooldowns.get("fast_cursor") ?? 0;
    if (now < cooldownUntil) return null;
    if (env.settings.interactionIntensity <= 0) return null;
    const duration = 1050;
    const action: PetAction = {
      state: "SURPRISED",
      activity: "dodge",
      behaviorId: "interaction:fast_cursor",
      expression: "surprised",
      prop: "exclamation",
      priority: PET_STATE_SPECS.SURPRISED.priority,
      interruptible: true,
      durationMs: duration,
      startedAt: now,
      expiresAt: now + duration,
      motion: { kind: "dodge", avoidCursor: true },
    };
    if (!canInterrupt(this.action, action.priority, false, now)) {
      return null;
    }
    this.interactionCooldowns.set(
      "fast_cursor",
      now + Math.round(3500 + 4500 * (1 - env.settings.interactionIntensity)),
    );
    this.cancelPeekResume();
    this.action = action;
    return this.action;
  }

  private triggerCursorOver(
    now: number,
    env: PetEnvironment,
    policy: PetPolicy,
  ): PetAction | null {
    if (!env.settings.cursorInteraction || !policy.allowCursor) return null;
    if (this.action.state !== "IDLE" && this.action.state !== "SITTING") {
      return null;
    }
    const cooldownUntil = this.interactionCooldowns.get("cursor_over") ?? 0;
    if (now < cooldownUntil) return null;
    const duration = 2200;
    const action: PetAction = {
      state: "CURIOUS",
      activity: "look_cursor",
      behaviorId: "interaction:cursor_over",
      expression: "curious",
      prop: null,
      priority: PET_STATE_SPECS.CURIOUS.priority,
      interruptible: true,
      durationMs: duration,
      startedAt: now,
      expiresAt: now + duration,
      motion: { kind: "none" },
    };
    this.interactionCooldowns.set("cursor_over", now + 6500);
    this.action = action;
    return this.action;
  }

  private enterFocused(now: number) {
    const spec = PET_STATE_SPECS.FOCUSED;
    const durationMs = 24000;
    this.cancelPeekResume();
    this.action = {
      state: "FOCUSED",
      activity: "focus",
      behaviorId: "focus",
      expression: spec.expression,
      prop: null,
      priority: spec.priority,
      interruptible: true,
      durationMs,
      startedAt: now,
      expiresAt: now + durationMs,
      motion: { kind: "none" },
    };
  }

  private enterIdle(now: number, env: PetEnvironment, policy: PetPolicy) {
    this.cancelPeekResume();
    this.action = idleAction(now, env, policy, this.rng);
  }

  private finishAction(now: number, env: PetEnvironment, policy: PetPolicy) {
    const previous = this.action;
    if (previous.state === "SLEEPING") {
      this.startWaking(now, null);
      return;
    }
    if (previous.state === "WAKING_UP") {
      const queued = this.afterWake;
      this.afterWake = null;
      const queuedImportant =
        queued && queued.behaviorId.startsWith("reaction:") && queued.priority >= 60;
      if (queued && (!policy.subtleOnly || queuedImportant)) {
        this.action = {
          ...queued,
          startedAt: now,
          expiresAt: now + queued.durationMs,
        };
        return;
      }
      if (policy.focusOnly) {
        this.enterFocused(now);
      } else {
        this.enterIdle(now, env, policy);
      }
      return;
    }
    if (policy.focusOnly) {
      this.enterFocused(now);
      return;
    }
    if (previous.activity === "peek" && this.resumeAfterPeek) {
      this.restoreAfterPeek(now);
      return;
    }
    if (previous.state === "FOCUSED") {
      if (policy.focusOnly) {
        this.enterFocused(now);
      } else {
        this.enterIdle(now, env, policy);
      }
      return;
    }
    if (previous.state === "IDLE") {
      if (policy.subtleOnly || !env.settings.enabled) {
        const spec = PET_STATE_SPECS.IDLE;
        const durationMs = randomRange(this.rng, policy.idleMinMs, policy.idleMaxMs);
        this.action = {
          state: "IDLE",
          activity: "none",
          behaviorId: "idle",
          expression: spec.expression,
          prop: null,
          priority: spec.priority,
          interruptible: true,
          durationMs,
          startedAt: now,
          expiresAt: now + durationMs,
          motion: { kind: "none" },
        };
        return;
      }
      const chosen = this.chooseBehavior(now, env, policy);
      if (!chosen) {
        this.enterIdle(now, env, policy);
      } else {
        this.enterBehavior(now, chosen, policy);
      }
      return;
    }
    // All other states return to a natural idle interval before choosing the
    // next behavior. This avoids continuous non-stop motion.
    this.enterIdle(now, env, policy);
  }

  private startWaking(now: number, afterWake: PetAction | null) {
    const durationMs = 850;
    const spec = PET_STATE_SPECS.WAKING_UP;
    this.afterWake = afterWake;
    this.cancelPeekResume();
    this.action = {
      state: "WAKING_UP",
      activity: "wake",
      behaviorId: "wake",
      expression: spec.expression,
      prop: null,
      priority: spec.priority,
      interruptible: true,
      durationMs,
      startedAt: now,
      expiresAt: now + durationMs,
      motion: { kind: "none" },
    };
  }

  private chooseBehavior(
    now: number,
    env: PetEnvironment,
    policy: PetPolicy,
  ): BehaviorDef | null {
    const candidates = BEHAVIORS.filter((def) => {
      if (!def.requires(env, policy)) return false;
      const cooldown = this.cooldowns.get(def.id) ?? 0;
      return now >= cooldown;
    });
    if (candidates.length === 0) return null;
    const weighted = candidates.map((def) => {
      let weight = def.weight;
      if (def.id === "peek") {
        weight *= 0.4 + 2.4 * env.settings.surpriseFrequency;
      }
      if (policy.lively && (def.state === "WALKING" || def.state === "RUNNING")) {
        weight *= 1.35;
      }
      if (def.id === this.lastBehaviorId && def.id !== "idle") {
        weight *= 0.3;
      }
      return weight;
    });
    const total = weighted.reduce((sum, weight) => sum + weight, 0);
    if (total <= 0) return null;
    let roll = Math.min(0.999999, Math.max(0, this.rng())) * total;
    let index = 0;
    for (; index < candidates.length; index += 1) {
      roll -= weighted[index] ?? 0;
      if (roll < 0) break;
    }
    return candidates[Math.min(index, candidates.length - 1)] ?? null;
  }

  private enterBehavior(
    now: number,
    def: BehaviorDef,
    policy: PetPolicy,
  ) {
    const spec = PET_STATE_SPECS[def.state];
    const durationMs = randomRange(this.rng, def.minMs, def.maxMs);
    let state = def.state;
    let activity = def.activity;
    let expression = def.expression;
    let prop = def.prop;
    let motion: PetMotionIntent = { ...def.motion };
    let peekEdge: PeekEdge | undefined;
    let peekStyle: PeekStyle | undefined;

    if (def.id === "peek") {
      // Capture where we were so the peek can return to the prior activity.
      this.resumeAfterPeek =
        this.action.activity === "peek"
          ? this.resumeAfterPeek
          : {
              ...this.action,
              durationMs: Math.max(1800, Math.min(this.action.durationMs, 4000)),
            };
      const edgePool = PEEK_EDGES.filter((edge) => edge !== this.lastPeekEdge);
      peekEdge =
        edgePool[
          Math.min(
            edgePool.length - 1,
            Math.floor(Math.min(1, Math.max(0, this.rng())) * edgePool.length),
          )
        ] ?? "top";
      const stylePool = PEEK_STYLES.filter(
        (style) => style !== this.lastPeekStyle,
      );
      peekStyle =
        stylePool[
          Math.min(
            stylePool.length - 1,
            Math.floor(
              Math.min(1, Math.max(0, this.rng())) * stylePool.length,
            ),
          )
        ] ?? "eyes";
      this.lastPeekEdge = peekEdge;
      this.lastPeekStyle = peekStyle;
      if (peekStyle === "wave") {
        state = "HAPPY";
        activity = "peek";
        expression = "happy";
        prop = null;
      } else if (peekStyle === "antenna") {
        state = "PLAYFUL";
        activity = "peek";
        expression = "playful";
        prop = null;
      } else {
        state = "CURIOUS";
        activity = "peek";
        expression = "curious";
        prop = null;
      }
      motion = { kind: "peek", edge: peekEdge, peekStyle };
    }

    if (def.id === "run") {
      motion = { kind: "run" };
    }
    if (def.id === "favorite_spot") {
      motion = { kind: "favorite" };
    }
    if (def.id === "approach_cursor") {
      motion = { kind: "approach", targetCursor: true };
    }
    if (def.id === "greeting" && policy.lively) {
      activity = "greeting";
    }

    this.cooldowns.set(def.id, now + def.cooldownMs);
    this.lastBehaviorId = def.id;
    this.action = {
      state,
      activity,
      behaviorId: def.id,
      expression,
      prop,
      priority: spec.priority,
      interruptible: spec.interruptible,
      durationMs,
      startedAt: now,
      expiresAt: now + durationMs,
      motion,
      peekEdge,
      peekStyle,
    };
  }

  private restoreAfterPeek(now: number) {
    const resume = this.resumeAfterPeek;
    this.resumeAfterPeek = null;
    if (!resume) return;
    const durationMs = Math.max(1600, Math.min(resume.durationMs, 3500));
    this.action = {
      ...resume,
      startedAt: now,
      expiresAt: now + durationMs,
      durationMs,
    };
  }

  private cancelPeekResume() {
    this.resumeAfterPeek = null;
  }
}
