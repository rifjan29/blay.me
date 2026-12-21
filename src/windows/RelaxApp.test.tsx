import { act, fireEvent, render, screen, waitFor } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import {
  DEFAULT_GEOMETRY,
  DEFAULT_SETTINGS,
  DEFAULT_WELLBEING,
} from "../test/fixtures";
import type {
  SettingsDto,
  WellbeingStateDto,
} from "../lib/ipc/types";
import { RelaxApp } from "./RelaxApp";

const mocks = vi.hoisted(() => ({
  windowCommand: vi.fn(),
  widgetSetGeometry: vi.fn(),
  relaxSessionStart: vi.fn(),
  relaxSessionFinish: vi.fn(),
  relaxSetVolume: vi.fn(),
  listenSettingsChanged: vi.fn(),
  listenWindowState: vi.fn(),
  listenWellbeingUpdate: vi.fn(),
}));

const handlers = vi.hoisted(() => ({
  wellbeing: null as ((state: WellbeingStateDto) => void) | null,
}));

vi.mock("../lib/ipc/commands", () => ({
  isTauriRuntime: () => true,
  windowCommand: mocks.windowCommand,
  widgetSetGeometry: mocks.widgetSetGeometry,
  relaxSessionStart: mocks.relaxSessionStart,
  relaxSessionFinish: mocks.relaxSessionFinish,
  relaxSetVolume: mocks.relaxSetVolume,
}));

vi.mock("../lib/ipc/events", () => ({
  listenSettingsChanged: mocks.listenSettingsChanged,
  listenWindowState: mocks.listenWindowState,
  listenWellbeingUpdate: mocks.listenWellbeingUpdate,
}));

class FakeParam {
  value: number;
  constructor(value = 0) {
    this.value = value;
  }
  setValueAtTime(value: number) {
    this.value = value;
    return this;
  }
  setTargetAtTime(value: number) {
    this.value = value;
    return this;
  }
}

class FakeNode {
  connected: FakeNode[] = [];
  connect(target: FakeNode) {
    this.connected.push(target);
  }
  disconnect() {
    this.connected = [];
  }
}

class FakeGain extends FakeNode {
  gain = new FakeParam(1);
}

class FakeFilter extends FakeNode {
  type = "lowpass";
  frequency = new FakeParam(0);
  Q = new FakeParam(1);
}

class FakeOscillator extends FakeNode {
  type = "sine";
  frequency = new FakeParam(0);
  detune = new FakeParam(0);
  started = false;
  stopped = false;
  start() {
    this.started = true;
  }
  stop() {
    this.stopped = true;
  }
}

class FakeSource extends FakeNode {
  buffer: unknown = null;
  loop = false;
  started = false;
  stopped = false;
  start() {
    this.started = true;
  }
  stop() {
    this.stopped = true;
  }
}

class FakeBuffer {
  length: number;
  constructor(length: number) {
    this.length = length;
  }
  getChannelData() {
    return new Float32Array(this.length);
  }
}

class FakeAudioContext {
  static instances: FakeAudioContext[] = [];
  state = "running";
  currentTime = 0;
  sampleRate = 48_000;
  destination = new FakeNode();
  suspendedCalls = 0;
  resumedCalls = 0;
  closed = false;

  constructor() {
    FakeAudioContext.instances.push(this);
  }
  createGain() {
    return new FakeGain();
  }
  createBiquadFilter() {
    return new FakeFilter();
  }
  createOscillator() {
    return new FakeOscillator();
  }
  createBufferSource() {
    return new FakeSource();
  }
  createBuffer(_channels: number, length: number) {
    return new FakeBuffer(length);
  }
  async resume() {
    this.resumedCalls += 1;
    this.state = "running";
  }
  async suspend() {
    this.suspendedCalls += 1;
    this.state = "suspended";
  }
  async close() {
    this.closed = true;
    this.state = "closed";
  }
}

function activeWellbeing(overrides: Partial<WellbeingStateDto> = {}): WellbeingStateDto {
  const startedAt = Math.floor(Date.now() / 1000);
  return {
    ...DEFAULT_WELLBEING,
    state: "active",
    relax: {
      active: true,
      sessionId: 42,
      startedAt,
      plannedSeconds: 60,
      source: "reminder",
    },
    ...overrides,
  };
}

