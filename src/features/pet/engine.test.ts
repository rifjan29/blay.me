import { describe, expect, it } from "vitest";
import type { DesktopPetSettingsDto } from "../../lib/ipc/types";
import { DEFAULT_SETTINGS } from "../../test/fixtures";
import {
  PET_STATES,
  PET_STATE_SPECS,
  PetBehaviorEngine,
  derivePolicy,
  isQuietHours,
  type PetEnvironment,
  type PetReactionRequest,
} from "./engine";

function makeEnv(
  overrides: Partial<PetEnvironment> = {},
  settingOverrides: Partial<DesktopPetSettingsDto> = {},
): PetEnvironment {
  return {
    settings: { ...DEFAULT_SETTINGS.desktopPet, ...settingOverrides },
    focusMode: false,
    relaxActive: false,
    reducedMotion: false,
    dndActive: false,
    minuteOfDay: 12 * 60,
    visible: true,
    cursorOver: false,
    cursorNear: false,
    ...overrides,
  };
}

const NOW = 1_000_000;

const importantReaction: PetReactionRequest = {
  key: "focus_complete",
  state: "EXCITED",
  activity: "focus_complete",
  expression: "excited",
  prop: "sparks",
  durationMs: 3200,
  priority: 66,
  important: true,
};

const minorReaction: PetReactionRequest = {
  key: "high_cpu",
  state: "CONCERNED",
  activity: "high_cpu",
  expression: "high_cpu",
  prop: "sweat",
  durationMs: 4200,
  priority: 58,
  important: false,
};

