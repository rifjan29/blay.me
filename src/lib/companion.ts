/**
 * Local-only desk-companion memory: personal nicknames, organic coworker bond
 * tiers, daily micro-ritual counters (coffee / pats / focus), and time-aware
 * greetings. Zero cloud calls, zero external dependencies.
 */

import type { Language } from "./ipc/types";

export type BondRankId =
  | "intern"
  | "desk_mate"
  | "overtime_partner"
  | "work_bestie"
  | "coffee_cofounder";

export type CheckInMood = "gaspol" | "mumet" | "ngantuk";

export interface CompanionProfile {
  mascotName: string;
  userNickname: string;
  bondPoints: number;
  daysTogether: number;
  lastVisitDate: string;
  coffeeToday: number;
  patsToday: number;
  focusCompletedToday: number;
  lastStatsDate: string;
  lastMood: CheckInMood | null;
}

const STORAGE_KEY = "blay.companion.v1";
const MAX_NAME_LEN = 18;

export function localDateKey(date: Date = new Date()): string {
  const y = date.getFullYear();
  const m = String(date.getMonth() + 1).padStart(2, "0");
  const d = String(date.getDate()).padStart(2, "0");
  return `${y}-${m}-${d}`;
}

export function sanitizeName(raw: string, fallback: string): string {
  const cleaned = raw.trim().replace(/\s+/g, " ").slice(0, MAX_NAME_LEN);
  return cleaned.length > 0 ? cleaned : fallback;
}

export function defaultCompanionProfile(
  today: string = localDateKey(),
): CompanionProfile {
  return {
    mascotName: "Blay",
    userNickname: "Bos",
    bondPoints: 0,
    daysTogether: 1,
    lastVisitDate: today,
    coffeeToday: 0,
    patsToday: 0,
    focusCompletedToday: 0,
    lastStatsDate: today,
    lastMood: null,
  };
}

export function bondRankFor(points: number): BondRankId {
  if (points >= 200) return "coffee_cofounder";
  if (points >= 100) return "work_bestie";
  if (points >= 45) return "overtime_partner";
  if (points >= 15) return "desk_mate";
  return "intern";
}

export function loadCompanionProfile(
  now: Date = new Date(),
): CompanionProfile {
  const today = localDateKey(now);
  const fallback = defaultCompanionProfile(today);
  if (typeof window === "undefined") return fallback;

  try {
    const raw = window.localStorage.getItem(STORAGE_KEY);
    if (!raw) {
      saveCompanionProfile(fallback);
      return fallback;
    }
    const parsed = JSON.parse(raw) as Partial<CompanionProfile>;
    let profile: CompanionProfile = {
      mascotName: sanitizeName(String(parsed.mascotName ?? ""), "Blay"),
      userNickname: sanitizeName(String(parsed.userNickname ?? ""), "Bos"),
      bondPoints:
        typeof parsed.bondPoints === "number" &&
        Number.isFinite(parsed.bondPoints) &&
        parsed.bondPoints >= 0
          ? Math.floor(parsed.bondPoints)
          : 0,
      daysTogether:
        typeof parsed.daysTogether === "number" &&
        Number.isFinite(parsed.daysTogether) &&
        parsed.daysTogether >= 1
          ? Math.floor(parsed.daysTogether)
          : 1,
      lastVisitDate:
        typeof parsed.lastVisitDate === "string" && parsed.lastVisitDate
          ? parsed.lastVisitDate
          : today,
      coffeeToday:
        typeof parsed.coffeeToday === "number" && parsed.coffeeToday >= 0
          ? Math.floor(parsed.coffeeToday)
          : 0,
      patsToday:
        typeof parsed.patsToday === "number" && parsed.patsToday >= 0
          ? Math.floor(parsed.patsToday)
          : 0,
      focusCompletedToday:
        typeof parsed.focusCompletedToday === "number" &&
        parsed.focusCompletedToday >= 0
          ? Math.floor(parsed.focusCompletedToday)
          : 0,
      lastStatsDate:
        typeof parsed.lastStatsDate === "string" && parsed.lastStatsDate
          ? parsed.lastStatsDate
          : today,
      lastMood:
        parsed.lastMood === "gaspol" ||
        parsed.lastMood === "mumet" ||
        parsed.lastMood === "ngantuk"
          ? parsed.lastMood
          : null,
    };

    if (profile.lastVisitDate !== today) {
      profile = {
        ...profile,
        daysTogether: profile.daysTogether + 1,
        bondPoints: profile.bondPoints + 4,
        lastVisitDate: today,
      };
    }
    if (profile.lastStatsDate !== today) {
      profile = {
        ...profile,
        coffeeToday: 0,
        patsToday: 0,
        focusCompletedToday: 0,
        lastStatsDate: today,
        lastMood: null,
      };
    }
    saveCompanionProfile(profile);
    return profile;
  } catch {
    return fallback;
  }
}

