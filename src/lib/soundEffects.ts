/**
 * Offline desktop voice-pack + subtle UI chime player using Web Audio API.
 *
 * - Plays embedded studio-clear chill male voice clips (ID & EN) fetched over
 *   local Tauri IPC (`get_voice_clip`) and decoded via `AudioContext.decodeAudioData`.
 * - Zero `<audio>` elements, zero browser HTTP APIs, zero network access at runtime
 *   (keeps CSP `media-src 'none'` and security contracts 100% intact).
 * - Decoded buffers are cached lazily in memory; any active voice stops cleanly
 *   before a new line starts or immediately when muted (meeting-safe).
 * - Falls back gracefully to gentle Web Audio chimes in non-Tauri previews.
 */

import type { MascotReaction } from "../components/ui/BlayMascot3D";
import {
  fetchVoiceClip,
  isTauriRuntime,
  type VoiceClipId,
} from "./ipc/commands";
import type { Language } from "./ipc/types";

export type SoundCue =
  | MascotReaction
  | "blay_greet"
  | "welcome_back"
  | "coffee"
  | "pat"
  | "charger"
  | "mood_gas"
  | "mood_dizzy"
  | "mood_sleepy"
  | "breathe_in"
  | "breathe_out"
  | "focus_done"
  | "level_up"
  | "focus_start"
  | "focus_stop"
  | "alert"
  | "prayer_azan";

const STORAGE_KEY = "blay.sound.sfxEnabled";
const ALERT_COOLDOWN_MS = 5 * 60 * 1000;
const VOICE_GAIN = 0.92;
const CHIME_GAIN = 0.24;

type AudioContextCtor = new () => AudioContext;

function resolveAudioContextCtor(): AudioContextCtor | null {
  if (typeof window === "undefined") return null;
  const scoped = window as typeof window & {
    webkitAudioContext?: AudioContextCtor;
  };
  return window.AudioContext ?? scoped.webkitAudioContext ?? null;
}

export function loadSoundEnabled(): boolean {
  if (typeof window === "undefined") return true;
  try {
    const raw = window.localStorage.getItem(STORAGE_KEY);
    if (raw === "false") return false;
    if (raw === "true") return true;
  } catch {
    /* Private or sandboxed storage falls back to default ON. */
  }
  return true;
}

export function saveSoundEnabled(enabled: boolean): void {
  if (typeof window === "undefined") return;
  try {
    window.localStorage.setItem(STORAGE_KEY, enabled ? "true" : "false");
  } catch {
    /* Ignore storage write restrictions. */
  }
}

/** Maps conversational cues to embedded human male voice clips. */
const VOICE_CLIP_FOR_CUE: Partial<Record<SoundCue, VoiceClipId>> = {
  blay_greet: "blay_greet",
  wink: "blay_greet",
  welcome_back: "welcome_back",
  coffee: "coffee",
  pat: "pat",
  love: "pat",
  celebrate: "poke_happy",
  annoyed: "poke_annoyed",
  charger: "charger_in",
  mood_gas: "mood_gaspol",
  cool: "mood_gaspol",
  mood_dizzy: "mood_mumet",
  mood_sleepy: "mood_ngantuk",
  breathe_in: "breathe_in",
  breathe_out: "breathe_out",
  focus_done: "focus_done",
  level_up: "focus_done",
  alert: "break_alert",
};

interface ChimeStep {
  type: OscillatorType;
  fromHz: number;
  toHz?: number;
  startOffsetSec: number;
  durationSec: number;
  gain: number;
}

const CHIME_RECIPES: Record<
  "up" | "down" | "warm" | "alert" | "azan",
  ReadonlyArray<ChimeStep>
> = {
  up: [
    { type: "sine", fromHz: 523.25, startOffsetSec: 0, durationSec: 0.14, gain: 0.65 },
    { type: "sine", fromHz: 783.99, startOffsetSec: 0.12, durationSec: 0.22, gain: 0.6 },
  ],
  down: [
    { type: "sine", fromHz: 659.25, startOffsetSec: 0, durationSec: 0.14, gain: 0.6 },
    { type: "sine", fromHz: 440.0, startOffsetSec: 0.12, durationSec: 0.22, gain: 0.55 },
  ],
  warm: [
    { type: "triangle", fromHz: 440.0, toHz: 587.33, startOffsetSec: 0, durationSec: 0.16, gain: 0.55 },
    { type: "sine", fromHz: 659.25, startOffsetSec: 0.12, durationSec: 0.22, gain: 0.5 },
  ],
  alert: [
    { type: "sine", fromHz: 659.25, startOffsetSec: 0, durationSec: 0.16, gain: 0.55 },
    { type: "sine", fromHz: 523.25, startOffsetSec: 0.18, durationSec: 0.24, gain: 0.5 },
  ],
  azan: [
    { type: "sine", fromHz: 392.0, startOffsetSec: 0, durationSec: 0.35, gain: 0.5 },
    { type: "sine", fromHz: 440.0, startOffsetSec: 0.34, durationSec: 0.42, gain: 0.55 },
    { type: "sine", fromHz: 523.25, startOffsetSec: 0.74, durationSec: 0.55, gain: 0.5 },
    { type: "sine", fromHz: 440.0, startOffsetSec: 1.28, durationSec: 0.65, gain: 0.45 },
  ],
};

function fallbackChimeFor(cue: SoundCue): keyof typeof CHIME_RECIPES {
  switch (cue) {
    case "prayer_azan":
      return "azan";
    case "focus_stop":
    case "breathe_out":
    case "mood_dizzy":
    case "mood_sleepy":
    case "annoyed":
      return "down";
    case "alert":
      return "alert";
    case "pat":
    case "love":
    case "coffee":
      return "warm";
    default:
      return "up";
  }
}

