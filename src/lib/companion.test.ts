import { beforeEach, describe, expect, it } from "vitest";
import {
  awardBond,
  bondRankFor,
  contextualGreeting,
  detectTimeMoment,
  loadCompanionProfile,
  localDateKey,
  sanitizeName,
} from "./companion";

describe("companion memory", () => {
  beforeEach(() => {
    window.localStorage.clear();
  });

  it("initializes default nicknames and increments daysTogether on a new local day", () => {
    const day1 = new Date(2026, 11, 21, 10, 0, 0);
    const p1 = loadCompanionProfile(day1);
    expect(p1.mascotName).toBe("Blay");
    expect(p1.userNickname).toBe("Bos");
    expect(p1.daysTogether).toBe(1);
    expect(p1.lastVisitDate).toBe(localDateKey(day1));

    const day2 = new Date(2026, 11, 22, 9, 0, 0);
    const p2 = loadCompanionProfile(day2);
    expect(p2.daysTogether).toBe(2);
    expect(p2.bondPoints).toBe(4);
    expect(p2.coffeeToday).toBe(0);
  });

  it("detects organic coworker bond rank-ups cleanly", () => {
    expect(bondRankFor(0)).toBe("intern");
    expect(bondRankFor(15)).toBe("desk_mate");
    expect(bondRankFor(45)).toBe("overtime_partner");
    expect(bondRankFor(100)).toBe("work_bestie");
    expect(bondRankFor(200)).toBe("coffee_cofounder");

    const base = loadCompanionProfile(new Date(2026, 11, 21, 10, 0, 0));
    const { next, rankedUp, nextRank } = awardBond(base, 16, { coffeeToday: 1 });
    expect(rankedUp).toBe(true);
    expect(nextRank).toBe("desk_mate");
    expect(next.coffeeToday).toBe(1);
  });

  it("detects time-of-day and weekend moments accurately", () => {
    expect(detectTimeMoment(new Date(2026, 11, 21, 1, 30))).toBe("midnight_owl");
    expect(detectTimeMoment(new Date(2026, 11, 21, 22, 15))).toBe("late_night");
    expect(detectTimeMoment(new Date(2026, 11, 20, 11, 0))).toBe("weekend");
    expect(detectTimeMoment(new Date(2026, 11, 21, 8, 30))).toBe("monday_morning");
    expect(detectTimeMoment(new Date(2026, 11, 22, 12, 15))).toBe("lunch");
    expect(detectTimeMoment(new Date(2026, 11, 22, 15, 45))).toBe("afternoon_slump");

    const msgId = contextualGreeting("lunch", "Blay", "Dika", "id");
    expect(msgId).toContain("Dika");
    expect(msgId).toContain("makan siang");

    const msgEn = contextualGreeting("midnight_owl", "Blay", "Dika", "en");
    expect(msgEn).toContain("Blayyy");
    expect(msgEn).toContain("Dika");
  });

  it("sanitizes empty or oversized names safely", () => {
    expect(sanitizeName("   ", "Bos")).toBe("Bos");
    expect(sanitizeName("  Mas   Budi  ", "Bos")).toBe("Mas Budi");
    expect(sanitizeName("A".repeat(40), "Blay")).toHaveLength(18);
  });
});
