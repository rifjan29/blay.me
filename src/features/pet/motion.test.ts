import { describe, expect, it } from "vitest";
import type { MonitorDto } from "../../lib/ipc/types";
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
} from "./motion";

const PRIMARY: MonitorDto = {
  name: "eDP-1",
  x: 0,
  y: 0,
  width: 1920,
  height: 1080,
  scaleFactor: 1,
  isPrimary: true,
};

const LEFT: MonitorDto = {
  name: "HDMI-1",
  x: -2560,
  y: -200,
  width: 2560,
  height: 1440,
  scaleFactor: 1.5,
  isPrimary: false,
};

const RIGHT: MonitorDto = {
  name: "DP-1",
  x: 1920,
  y: 0,
  width: 1920,
  height: 1080,
  scaleFactor: 2,
  isPrimary: false,
};

const MONITORS = [LEFT, PRIMARY, RIGHT];

describe("pet motion geometry", () => {
  it("selects monitors by center, containing point, then primary fallback", () => {
    expect(primaryMonitor(MONITORS)).toBe(PRIMARY);
    expect(monitorForRect(MONITORS, 1900, 100, 128, 128)).toBe(RIGHT);
    expect(monitorForRect(MONITORS, -1200, 200, 128, 128)).toBe(LEFT);
    expect(monitorForRect(MONITORS, 99999, 99999, 128, 128)).toBe(PRIMARY);
    expect(monitorForRect([], 0, 0, 128, 128)).toBeNull();
  });

  it("clamps normal roaming fully inside the chosen monitor", () => {
    const clamped = clampPetRect(-2600, -250, 128, 128, MONITORS, false, 18, 1);
    expect(clamped).toMatchObject({
      x: LEFT.x,
      y: LEFT.y,
      clampedX: true,
      clampedY: true,
      monitorName: "HDMI-1",
      scaleFactor: 1.5,
    });

    const right = clampPetRect(3750, 990, 128, 128, MONITORS, false, 18, 1);
    expect(right).toMatchObject({
      x: RIGHT.x + RIGHT.width - 128,
      y: RIGHT.y + RIGHT.height - 128,
      monitorName: "DP-1",
    });

    const inside = clampPetRect(800, 500, 128, 128, MONITORS, false, 18, 1);
    expect(inside).toMatchObject({
      x: 800,
      y: 500,
      clampedX: false,
      clampedY: false,
    });
  });

  it("allows partial edge peeks while keeping a visible sliver on-screen", () => {
    const clamped = clampPetRect(-500, 200, 128, 128, [PRIMARY], true, 18, 1);
    expect(clamped.x).toBe(-128 + 18);
    expect(clamped.clampedX).toBe(true);
    // Still fully inside vertically.
    expect(clamped.y).toBe(200);

    const bottom = clampPetRect(400, 5000, 128, 128, [PRIMARY], true, 18, 1);
    expect(bottom.y).toBe(PRIMARY.height - 18);
    expect(bottom.clampedY).toBe(true);
  });

  it("derives default and favorite positions near primary corners", () => {
    const size = 128;
    const scale = 1;
    const def = defaultPetPosition([PRIMARY], size, size, scale);
    expect(def.x).toBe(1920 - size - 32);
    expect(def.y).toBe(1080 - size - 32);
    const fav = favoritePetPosition([PRIMARY], size, size, scale);
    expect(fav.x).toBe(48);
    expect(fav.y).toBe(1080 - size - 48);
    expect(defaultPetPosition([], size, size, scale)).toEqual({ x: 0, y: 0 });
  });

  it("computes peek targets for each edge", () => {
    const rect = { x: 800, y: 500, width: 128, height: 128 };
    expect(peekTarget("top", rect, PRIMARY, 128, 128, 20)).toEqual({
      x: 800,
      y: -128 + 20,
    });
    expect(peekTarget("bottom", rect, PRIMARY, 128, 128, 20)).toEqual({
      x: 800,
      y: 1080 - 20,
    });
    expect(peekTarget("left", rect, PRIMARY, 128, 128, 20)).toEqual({
      x: -128 + 20,
      y: 500,
    });
    expect(peekTarget("right", rect, PRIMARY, 128, 128, 20)).toEqual({
      x: 1920 - 20,
      y: 500,
    });
  });

  it("moves toward a target and normalizes cursor look vectors", () => {
    expect(moveToward(0, 0, 100, 0, 30)).toEqual({ x: 30, y: 0, arrived: false });
    expect(moveToward(0, 0, 10, 0, 30)).toEqual({ x: 10, y: 0, arrived: true });
    expect(normalizeCursorLook(200, 50, 100, 100, 50, 50)).toEqual({
      lookX: 1,
      lookY: -1,
    });
    expect(normalizeCursorLook(-200, 400, 100, 100, 50, 50)).toEqual({
      lookX: -1,
      lookY: 1,
    });
  });
});

describe("pet horizontal walk state", () => {
  const bounds = { minX: 0, maxX: 1000 };

  it("accelerates from rest, crosses its segment, and pauses to turn", () => {
    let state = createWalkState(100, bounds, 1, 120);
    expect(state.direction).toBe(1);
    expect(state.targetX).toBe(220);
    let x = state.x;
    let crossed = false;
    for (let i = 0; i < 200; i += 1) {
      const beforeDir = state.direction;
      const beforeX = x;
      state = stepHorizontalWalk(state, 16, {
        maxSpeed: 60,
        accel: 300,
        bounds,
        pauseAtTurnMs: 200,
      });
      expect(state.x).toBeGreaterThanOrEqual(beforeX - 0.001);
      expect(state.x).toBeLessThanOrEqual(bounds.maxX);
      if (state.pauseMs > 0) {
        crossed = true;
        expect(state.direction).toBe(-beforeDir);
        expect(state.vx).toBe(0);
        break;
      }
      x = state.x;
    }
    expect(crossed).toBe(true);
  });

  it("reverses at monitor boundaries and never leaves the bounds", () => {
    let state = createWalkState(9, bounds, -1, 200);
    for (let i = 0; i < 100; i += 1) {
      state = stepHorizontalWalk(state, 50, {
        maxSpeed: 120,
        accel: 600,
        bounds,
        pauseAtTurnMs: 100,
      });
      expect(state.x).toBeGreaterThanOrEqual(bounds.minX);
      expect(state.x).toBeLessThanOrEqual(bounds.maxX);
    }
    expect(state.x).toBeGreaterThanOrEqual(0);

    const reversed = reverseWalkState(
      { ...state, x: 995, vx: 100, direction: 1 },
      995,
      bounds,
    );
    expect(reversed.direction).toBe(-1);
    expect(reversed.vx).toBe(0);
    expect(reversed.targetX).toBeLessThan(995);
    expect(reversed.pauseMs).toBeGreaterThan(0);
  });
});