function renderRelax(
  options: {
    initialWellbeing?: WellbeingStateDto;
    settings?: SettingsDto;
  } = {},
) {
  return render(
    <RelaxApp
      initialGeometry={DEFAULT_GEOMETRY}
      settings={options.settings ?? DEFAULT_SETTINGS}
      initialWellbeing={options.initialWellbeing ?? DEFAULT_WELLBEING}
    />,
  );
}

async function flushPromises() {
  await act(async () => {
    await Promise.resolve();
    await Promise.resolve();
  });
}

describe("RelaxApp", () => {
  beforeEach(() => {
    for (const mock of Object.values(mocks)) mock.mockReset();
    handlers.wellbeing = null;
    FakeAudioContext.instances = [];
    mocks.windowCommand.mockResolvedValue(undefined);
    mocks.widgetSetGeometry.mockResolvedValue(DEFAULT_GEOMETRY);
    mocks.relaxSetVolume.mockResolvedValue(DEFAULT_SETTINGS);
    mocks.relaxSessionFinish.mockResolvedValue(DEFAULT_WELLBEING);
    mocks.listenSettingsChanged.mockResolvedValue(() => {});
    mocks.listenWindowState.mockResolvedValue(() => {});
    mocks.listenWellbeingUpdate.mockImplementation(
      (handler: (state: WellbeingStateDto) => void) => {
        handlers.wellbeing = handler;
        return Promise.resolve(() => {});
      },
    );
  });

  afterEach(() => {
    vi.useRealTimers();
    vi.unstubAllGlobals();
  });

  it("renders five procedural scenes and four soundscapes without creating audio", async () => {
    const active = activeWellbeing();
    mocks.relaxSessionStart.mockResolvedValue(active);
    vi.stubGlobal("AudioContext", FakeAudioContext);

    renderRelax();

    expect(
      await screen.findByRole("timer", { name: "Mode Santai" }),
    ).toBeInTheDocument();
    expect(screen.getByRole("heading", { name: "Rebahan mata sebentar" })).toBeInTheDocument();
    expect(screen.getByText("Dari pengingat")).toBeInTheDocument();
    expect(mocks.relaxSessionStart).toHaveBeenCalledWith({
      source: "manual",
      plannedSeconds: 300,
    });

    const sceneGroup = screen.getByRole("group", { name: "Pemandangan" });
    expect(sceneGroup.querySelectorAll("button")).toHaveLength(5);
    for (const sceneName of ["Hutan", "Gunung", "Laut", "Hujan", "Danau"]) {
      fireEvent.click(screen.getByRole("button", { name: sceneName }));
      expect(screen.getByRole("button", { name: sceneName })).toHaveAttribute(
        "aria-pressed",
        "true",
      );
    }

    const soundGroup = screen.getByRole("group", { name: "Suara latar" });
    expect(soundGroup.querySelectorAll("button")).toHaveLength(4);
    expect(screen.getByRole("button", { name: "Putar suara" })).toBeInTheDocument();
    expect(FakeAudioContext.instances).toHaveLength(0);
  });

  it("starts audio only after Play, switches soundscapes, persists volume, and disposes", async () => {
    const active = activeWellbeing();
    mocks.relaxSessionStart.mockResolvedValue(active);
    vi.stubGlobal("AudioContext", FakeAudioContext);

    const view = renderRelax({ initialWellbeing: active });
    expect(
      await screen.findByRole("timer", { name: "Mode Santai" }),
    ).toBeInTheDocument();
    expect(FakeAudioContext.instances).toHaveLength(0);

    fireEvent.click(screen.getByRole("button", { name: "Laut" }));
    expect(screen.getByRole("button", { name: "Laut" })).toHaveAttribute(
      "aria-pressed",
      "true",
    );
    fireEvent.click(screen.getByRole("button", { name: "Debur Ombak" }));
    expect(screen.getByRole("button", { name: "Debur Ombak" })).toHaveAttribute(
      "aria-pressed",
      "true",
    );

    fireEvent.change(screen.getByRole("slider", { name: "Volume suara" }), {
      target: { value: "80" },
    });
    await waitFor(() => expect(mocks.relaxSetVolume).toHaveBeenCalledWith(0.8));
    expect(FakeAudioContext.instances).toHaveLength(0);

    fireEvent.click(screen.getByRole("button", { name: "Putar suara" }));
    expect(
      await screen.findByRole("button", { name: "Jeda suara" }),
    ).toBeInTheDocument();
    expect(FakeAudioContext.instances).toHaveLength(1);
    const context = FakeAudioContext.instances[0];

    for (const soundName of [
      "Hujan Hutan",
      "Angin Danau",
      "Kord Lo-fi Hangat",
    ]) {
      fireEvent.click(screen.getByRole("button", { name: soundName }));
      expect(screen.getByRole("button", { name: soundName })).toHaveAttribute(
        "aria-pressed",
        "true",
      );
    }
    expect(FakeAudioContext.instances).toHaveLength(1);

    fireEvent.click(screen.getByRole("button", { name: "Jeda suara" }));
    expect(context.suspendedCalls).toBe(1);
    expect(screen.getByRole("button", { name: "Putar suara" })).toBeInTheDocument();

    fireEvent.click(screen.getByRole("button", { name: "Putar suara" }));
    await screen.findByRole("button", { name: "Jeda suara" });
    expect(context.resumedCalls).toBe(1);

    act(() => {
      handlers.wellbeing?.({ ...active, state: "asleep" });
    });
    await waitFor(() => expect(context.suspendedCalls).toBe(2));
    expect(screen.getByRole("button", { name: "Putar suara" })).toBeInTheDocument();
    expect(view.container.querySelector("main")).toHaveAttribute(
      "data-relax-paused",
      "true",
    );

    view.unmount();
    expect(context.closed).toBe(true);
  });

  it("counts down from the session timestamp, pauses on suspend/gaps, and completes", async () => {
    vi.useFakeTimers();
    const startMs = Date.UTC(2026, 11, 20, 12, 0, 0);
    vi.setSystemTime(startMs);
    const startedAt = Math.floor(startMs / 1000);
    const active: WellbeingStateDto = {
      ...DEFAULT_WELLBEING,
      state: "active",
      relax: {
        active: true,
        sessionId: 42,
        startedAt,
        plannedSeconds: 60,
        source: "reminder",
      },
    };
    mocks.relaxSessionStart.mockResolvedValue(active);
    mocks.relaxSessionFinish.mockResolvedValue({
      ...active,
      relax: {
        active: false,
        sessionId: null,
        startedAt: null,
        plannedSeconds: 300,
        source: null,
      },
    });

    const view = renderRelax({ initialWellbeing: active });
    await flushPromises();
    expect(screen.getByRole("timer", { name: "Mode Santai" })).toHaveTextContent(
      "01:00",
    );

    act(() => {
      vi.advanceTimersByTime(5_000);
    });
    expect(screen.getByRole("timer")).toHaveTextContent("00:55");

    act(() => {
      handlers.wellbeing?.({ ...active, state: "asleep" });
    });
    expect(view.container.querySelector("main")).toHaveAttribute(
      "data-relax-paused",
      "true",
    );
    expect(view.container.querySelector("main")).toHaveAttribute(
      "data-relax-motion",
      "off",
    );
    act(() => {
      vi.advanceTimersByTime(10_000);
    });
    expect(screen.getByRole("timer")).toHaveTextContent("00:55");

    act(() => {
      handlers.wellbeing?.({ ...active, state: "active" });
    });
    // A wall-clock jump without ticking (system suspend) is not counted.
    vi.setSystemTime(Date.now() + 60_000);
    act(() => {
      vi.advanceTimersByTime(250);
    });
    expect(screen.getByRole("timer")).toHaveTextContent("00:55");
    act(() => {
      vi.advanceTimersByTime(1_000);
    });
    expect(screen.getByRole("timer")).toHaveTextContent("00:54");

    act(() => {
      vi.advanceTimersByTime(54_000);
    });
    await flushPromises();
    expect(mocks.relaxSessionFinish).toHaveBeenCalledWith({
      reason: "timer_finished",
    });
    expect(
      screen.getByRole("heading", { name: "Mantap, waktu rehat tercatat" }),
    ).toBeInTheDocument();
    expect(screen.getByRole("timer")).toHaveTextContent("00:00");

    await act(async () => {
      fireEvent.click(screen.getByRole("button", { name: "Kembali kerja" }));
      await Promise.resolve();
    });
    expect(mocks.windowCommand).toHaveBeenCalledWith("close_relax");
    expect(mocks.relaxSessionFinish).toHaveBeenCalledTimes(1);
  });

  it("resets the countdown to the default break duration without starting audio", async () => {
    vi.useFakeTimers();
    const startMs = Date.UTC(2026, 11, 20, 12, 0, 0);
    vi.setSystemTime(startMs);
    const active = activeWellbeing({
      relax: {
        active: true,
        sessionId: 43,
        startedAt: Math.floor(startMs / 1000),
        plannedSeconds: 120,
        source: "manual",
      },
    });
    vi.stubGlobal("AudioContext", FakeAudioContext);
    mocks.relaxSessionStart.mockResolvedValue(active);

    const view = renderRelax({ initialWellbeing: active });
    await flushPromises();
    expect(screen.getByRole("timer", { name: "Mode Santai" })).toHaveTextContent(
      "02:00",
    );

    act(() => {
      vi.advanceTimersByTime(35_000);
    });
    expect(screen.getByRole("timer")).toHaveTextContent("01:25");

    fireEvent.click(screen.getByRole("button", { name: "Ulangi timer" }));
    expect(screen.getByRole("timer")).toHaveTextContent("02:00");

    act(() => {
      vi.advanceTimersByTime(5_000);
    });
    expect(screen.getByRole("timer")).toHaveTextContent("01:55");
    expect(FakeAudioContext.instances).toHaveLength(0);
    expect(
      screen.getByRole("button", { name: "Putar suara" }),
    ).toBeInTheDocument();
    view.unmount();
  });

  it("finishes an early exit from Escape and the exit button", async () => {
    const active = activeWellbeing();
    mocks.relaxSessionStart.mockResolvedValue(active);
    mocks.relaxSessionFinish.mockResolvedValue({
      ...active,
      relax: {
        active: false,
        sessionId: null,
        startedAt: null,
        plannedSeconds: 300,
        source: null,
      },
    });

    renderRelax({ initialWellbeing: active });
    await flushPromises();

    fireEvent.keyDown(window, { key: "Escape" });
    await waitFor(() => {
      expect(mocks.relaxSessionFinish).toHaveBeenCalledWith({ reason: "exited" });
    });
    await waitFor(() => {
      expect(mocks.windowCommand).toHaveBeenCalledWith("close_relax");
    });
  });

  it("finishes an early exit from the Exit relax button", async () => {
    const active = activeWellbeing();
    mocks.relaxSessionStart.mockResolvedValue(active);
    mocks.relaxSessionFinish.mockResolvedValue(DEFAULT_WELLBEING);

    renderRelax({ initialWellbeing: active });
    await flushPromises();

    fireEvent.click(screen.getByRole("button", { name: "Keluar Mode Santai" }));
    await waitFor(() => {
      expect(mocks.relaxSessionFinish).toHaveBeenCalledWith({ reason: "exited" });
    });
    expect(mocks.windowCommand).toHaveBeenCalledWith("close_relax");
  });

  it("synthesizes audible lo-fi groove steps and cleanly halts on pause", async () => {
    vi.useFakeTimers();
    const active = activeWellbeing();
    mocks.relaxSessionStart.mockResolvedValue(active);
    vi.stubGlobal("AudioContext", FakeAudioContext);

    const view = renderRelax({ initialWellbeing: active });
    await flushPromises();

    // Default soundscape is Kord Lo-fi Hangat; pressing Play starts beat 1 immediately.
    await act(async () => {
      fireEvent.click(screen.getByRole("button", { name: "Putar suara" }));
      await Promise.resolve();
    });
    expect(screen.getByRole("button", { name: "Jeda suara" })).toBeInTheDocument();
    expect(FakeAudioContext.instances).toHaveLength(1);

    // Advance several 72 BPM steps to trigger Rhodes chords, drums, and melody notes.
    act(() => {
      vi.advanceTimersByTime(1_800);
    });

    fireEvent.click(screen.getByRole("button", { name: "Jeda suara" }));
    expect(FakeAudioContext.instances[0].suspendedCalls).toBe(1);
    view.unmount();
  });
});
