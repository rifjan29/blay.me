import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

const ipcMocks = vi.hoisted(() => ({
  isTauriRuntime: vi.fn(() => false),
  fetchVoiceClip: vi.fn(),
}));

vi.mock("./ipc/commands", () => ({
  isTauriRuntime: ipcMocks.isTauriRuntime,
  fetchVoiceClip: ipcMocks.fetchVoiceClip,
}));

import {
  loadSoundEnabled,
  saveSoundEnabled,
  soundEffects,
} from "./soundEffects";

class FakeParam {
  setValueAtTime = vi.fn();
  linearRampToValueAtTime = vi.fn();
  exponentialRampToValueAtTime = vi.fn();
}

class FakeOscillator {
  type: OscillatorType = "sine";
  frequency = new FakeParam();
  onended: (() => void) | null = null;
  connect = vi.fn();
  disconnect = vi.fn();
  start = vi.fn();
  stop = vi.fn();
}

class FakeBufferSource {
  buffer: AudioBuffer | null = null;
  onended: (() => void) | null = null;
  connect = vi.fn();
  disconnect = vi.fn();
  start = vi.fn();
  stop = vi.fn();
}

class FakeGain {
  gain = new FakeParam();
  connect = vi.fn();
  disconnect = vi.fn();
}

class FakeAudioContext {
  static instances: FakeAudioContext[] = [];
  state: AudioContextState = "running";
  currentTime = 0;
  destination = {};
  oscillators: FakeOscillator[] = [];
  bufferSources: FakeBufferSource[] = [];
  resume = vi.fn().mockResolvedValue(undefined);
  close = vi.fn().mockResolvedValue(undefined);
  decodeAudioData = vi.fn(async () => ({ duration: 1.8 }) as AudioBuffer);

  constructor() {
    FakeAudioContext.instances.push(this);
  }

  createOscillator() {
    const osc = new FakeOscillator();
    this.oscillators.push(osc);
    return osc;
  }

  createBufferSource() {
    const src = new FakeBufferSource();
    this.bufferSources.push(src);
    return src;
  }

  createGain() {
    return new FakeGain();
  }
}

describe("soundEffects", () => {
  beforeEach(() => {
    window.localStorage.clear();
    FakeAudioContext.instances = [];
    ipcMocks.isTauriRuntime.mockReturnValue(false);
    ipcMocks.fetchVoiceClip.mockReset();
    vi.stubGlobal("AudioContext", FakeAudioContext);
    soundEffects.resetForTest();
  });

  afterEach(() => {
    vi.unstubAllGlobals();
    vi.restoreAllMocks();
  });

  it("plays gentle fallback chimes in non-Tauri preview mode", () => {
    expect(FakeAudioContext.instances).toHaveLength(0);
    expect(soundEffects.play("blay_greet")).toBe(true);
    expect(FakeAudioContext.instances).toHaveLength(1);
    expect(FakeAudioContext.instances[0]!.oscillators.length).toBeGreaterThanOrEqual(2);
  });

  it("loads, decodes, caches embedded voice clips in Tauri runtime and stops on mute", async () => {
    ipcMocks.isTauriRuntime.mockReturnValue(true);
    ipcMocks.fetchVoiceClip.mockResolvedValue(new ArrayBuffer(64));

    soundEffects.setLanguage("id");
    expect(soundEffects.play("blay_greet")).toBe(true);

    await vi.waitFor(() => {
      expect(ipcMocks.fetchVoiceClip).toHaveBeenCalledWith("id", "blay_greet");
      expect(FakeAudioContext.instances[0]!.bufferSources).toHaveLength(1);
      expect(FakeAudioContext.instances[0]!.bufferSources[0]!.start).toHaveBeenCalled();
    });

    // Second call uses in-memory decoded cache without re-fetching IPC bytes
    soundEffects.play("blay_greet");
    await vi.waitFor(() => {
      expect(FakeAudioContext.instances[0]!.bufferSources).toHaveLength(2);
    });
    expect(ipcMocks.fetchVoiceClip).toHaveBeenCalledTimes(1);

    // Muting immediately cuts off active voice playback
    const activeSrc = FakeAudioContext.instances[0]!.bufferSources[1]!;
    soundEffects.setEnabled(false);
    expect(activeSrc.stop).toHaveBeenCalledTimes(1);
  });

  it("respects mute toggle and persists preference to localStorage", () => {
    soundEffects.setEnabled(false);
    expect(loadSoundEnabled()).toBe(false);
    expect(soundEffects.play("wink")).toBe(false);
    expect(FakeAudioContext.instances).toHaveLength(0);

    saveSoundEnabled(true);
    soundEffects.setEnabled(true);
    expect(loadSoundEnabled()).toBe(true);
    expect(soundEffects.play("annoyed")).toBe(true);
    expect(FakeAudioContext.instances).toHaveLength(1);
  });

  it("rate-limits automatic alert chimes with a cooldown", () => {
    const nowSpy = vi.spyOn(Date, "now");
    nowSpy.mockReturnValue(1_000_000);
    expect(soundEffects.play("alert")).toBe(true);

    nowSpy.mockReturnValue(1_010_000);
    expect(soundEffects.play("alert")).toBe(false);

    nowSpy.mockReturnValue(1_000_000 + 5 * 60 * 1000 + 1);
    expect(soundEffects.play("alert")).toBe(true);
  });
});