describe("pet engine", () => {
  it("defines all 18 central states with priorities, durations, and default poses", () => {
    expect(PET_STATES).toHaveLength(18);
    for (const state of PET_STATES) {
      const spec = PET_STATE_SPECS[state];
      expect(spec).toBeTruthy();
      expect(spec.minDurationMs).toBeGreaterThan(0);
      expect(spec.maxDurationMs).toBeGreaterThanOrEqual(spec.minDurationMs);
      expect(spec.expression).toBeTruthy();
      expect(spec.description.length).toBeGreaterThan(0);
    }
  });

  it("returns to natural idle intervals and selects weighted behaviours", () => {
    const env = makeEnv();
    const engine = new PetBehaviorEngine(NOW, () => 0);
    expect(engine.current.state).toBe("IDLE");
    expect(engine.isMoving()).toBe(false);

    const walking = engine.tick(NOW + 3000, env);
    expect(walking.state).toBe("WALKING");
    expect(walking.activity).toBe("walk");
    expect(walking.motion.kind).toBe("roam");
    expect(engine.isMoving()).toBe(true);

    // Action expires -> a natural idle gap before the next behaviour.
    const idle = engine.tick(walking.expiresAt, env);
    expect(idle.state).toBe("IDLE");
    expect(engine.isMoving()).toBe(false);

    const next = engine.tick(idle.expiresAt, env);
    expect(next.state).not.toBe("IDLE");
  });

  it("walks through sleep -> waking up -> idle", () => {
    const env = makeEnv();
    // Constant 0.4 falls in the sleep slice of the weighted table.
    const engine = new PetBehaviorEngine(NOW, () => 0.4);
    const sleeping = engine.tick(NOW + 3000, env);
    expect(sleeping.state).toBe("SLEEPING");
    expect(sleeping.prop).toBe("zzz");

    const waking = engine.tick(sleeping.expiresAt, env);
    expect(waking.state).toBe("WAKING_UP");
    expect(waking.activity).toBe("wake");

    const idle = engine.tick(waking.expiresAt, env);
    expect(idle.state).toBe("IDLE");
  });

  it("handles click, double-click, petting, and shy recovery", () => {
    const env = makeEnv();
    const engine = new PetBehaviorEngine(NOW, () => 0);
    const walking = engine.tick(NOW + 3000, env);
    expect(walking.state).toBe("WALKING");

    const clicked = engine.triggerInteraction(walking.startedAt + 400, env, "click");
    expect(clicked?.state).toBe("HAPPY");
    expect(clicked?.activity).toBe("bounce");

    const excited = engine.triggerInteraction(
      clicked!.startedAt + 100,
      env,
      "double_click",
    );
    expect(excited?.state).toBe("EXCITED");
    expect(excited?.priority).toBe(72);

    const petting = engine.triggerInteraction(
      excited!.startedAt + 100,
      env,
      "pet",
    );
    expect(petting?.state).toBe("HAPPY");
    expect(petting?.activity).toBe("petting");
    expect(petting?.expression).toBe("petting");

    const shy = engine.triggerInteraction(
      petting!.startedAt + 600,
      env,
      "pet_end",
    );
    expect(shy?.state).toBe("SHY");
    expect(shy?.activity).toBe("shy");
  });

  it("reacts to a fast cursor with a cooldown and respects intensity", () => {
    const env = makeEnv({ cursorNear: true });
    const engine = new PetBehaviorEngine(NOW, () => 0);
    const surprised = engine.triggerInteraction(NOW + 100, env, "fast_cursor");
    expect(surprised?.state).toBe("SURPRISED");
    expect(surprised?.motion.kind).toBe("dodge");

    const repeated = engine.triggerInteraction(NOW + 500, env, "fast_cursor");
    expect(repeated).toBeNull();

    const calmEnv = makeEnv(
      { cursorNear: true },
      { interactionIntensity: 0 },
    );
    const calmEngine = new PetBehaviorEngine(NOW, () => 0);
    expect(
      calmEngine.triggerInteraction(NOW + 100, calmEnv, "fast_cursor"),
    ).toBeNull();
  });

  it("enters focused idle in Focus mode but still allows important reactions", () => {
    const env = makeEnv({ focusMode: true });
    const engine = new PetBehaviorEngine(NOW, () => 0.9);
    const focused = engine.tick(NOW + 100, env);
    expect(focused.state).toBe("FOCUSED");
    expect(engine.isMoving()).toBe(false);

    expect(engine.triggerReaction(NOW + 200, env, minorReaction)).toBeNull();

    const important = engine.triggerReaction(NOW + 300, env, importantReaction);
    expect(important?.state).toBe("EXCITED");
    expect(important?.activity).toBe("focus_complete");

    const stillImportant = engine.tick(NOW + 1000, env);
    expect(stillImportant.state).toBe("EXCITED");

    const backToFocus = engine.tick(important!.expiresAt, env);
    expect(backToFocus.state).toBe("FOCUSED");
  });

  it("suppresses roaming, surprises, and random behaviours under DND, quiet hours, and reduced motion", () => {
    const base = makeEnv();
    expect(derivePolicy(base).allowRoaming).toBe(true);
    expect(derivePolicy(base).allowSurprises).toBe(true);

    for (const env of [
      makeEnv({ dndActive: true }),
      makeEnv({ reducedMotion: true }),
      makeEnv({ minuteOfDay: 23 * 60 }, {
        quietHoursEnabled: true,
        quietHoursStartMin: 22 * 60,
        quietHoursEndMin: 7 * 60,
      }),
    ]) {
      const policy = derivePolicy(env);
      expect(policy.subtleOnly).toBe(true);
      expect(policy.allowRoaming).toBe(false);
      expect(policy.allowSurprises).toBe(false);
      expect(policy.allowRandom).toBe(false);
      const engine = new PetBehaviorEngine(NOW, () => 0.9);
      const action = engine.tick(NOW + 3000, env);
      expect(action.state).toBe("IDLE");
    }

    expect(
      isQuietHours(
        { ...base.settings, quietHoursEnabled: true, quietHoursStartMin: 1320, quietHoursEndMin: 420 },
        23 * 60 + 30,
      ),
    ).toBe(true);
    expect(
      isQuietHours(
        { ...base.settings, quietHoursEnabled: true, quietHoursStartMin: 1320, quietHoursEndMin: 420 },
        6 * 60 + 59,
      ),
    ).toBe(true);
    expect(
      isQuietHours(
        { ...base.settings, quietHoursEnabled: true, quietHoursStartMin: 1320, quietHoursEndMin: 420 },
        7 * 60,
      ),
    ).toBe(false);
    expect(
      isQuietHours(
        { ...base.settings, quietHoursEnabled: true, quietHoursStartMin: 1320, quietHoursEndMin: 420 },
        15 * 60,
      ),
    ).toBe(false);
  });

  it("allows important reactions through subtle modes and wakes a sleeping pet", () => {
    const focusEnv = makeEnv({ focusMode: true });
    const engine = new PetBehaviorEngine(NOW, () => 0.9);
    engine.tick(NOW + 100, focusEnv);
    const reaction = engine.triggerReaction(NOW + 200, focusEnv, importantReaction);
    expect(reaction?.state).toBe("EXCITED");

    const dndEnv = makeEnv({ dndActive: true });
    const sleepEngine = new PetBehaviorEngine(NOW, () => 0.4);
    // DND prevents roaming; use a normal env to enter sleep, then flip DND on.
    const sleeping = sleepEngine.tick(NOW + 3000, makeEnv());
    expect(sleeping.state).toBe("SLEEPING");
    expect(sleepEngine.triggerReaction(NOW + 4000, dndEnv, minorReaction)).toBeNull();
    // Low-priority reactions can wake via click even while asleep.
    expect(sleepEngine.triggerInteraction(NOW + 5000, makeEnv(), "click")?.state).toBe(
      "WAKING_UP",
    );
  });

  it("peeks from non-repeating edges/styles and resumes the prior activity", () => {
    const env = makeEnv(
      {},
      {
        freeRoaming: false,
        randomBehaviors: false,
        cursorInteraction: false,
        screenEdgeSurprises: true,
        surpriseFrequency: 0.25,
      },
    );
    const engine = new PetBehaviorEngine(NOW, () => 0.9);
    const first = engine.tick(NOW + 3000, env);
    expect(first.activity).toBe("peek");
    expect(first.motion.kind).toBe("peek");
    expect(first.peekEdge).toBe("bottom");
    expect(first.peekStyle).toBe("wave");
    expect(first.state).toBe("HAPPY");

    const resumed = engine.tick(first.expiresAt, env);
    expect(resumed.state).toBe("IDLE");
    expect(resumed.activity).toBe("none");

    // Advance past cooldown with idle gaps until a second peek is selected.
    let t = first.expiresAt + 3000;
    let next = engine.tick(t, env);
    let guard = 0;
    while (next.activity !== "peek" && guard < 10) {
      t = next.expiresAt;
      next = engine.tick(t, env);
      guard += 1;
    }
    expect(next.activity).toBe("peek");
    expect(next.peekEdge).not.toBe(first.peekEdge);
    expect(next.peekStyle).not.toBe(first.peekStyle);
    expect(next.peekEdge).toBe("right");
    expect(next.peekStyle).toBe("antenna");
    expect(next.state).toBe("PLAYFUL");
  });

  it("interrupts to idle or focused and applies petting in reduced motion without motion loops", () => {
    const env = makeEnv({ reducedMotion: true });
    const engine = new PetBehaviorEngine(NOW, () => 0.9);
    const idle = engine.interrupt(NOW + 3000, env);
    expect(idle.state).toBe("IDLE");

    const petting = engine.triggerInteraction(NOW + 3100, env, "pet");
    expect(petting?.state).toBe("HAPPY");
    expect(petting?.activity).toBe("petting");
    expect(petting?.durationMs).toBe(700);
    expect(engine.isMoving()).toBe(false);

    const focused = engine.interrupt(NOW + 3200, makeEnv({ focusMode: true }));
    expect(focused.state).toBe("FOCUSED");
  });
});
