import { describe, expect, it } from "vitest";
import type { CompanionAlertEvent } from "../../lib/ipc/types";
import { DEFAULT_WELLBEING, SAMPLE_TELEMETRY } from "../../test/fixtures";
import {
  SmartReactionTracker,
  extractTelemetrySample,
  mapCompanionAlert,
  type TelemetrySample,
} from "./reactions";

const sample = (overrides: Partial<TelemetrySample> = {}): TelemetrySample => ({
  cpuPct: 20,
  ramPct: 40,
  batteryPct: 80,
  batteryCharging: false,
  ...overrides,
});

describe("pet smart reactions", () => {
  it("extracts normalized telemetry and tolerates unavailable metrics", () => {
    const extracted = extractTelemetrySample(SAMPLE_TELEMETRY);
    expect(extracted.cpuPct).toBe(37.5);
    expect(extracted.ramPct).toBeCloseTo(50, 1);
    expect(extracted.batteryPct).toBeNull();
    expect(extracted.batteryCharging).toBe(false);

    const unavailable = structuredClone(SAMPLE_TELEMETRY);
    unavailable.snapshot.cpu = {
      usagePct: { status: "unavailable", value: "permission_denied" },
      frequencyMhz: { status: "unavailable", value: "permission_denied" },
    };
    const missing = extractTelemetrySample(unavailable as never);
    expect(missing.cpuPct).toBeNull();
    expect(extractTelemetrySample(null)).toEqual({
      cpuPct: null,
      ramPct: null,
      batteryPct: null,
      batteryCharging: false,
    });
  });

  it("requires two high CPU samples, enforces cooldown, and recovers to normal", () => {
    const tracker = new SmartReactionTracker();
    const t = 1_000_000;
    expect(tracker.evaluateTelemetry(t, sample({ cpuPct: 92 }))).toBeNull();
    const concerned = tracker.evaluateTelemetry(t + 1000, sample({ cpuPct: 91 }));
    expect(concerned?.key).toBe("high_cpu");
    expect(concerned?.state).toBe("CONCERNED");
    expect(concerned?.important).toBe(false);

    // Still high, but cooldown prevents constant reactions.
    expect(
      tracker.evaluateTelemetry(t + 10_000, sample({ cpuPct: 95 })),
    ).toBeNull();

    const normal = tracker.evaluateTelemetry(
      t + 100_000,
      sample({ cpuPct: 25, ramPct: 40 }),
    );
    expect(normal?.key).toBe("system_normal");
    expect(normal?.state).toBe("RELAXED");
  });

  it("reacts to high RAM and low battery without charging triggers", () => {
    const tracker = new SmartReactionTracker();
    const t = 2_000_000;
    tracker.evaluateTelemetry(t, sample({ ramPct: 92 }));
    const ram = tracker.evaluateTelemetry(t + 1000, sample({ ramPct: 93 }));
    expect(ram?.key).toBe("high_ram");
    expect(ram?.expression).toBe("high_ram");

    const batteryTracker = new SmartReactionTracker();
    expect(
      batteryTracker.evaluateTelemetry(
        t,
        sample({ batteryPct: 10, batteryCharging: true }),
      ),
    ).toBeNull();
    expect(
      batteryTracker.evaluateTelemetry(
        t + 1000,
        sample({ batteryPct: 10, batteryCharging: true }),
      ),
    ).toBeNull();

    batteryTracker.evaluateTelemetry(t + 2000, sample({ batteryPct: 12 }));
    const low = batteryTracker.evaluateTelemetry(
      t + 3000,
      sample({ batteryPct: 9 }),
    );
    expect(low?.key).toBe("low_battery");
    expect(low?.prop).toBe("battery");
  });

  it("greets rain with an umbrella and cools down repeated weather reactions", () => {
    const tracker = new SmartReactionTracker();
    const t = 3_000_000;
    const rain = tracker.evaluateEnvironment(t, { raining: true });
    expect(rain?.key).toBe("rainy");
    expect(rain?.expression).toBe("rainy");
    expect(rain?.prop).toBe("umbrella");
    expect(tracker.evaluateEnvironment(t + 1000, { raining: true })).toBeNull();
  });

  it("detects focus completion and break reminders with edge detection", () => {
    const tracker = new SmartReactionTracker();
    const t = 4_000_000;
    // Prime with focus active so startup is not treated as completion.
    expect(
      tracker.evaluateWellbeing(t, {
        ...DEFAULT_WELLBEING,
        focus: { active: true, startedAt: 1, activeSeconds: 60 },
      }),
    ).toBeNull();

    const focusDone = tracker.evaluateWellbeing(t + 5000, {
      ...DEFAULT_WELLBEING,
      focus: { active: false, startedAt: 0, activeSeconds: 0 },
    });
    expect(focusDone?.key).toBe("focus_complete");
    expect(focusDone?.important).toBe(true);
    expect(focusDone?.state).toBe("EXCITED");

    expect(
      tracker.evaluateWellbeing(t + 10_000, {
        ...DEFAULT_WELLBEING,
        breakSchedule: {
          ...DEFAULT_WELLBEING.breakSchedule,
          reminderPending: true,
        },
      })?.key,
    ).toBe("break");
    // Still pending is not a new rising edge.
    expect(
      tracker.evaluateWellbeing(t + 11_000, {
        ...DEFAULT_WELLBEING,
        breakSchedule: {
          ...DEFAULT_WELLBEING.breakSchedule,
          reminderPending: true,
        },
      }),
    ).toBeNull();
  });

  it("maps companion alerts and applies per-kind alert cooldowns", () => {
    const alert: CompanionAlertEvent = {
      ruleId: "focus-done",
      kind: "focus",
      priority: "important",
      mood: "celebrating",
      title: "Focus complete",
      body: "Take a break",
      targetTab: "focus",
      withSound: true,
      playAzan: false,
      createdAt: 1,
    };
    const mapped = mapCompanionAlert(alert);
    expect(mapped.state).toBe("EXCITED");
    expect(mapped.activity).toBe("focus_complete");
    expect(mapped.important).toBe(true);

    const tracker = new SmartReactionTracker();
    const t = 5_000_000;
    expect(tracker.evaluateAlert(t, alert)?.key).toBe("alert:focus:focus-done");
    expect(tracker.evaluateAlert(t + 100, alert)).toBeNull();
  });

  it("celebrates new companion focus cycles without celebrating startup state", () => {
    const tracker = new SmartReactionTracker();
    const t = 6_000_000;
    expect(
      tracker.evaluateCompanion(t, {
        completedCycles: 2,
        weatherRainingNow: false,
      }),
    ).toBeNull();
    const done = tracker.evaluateCompanion(t + 5000, {
      completedCycles: 3,
      weatherRainingNow: false,
    });
    expect(done?.key).toBe("focus_complete");
    expect(done?.important).toBe(true);
  });
});