export function saveCompanionProfile(profile: CompanionProfile): void {
  if (typeof window === "undefined") return;
  try {
    window.localStorage.setItem(STORAGE_KEY, JSON.stringify(profile));
  } catch {
    /* Ignore storage write restrictions. */
  }
}

export function awardBond(
  profile: CompanionProfile,
  delta: number,
  patch: Partial<CompanionProfile> = {},
): { next: CompanionProfile; rankedUp: boolean; nextRank: BondRankId } {
  const prevRank = bondRankFor(profile.bondPoints);
  const next: CompanionProfile = {
    ...profile,
    ...patch,
    bondPoints: Math.max(0, profile.bondPoints + Math.max(0, delta)),
  };
  const nextRank = bondRankFor(next.bondPoints);
  saveCompanionProfile(next);
  return {
    next,
    rankedUp: nextRank !== prevRank,
    nextRank,
  };
}

export type TimeMoment =
  | "midnight_owl"
  | "late_night"
  | "weekend"
  | "monday_morning"
  | "lunch"
  | "afternoon_slump"
  | "morning"
  | "default";

export function detectTimeMoment(date: Date = new Date()): TimeMoment {
  const hour = date.getHours();
  const day = date.getDay(); // 0 = Sun, 1 = Mon, 6 = Sat

  if (hour >= 0 && hour < 5) return "midnight_owl";
  if (hour >= 22) return "late_night";
  if (day === 0 || day === 6) return "weekend";
  if (day === 1 && hour >= 6 && hour < 11) return "monday_morning";
  if (hour === 12 || (hour === 13 && date.getMinutes() < 30)) return "lunch";
  if (hour >= 15 && hour < 17) return "afternoon_slump";
  if (hour >= 5 && hour < 10) return "morning";
  return "default";
}

export function contextualGreeting(
  moment: TimeMoment,
  mascotName: string,
  nickname: string,
  language: Language,
): string | null {
  if (moment === "default") return null;

  if (language === "en") {
    switch (moment) {
      case "midnight_owl":
        return `Blayyy, ${nickname}! Past midnight—are we shipping code or plotting revenge?`;
      case "late_night":
        return `Still up, ${nickname}? ${mascotName} is awake too, but maybe call it a night soon.`;
      case "weekend":
        return `Working on the weekend, ${nickname}? HR isn't even watching, you know.`;
      case "monday_morning":
        return `Monday again, ${nickname}. Deep breath—${mascotName} isn't emotionally ready either.`;
      case "lunch":
        return `Lunch o'clock, ${nickname}! Laptops can't eat real food, so please go eat.`;
      case "afternoon_slump":
        return `3 PM slump hitting, ${nickname}? Sip some water before your brain lags.`;
      case "morning":
        return `Morning, ${nickname}! ${mascotName} clocked in early—coffee first, panic later.`;
    }
  }

  switch (moment) {
    case "midnight_owl":
      return `Blayyy, ${nickname}! Jam segini masih buka layar—ini ngoding apa balas dendam?`;
    case "late_night":
      return `Masih lembur, ${nickname}? ${mascotName} temenin sih, tapi jangan lupa tidur ya.`;
    case "weekend":
      return `Hari libur masih buka laptop, ${nickname}? HRD nggak lihat lho, santai dikit.`;
    case "monday_morning":
      return `Senin lagi, ${nickname}. Tenang, ${mascotName} juga belum siap mental kok.`;
    case "lunch":
      return `Udah jam makan siang, ${nickname}! Laptop nggak bisa makan nasi padang, tapi lu bisa.`;
    case "afternoon_slump":
      return `Sore rawan ngantuk nih, ${nickname}. Minum air dulu biar otak nggak ikut buffering.`;
    case "morning":
      return `Pagi, ${nickname}! ${mascotName} udah absen duluan—ngopi dulu, panik belakangan.`;
  }
}