class SoundEffectsController {
  private context: AudioContext | null = null;
  private enabled: boolean = loadSoundEnabled();
  private language: Language = "id";
  private lastAlertAt = 0;
  private bufferCache = new Map<string, AudioBuffer>();
  private activeVoice: AudioBufferSourceNode | null = null;
  private playToken = 0;

  isEnabled(): boolean {
    return this.enabled;
  }

  setLanguage(language: Language): void {
    this.language = language;
  }

  setEnabled(next: boolean): void {
    this.enabled = next;
    saveSoundEnabled(next);
    if (!next) {
      this.stopVoice();
    }
  }

  stopVoice(): void {
    this.playToken += 1;
    const current = this.activeVoice;
    this.activeVoice = null;
    if (current) {
      try {
        current.stop();
      } catch {
        /* Already stopped. */
      }
      try {
        current.disconnect();
      } catch {
        /* Already disconnected. */
      }
    }
  }

  /** Plays an embedded chill male voice clip (or soft UI chime) if unmuted. */
  play(cue: SoundCue, languageOverride?: Language): boolean {
    if (!this.enabled) return false;
    if (cue === "alert") {
      const now = Date.now();
      if (now - this.lastAlertAt < ALERT_COOLDOWN_MS) return false;
      this.lastAlertAt = now;
    }

    const context = this.ensureContext();
    if (!context) return false;

    if (context.state === "suspended") {
      void context.resume().catch(() => {
        /* Autoplay policy may block alerts prior to user interaction. */
      });
      if (cue === "alert") {
        return false;
      }
    }

    const clipId = VOICE_CLIP_FOR_CUE[cue];
    const lang = languageOverride ?? this.language;
    if (
      clipId &&
      isTauriRuntime() &&
      typeof context.decodeAudioData === "function"
    ) {
      this.stopVoice();
      const token = this.playToken;
      void this.playVoiceClip(context, lang, clipId, cue, token);
      return true;
    }

    this.playChime(context, fallbackChimeFor(cue));
    return true;
  }

  private async playVoiceClip(
    context: AudioContext,
    language: Language,
    clipId: VoiceClipId,
    fallbackCue: SoundCue,
    token: number,
  ): Promise<void> {
    const cacheKey = `${language}:${clipId}`;
    try {
      let decoded = this.bufferCache.get(cacheKey);
      if (!decoded) {
        const raw = await fetchVoiceClip(language, clipId);
        if (token !== this.playToken || !this.enabled) return;
        const copy = raw instanceof ArrayBuffer ? raw.slice(0) : new Uint8Array(raw).buffer;
        decoded = await context.decodeAudioData(copy);
        this.bufferCache.set(cacheKey, decoded);
      }

      if (token !== this.playToken || !this.enabled) return;
      if (context.state === "suspended") {
        await context.resume();
      }
      if (token !== this.playToken || !this.enabled) return;

      const source = context.createBufferSource();
      source.buffer = decoded;
      const gain = context.createGain();
      gain.gain.setValueAtTime(VOICE_GAIN, context.currentTime);
      source.connect(gain);
      gain.connect(context.destination);

      this.activeVoice = source;
      source.onended = () => {
        if (this.activeVoice === source) {
          this.activeVoice = null;
        }
        try {
          source.disconnect();
          gain.disconnect();
        } catch {
          /* Already disconnected. */
        }
      };
      source.start(0);
    } catch {
      if (token === this.playToken && this.enabled) {
        this.playChime(context, fallbackChimeFor(fallbackCue));
      }
    }
  }

  private playChime(
    context: AudioContext,
    kind: keyof typeof CHIME_RECIPES,
  ): void {
    const recipe = CHIME_RECIPES[kind];
    const now = context.currentTime;
    const master = context.createGain();
    master.gain.setValueAtTime(CHIME_GAIN, now);
    master.connect(context.destination);

    let maxEnd = now;
    for (const step of recipe) {
      const start = now + step.startOffsetSec;
      const end = start + step.durationSec;
      if (end > maxEnd) maxEnd = end;

      const osc = context.createOscillator();
      osc.type = step.type;
      osc.frequency.setValueAtTime(step.fromHz, start);
      if (step.toHz !== undefined && step.toHz !== step.fromHz) {
        osc.frequency.exponentialRampToValueAtTime(Math.max(40, step.toHz), end);
      }
      const env = context.createGain();
      env.gain.setValueAtTime(0.0001, start);
      env.gain.linearRampToValueAtTime(step.gain, start + 0.02);
      env.gain.exponentialRampToValueAtTime(0.0001, end);

      osc.connect(env);
      env.connect(master);
      osc.start(start);
      osc.stop(end + 0.015);
      osc.onended = () => {
        try {
          osc.disconnect();
          env.disconnect();
        } catch {
          /* Already disconnected. */
        }
      };
    }

    const cleanupMs = Math.max(90, Math.ceil((maxEnd - now) * 1000) + 60);
    window.setTimeout(() => {
      try {
        master.disconnect();
      } catch {
        /* Already disconnected. */
      }
    }, cleanupMs);
  }

  /** Resets internal state (for unit tests). */
  resetForTest(): void {
    this.stopVoice();
    this.bufferCache.clear();
    if (this.context && typeof this.context.close === "function") {
      void this.context.close().catch(() => {});
    }
    this.context = null;
    this.lastAlertAt = 0;
    this.language = "id";
    this.enabled = loadSoundEnabled();
  }

  private ensureContext(): AudioContext | null {
    if (this.context) return this.context;
    const Ctor = resolveAudioContextCtor();
    if (!Ctor) return null;
    try {
      this.context = new Ctor();
      return this.context;
    } catch {
      return null;
    }
  }
}

export const soundEffects = new SoundEffectsController();
