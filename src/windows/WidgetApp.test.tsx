import { act, fireEvent, render, screen, waitFor } from "@testing-library/react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { LocaleProvider } from "../i18n/LocaleProvider";
import type { SettingsDto, WindowStateEvent } from "../lib/ipc/types";
import {
  DEFAULT_GEOMETRY,
  DEFAULT_SETTINGS,
  DEFAULT_WELLBEING,
  EMPTY_TELEMETRY,
  SAMPLE_TELEMETRY,
} from "../test/fixtures";
import { WidgetApp } from "./WidgetApp";

const mocks = vi.hoisted(() => ({
  fetchTelemetry: vi.fn(),
  windowCommand: vi.fn(),
  widgetSetGeometry: vi.fn(),
  widgetSetExpanded: vi.fn(),
  focusStart: vi.fn(),
  focusStop: vi.fn(),
  listenTelemetryUpdate: vi.fn(),
  listenWindowState: vi.fn(),
  listenSettingsChanged: vi.fn(),
  listenWellbeingUpdate: vi.fn(),
}));

vi.mock("../lib/ipc/commands", async (importOriginal) => {
  const actual = await importOriginal<typeof import("../lib/ipc/commands")>();
  return {
    ...actual,
    isTauriRuntime: () => true,
    fetchTelemetry: mocks.fetchTelemetry,
    fetchVoiceClip: vi.fn().mockResolvedValue(new ArrayBuffer(32)),
    fetchCompanionState: vi.fn().mockRejectedValue(new Error("test-no-companion")),
    windowCommand: mocks.windowCommand,
    widgetSetGeometry: mocks.widgetSetGeometry,
    widgetSetExpanded: mocks.widgetSetExpanded,
    focusStart: mocks.focusStart,
    focusStop: mocks.focusStop,
  };
});

vi.mock("../lib/ipc/events", () => ({
  listenTelemetryUpdate: mocks.listenTelemetryUpdate,
  listenWindowState: mocks.listenWindowState,
  listenSettingsChanged: mocks.listenSettingsChanged,
  listenWellbeingUpdate: mocks.listenWellbeingUpdate,
  listenCompanionUpdate: vi.fn().mockResolvedValue(() => {}),
  listenCompanionAlert: vi.fn().mockResolvedValue(() => {}),
}));

describe("WidgetApp", () => {
  beforeEach(() => {
    for (const mock of Object.values(mocks)) mock.mockReset();
    for (const mock of [
      mocks.listenTelemetryUpdate,
      mocks.listenWindowState,
      mocks.listenSettingsChanged,
      mocks.listenWellbeingUpdate,
    ]) {
      mock.mockResolvedValue(() => {});
    }
    mocks.fetchTelemetry.mockResolvedValue(SAMPLE_TELEMETRY);
    mocks.windowCommand.mockResolvedValue(undefined);
    mocks.widgetSetGeometry.mockResolvedValue(DEFAULT_GEOMETRY);
    mocks.widgetSetExpanded.mockResolvedValue(true);
    mocks.focusStart.mockResolvedValue({
      ...DEFAULT_WELLBEING,
      focus: { active: true, startedAt: 1766230000, activeSeconds: 0 },
    });
    mocks.focusStop.mockResolvedValue(DEFAULT_WELLBEING);
  });

  it("renders live system stats with sparklines and distinguishes N/A from pending", () => {
    render(
      <WidgetApp
        initialTelemetry={SAMPLE_TELEMETRY}
        initialGeometry={DEFAULT_GEOMETRY}
      />,
    );

    const cpu = document.querySelector('[data-metric="cpu"]')!;
    expect(cpu).toHaveAttribute("data-status", "available");
    expect(cpu).toHaveAttribute("data-tone", "normal");
    expect(cpu).toHaveTextContent("38%");
    expect(cpu.querySelector("polyline")).not.toBeNull();

    const ram = document.querySelector('[data-metric="ram"]')!;
    expect(ram).toHaveTextContent("50%");
    expect(ram).toHaveTextContent("8.0 GB / 16.0 GB");

    const temp = document.querySelector('[data-metric="temp"]')!;
    expect(temp).toHaveTextContent("53°C");
    expect(temp).toHaveTextContent("adem ruang AC");
    expect(screen.getByTestId("widget-verdict-badge")).toHaveTextContent(
      "Santuy maksimal",
    );
    expect(screen.getByTestId("widget-verdict-line")).toHaveTextContent(
      /Semua komponen adem ayem/,
    );

    const battery = document.querySelector('[data-metric="battery"]')!;
    expect(battery).toHaveAttribute("data-status", "unavailable");
    expect(battery).toHaveTextContent("N/A");
    expect(battery).toHaveTextContent("Tidak ada hardware");

    const net = document.querySelector('[data-metric="net"]')!;
    expect(net).toHaveTextContent("↓125K ↑23K");
  });

  it("highlights high load metrics with semantic tones and flags break reminders", () => {
    const highLoad = structuredClone(SAMPLE_TELEMETRY);
    highLoad.snapshot.cpu = {
      usagePct: { status: "available", value: 93 },
      frequencyMhz: { status: "available", value: 3600 },
    };
    highLoad.snapshot.memory = {
      usedBytes: { status: "available", value: 13.5 * 1024 ** 3 },
      totalBytes: { status: "available", value: 16 * 1024 ** 3 },
      swapUsedBytes: { status: "available", value: 0 },
      swapTotalBytes: { status: "available", value: 2 * 1024 ** 3 },
    };

    render(
      <WidgetApp
        initialTelemetry={highLoad}
        initialGeometry={DEFAULT_GEOMETRY}
        initialWellbeing={{
          ...DEFAULT_WELLBEING,
          breakSchedule: {
            ...DEFAULT_WELLBEING.breakSchedule,
            reminderPending: true,
          },
        }}
      />,
    );

    expect(document.querySelector('[data-metric="cpu"]')).toHaveAttribute(
      "data-tone",
      "danger",
    );
    expect(document.querySelector('[data-metric="ram"]')).toHaveAttribute(
      "data-tone",
      "warn",
    );
    expect(document.querySelector('[data-metric="screen"]')).toHaveAttribute(
      "data-tone",
      "warn",
    );
    expect(
      screen.getByRole("button", { name: "Waktunya rehat — buka Mode Santai" }),
    ).toBeInTheDocument();
    expect(screen.getByTestId("widget-verdict-badge")).toHaveTextContent(
      "Kerja rodi",
    );
  });

  it("starts and stops focus directly from the widget without opening the dashboard", async () => {
    render(
      <WidgetApp
        initialTelemetry={SAMPLE_TELEMETRY}
        initialGeometry={DEFAULT_GEOMETRY}
        initialWellbeing={DEFAULT_WELLBEING}
      />,
    );

    fireEvent.click(screen.getByRole("button", { name: "Fokus" }));
    await waitFor(() => expect(mocks.focusStart).toHaveBeenCalledTimes(1));
    expect(mocks.windowCommand).not.toHaveBeenCalledWith("open_dashboard");

    const stopBtn = await screen.findByRole("button", { name: "Stop" });
    fireEvent.click(stopBtn);
    await waitFor(() => expect(mocks.focusStop).toHaveBeenCalledTimes(1));
  });

  it("shows today's screen time and applies live wellbeing:update events", async () => {
    let handler:
      | ((state: typeof DEFAULT_WELLBEING) => void)
      | undefined;
    mocks.listenWellbeingUpdate.mockImplementation(
      (next: (state: typeof DEFAULT_WELLBEING) => void) => {
        handler = next;
        return Promise.resolve(() => {});
      },
    );
    render(
      <WidgetApp
        initialTelemetry={SAMPLE_TELEMETRY}
        initialGeometry={DEFAULT_GEOMETRY}
        initialWellbeing={DEFAULT_WELLBEING}
      />,
    );

    const screenTime = document.querySelector('[data-metric="screen"]')!;
    expect(screenTime).toHaveAttribute("data-status", "available");
    expect(screenTime).toHaveTextContent("2j 0m");

    act(() => {
      handler?.({
        ...DEFAULT_WELLBEING,
        today: { ...DEFAULT_WELLBEING.today, activeSeconds: 3_900 },
      });
    });
    expect(screenTime).toHaveTextContent("1j 5m");
  });

  it("switches language live when settings:changed arrives", () => {
    let onSettings: ((next: SettingsDto) => void) | undefined;
    mocks.listenSettingsChanged.mockImplementation(
      (next: (settings: SettingsDto) => void) => {
        onSettings = next;
        return Promise.resolve(() => {});
      },
    );

    render(
      <LocaleProvider initialLanguage="id">
        <WidgetApp
          initialTelemetry={SAMPLE_TELEMETRY}
          initialGeometry={DEFAULT_GEOMETRY}
          initialWellbeing={DEFAULT_WELLBEING}
        />
      </LocaleProvider>,
    );

    expect(document.querySelector('[data-metric="screen"]')).toHaveTextContent(
      "2j 0m",
    );

    act(() => {
      onSettings?.({ ...DEFAULT_SETTINGS, language: "en" });
    });

    expect(document.querySelector('[data-metric="screen"]')).toHaveTextContent(
      "2h 0m",
    );
    expect(
      screen.getByRole("button", { name: "Expand to dashboard" }),
    ).toBeInTheDocument();
  });

  it("shows Paused instead of a fake zero when tracking is disabled", () => {
    render(
      <WidgetApp
        initialTelemetry={SAMPLE_TELEMETRY}
        initialGeometry={DEFAULT_GEOMETRY}
        initialWellbeing={{ ...DEFAULT_WELLBEING, trackingEnabled: false }}
      />,
    );

    const screenTime = document.querySelector('[data-metric="screen"]')!;
    expect(screenTime).toHaveTextContent("Jeda");
    expect(screenTime).not.toHaveTextContent("0m");
  });

  it("keeps all key card metrics visible at minimum width", () => {
    render(
      <WidgetApp
        initialTelemetry={SAMPLE_TELEMETRY}
        initialGeometry={{ ...DEFAULT_GEOMETRY, widthLogical: 320 }}
        initialWellbeing={DEFAULT_WELLBEING}
      />,
    );

    for (const metric of ["screen", "cpu", "ram", "disk", "temp", "battery", "net"]) {
      expect(document.querySelector(`[data-metric="${metric}"]`)).not.toBeNull();
    }
    expect(document.querySelector('[data-metric="screen"]')).toHaveTextContent(
      "2j 0m",
    );
  });

  it("falls back to a solid card without transparency when the session lacks a compositor", () => {
    render(
      <WidgetApp
        initialTelemetry={SAMPLE_TELEMETRY}
        initialGeometry={DEFAULT_GEOMETRY}
        initialWellbeing={DEFAULT_WELLBEING}
        transparencySupported={false}
      />,
    );

    const widget = screen.getByRole("region", { name: "Widget blay.me" });
    expect(widget).toHaveAttribute("data-composited", "false");
    expect(widget.style.opacity).toBe("1");
  });

  it("shows Pending (not N/A) before the first sample arrives", () => {
    mocks.fetchTelemetry.mockReturnValue(new Promise(() => {}));
    render(
      <WidgetApp
        initialTelemetry={EMPTY_TELEMETRY}
        initialGeometry={DEFAULT_GEOMETRY}
      />,
    );

    const cpu = document.querySelector('[data-metric="cpu"]')!;
    expect(cpu).toHaveAttribute("data-status", "pending");
    expect(cpu).toHaveTextContent("Menunggu");
    expect(cpu).not.toHaveTextContent("N/A");
  });

  it("opens the dashboard on a body click and starts dragging from the full header bar", async () => {
    render(
      <WidgetApp
        initialTelemetry={SAMPLE_TELEMETRY}
        initialGeometry={DEFAULT_GEOMETRY}
      />,
    );

    fireEvent.click(screen.getByTestId("widget-body"));
    await waitFor(() => {
      expect(mocks.windowCommand).toHaveBeenCalledWith("open_dashboard");
    });

    fireEvent.pointerDown(screen.getByTestId("widget-drag-handle"), {
      button: 0,
    });
    await waitFor(() => {
      expect(mocks.windowCommand).toHaveBeenCalledWith("start_dragging");
    });
  });

  it("does not open the dashboard when the body gesture is a drag", async () => {
    render(
      <WidgetApp
        initialTelemetry={SAMPLE_TELEMETRY}
        initialGeometry={DEFAULT_GEOMETRY}
      />,
    );

    const body = screen.getByTestId("widget-body");
    fireEvent.pointerDown(body, { button: 0, clientX: 10, clientY: 10 });
    fireEvent.pointerMove(body, { clientX: 40, clientY: 10 });
    fireEvent.pointerUp(body);
    fireEvent.click(body);

    await waitFor(() => {
      expect(mocks.windowCommand).toHaveBeenCalledWith("start_dragging");
    });
    expect(mocks.windowCommand).not.toHaveBeenCalledWith("open_dashboard");
  });

  it("updates opacity and width through widget_set_geometry", async () => {
    mocks.widgetSetGeometry.mockImplementation(async (patch: {
      width?: number;
      opacity?: number;
      alwaysOnTop?: boolean;
    }) => ({
      widthLogical: patch.width ?? DEFAULT_GEOMETRY.widthLogical,
      opacity: patch.opacity ?? DEFAULT_GEOMETRY.opacity,
      alwaysOnTop: patch.alwaysOnTop ?? DEFAULT_GEOMETRY.alwaysOnTop,
    }));
    render(
      <WidgetApp
        initialTelemetry={SAMPLE_TELEMETRY}
        initialGeometry={DEFAULT_GEOMETRY}
      />,
    );

    fireEvent.click(screen.getByRole("button", { name: "Atur widget" }));
    const opacity = screen.getByRole("slider", { name: "Transparan" });
    fireEvent.change(opacity, { target: { value: "80" } });
    await waitFor(() => {
      expect(mocks.widgetSetGeometry).toHaveBeenCalledWith({ opacity: 0.8 });
    });

    const width = screen.getByRole("slider", { name: "Lebar" });
    fireEvent.change(width, { target: { value: "440" } });
    await waitFor(() => {
      expect(mocks.widgetSetGeometry).toHaveBeenCalledWith({ width: 440 });
    });
  });

  it("applies width presets and toggles always-on-top through Rust", async () => {
    mocks.widgetSetGeometry.mockImplementation(async (patch: {
      width?: number;
      opacity?: number;
      alwaysOnTop?: boolean;
    }) => ({
      widthLogical: patch.width ?? DEFAULT_GEOMETRY.widthLogical,
      opacity: patch.opacity ?? DEFAULT_GEOMETRY.opacity,
      alwaysOnTop: patch.alwaysOnTop ?? DEFAULT_GEOMETRY.alwaysOnTop,
    }));
    render(
      <WidgetApp
        initialTelemetry={SAMPLE_TELEMETRY}
        initialGeometry={DEFAULT_GEOMETRY}
      />,
    );

    fireEvent.click(screen.getByRole("button", { name: "Atur widget" }));
    fireEvent.click(screen.getByRole("button", { name: /Lebar \(460 px\)/ }));
    await waitFor(() => {
      expect(mocks.widgetSetGeometry).toHaveBeenCalledWith({ width: 460 });
    });

    fireEvent.click(
      screen.getByRole("button", {
        name: "Tempel widget di atas jendela lain",
      }),
    );
    await waitFor(() => {
      expect(mocks.widgetSetGeometry).toHaveBeenCalledWith({
        alwaysOnTop: false,
      });
    });
  });

  it("collapses into a clickable pill instead of disappearing and expands on click", async () => {
    let onWindowState: ((state: WindowStateEvent) => void) | undefined;
    mocks.listenWindowState.mockImplementation(
      (handler: (state: WindowStateEvent) => void) => {
        onWindowState = handler;
        return Promise.resolve(() => {});
      },
    );

    render(
      <WidgetApp
        initialTelemetry={SAMPLE_TELEMETRY}
        initialGeometry={DEFAULT_GEOMETRY}
      />,
    );
    await waitFor(() => expect(onWindowState).toBeDefined());

    act(() => {
      onWindowState?.({
        displayMode: "floating",
        widget: DEFAULT_GEOMETRY,
        widgetHiddenReasons: [],
        widgetVisible: true,
        widgetCollapsed: true,
        mainVisible: false,
        relaxVisible: false,
      });
    });

    expect(screen.queryByTestId("widget-body")).toBeNull();
    const pill = screen.getByTestId("widget-pill");
    expect(pill).toHaveTextContent("blay.me");

    fireEvent.click(pill);
    await waitFor(() => {
      expect(mocks.windowCommand).toHaveBeenCalledWith("show_widget");
    });
    expect(mocks.windowCommand).not.toHaveBeenCalledWith("open_dashboard");
  });

  it("routes dashboard, relax, and hide actions through Rust commands", async () => {
    render(
      <WidgetApp
        initialTelemetry={SAMPLE_TELEMETRY}
        initialGeometry={DEFAULT_GEOMETRY}
      />,
    );

    fireEvent.click(screen.getByRole("button", { name: "Perluas ke dashboard" }));
    await waitFor(() => {
      expect(mocks.windowCommand).toHaveBeenCalledWith("open_dashboard");
    });

    // Santai Mode stays on the normal desktop (never launches fullscreen Relax)
    fireEvent.click(screen.getByRole("button", { name: "Mode Santai" }));
    expect(mocks.windowCommand).not.toHaveBeenCalledWith("open_relax");

    // Break Sanctuary (Rehat) opens Relax window explicitly on demand
    fireEvent.click(screen.getByRole("button", { name: "Buka Ruang Rehat" }));
    await waitFor(() => {
      expect(mocks.windowCommand).toHaveBeenCalledWith("open_relax");
    });

    fireEvent.click(screen.getByRole("button", { name: "Sembunyikan" }));
    await waitFor(() => {
      expect(mocks.windowCommand).toHaveBeenCalledWith("hide_widget");
    });
  });

  it("starts native right-edge resize and never opens the dashboard from it", async () => {
    render(
      <WidgetApp
        initialTelemetry={SAMPLE_TELEMETRY}
        initialGeometry={DEFAULT_GEOMETRY}
      />,
    );

    const handle = screen.getByTestId("widget-resize-handle");
    fireEvent.pointerDown(handle, { button: 0, clientX: 100, clientY: 20 });
    await waitFor(() => {
      expect(mocks.windowCommand).toHaveBeenCalledWith("start_resize_right");
    });
    expect(mocks.windowCommand).not.toHaveBeenCalledWith("open_dashboard");
  });

  it("suppresses only the click from the drag gesture, not the next click", async () => {
    let now = 1_000;
    const clock = vi.spyOn(Date, "now").mockImplementation(() => now);
    try {
      render(
        <WidgetApp
          initialTelemetry={SAMPLE_TELEMETRY}
          initialGeometry={DEFAULT_GEOMETRY}
        />,
      );
      const body = screen.getByTestId("widget-body");
      fireEvent.pointerDown(body, { button: 0, clientX: 10, clientY: 10 });
      fireEvent.pointerMove(body, { clientX: 40, clientY: 10 });
      now = 1_050;
      fireEvent.pointerUp(body);
      fireEvent.click(body);
      await waitFor(() => {
        expect(mocks.windowCommand).toHaveBeenCalledWith("start_dragging");
      });
      expect(mocks.windowCommand).not.toHaveBeenCalledWith("open_dashboard");

      now = 2_000;
      fireEvent.click(body);
      await waitFor(() => {
        expect(mocks.windowCommand).toHaveBeenCalledWith("open_dashboard");
      });
    } finally {
      clock.mockRestore();
    }
  });

  it("dismisses telemetry fetch errors as well as window errors", async () => {
    mocks.fetchTelemetry.mockRejectedValue(new Error("local engine offline"));
    render(
      <WidgetApp
        initialTelemetry={SAMPLE_TELEMETRY}
        initialGeometry={DEFAULT_GEOMETRY}
      />,
    );
    const alert = await screen.findByRole("alert");
    expect(alert).toHaveTextContent("local engine offline");
    fireEvent.click(
      screen.getByRole("button", { name: "Tutup error widget" }),
    );
    expect(screen.queryByRole("alert")).not.toBeInTheDocument();
  });

  it("applies persisted opacity as CSS alpha", () => {
    const { container } = render(
      <WidgetApp
        initialTelemetry={SAMPLE_TELEMETRY}
        initialGeometry={{ ...DEFAULT_GEOMETRY, opacity: 0.7 }}
      />,
    );
    const widget = container.querySelector('[aria-label="Widget blay.me"]');
    expect(widget).toHaveStyle({ opacity: "0.7" });
  });

  it("renders interactive 3D mascot that reflects live mood and reacts to pokes without opening dashboard", () => {
    render(
      <WidgetApp
        initialTelemetry={SAMPLE_TELEMETRY}
        initialGeometry={DEFAULT_GEOMETRY}
        initialWellbeing={DEFAULT_WELLBEING}
      />,
    );

    const mascot = screen.getByRole("button", { name: "Sapa maskot blay.me" });
    expect(mascot).toHaveAttribute("data-mood", "chill");

    fireEvent.click(mascot);
    expect(mascot).toHaveAttribute("data-reaction", "celebrate");
    expect(screen.getByTestId("widget-verdict-line")).toHaveTextContent(
      /Satu bug kelar/,
    );
    // Clicking the mascot opens the side-by-side Companion Panel without opening the dashboard
    expect(screen.getByTestId("companion-panel")).toBeInTheDocument();
    expect(mocks.widgetSetExpanded).toHaveBeenCalledWith(true);
    expect(mocks.windowCommand).not.toHaveBeenCalledWith("open_dashboard");
  });

  it("toggles mascot sound mute directly from the widget header without opening dashboard", () => {
    render(
      <WidgetApp
        initialTelemetry={SAMPLE_TELEMETRY}
        initialGeometry={DEFAULT_GEOMETRY}
        initialWellbeing={DEFAULT_WELLBEING}
      />,
    );

    const muteBtn = screen.getByRole("button", {
      name: "Suara maskot aktif (klik untuk bisukan)",
    });
    fireEvent.click(muteBtn);

    const unmuteBtn = screen.getByRole("button", {
      name: "Suara dibisukan — aman buat meeting",
    });
    expect(unmuteBtn).toBeInTheDocument();
    fireEvent.click(unmuteBtn);
    expect(
      screen.getByRole("button", {
        name: "Suara maskot aktif (klik untuk bisukan)",
      }),
    ).toBeInTheDocument();
    expect(mocks.windowCommand).not.toHaveBeenCalledWith("open_dashboard");
  });

  it("supports coffee treat, pat, mood check-in, and 15s breathing buddy without opening dashboard", () => {
    window.localStorage.clear();
    render(
      <WidgetApp
        initialTelemetry={SAMPLE_TELEMETRY}
        initialGeometry={DEFAULT_GEOMETRY}
        initialWellbeing={DEFAULT_WELLBEING}
      />,
    );

    const mascot = screen.getByRole("button", { name: "Sapa maskot blay.me" });
    fireEvent.click(screen.getByRole("button", { name: "Traktir kopi untuk maskot" }));
    expect(mascot).toHaveAttribute("data-reaction", "coffee");
    expect(screen.getByTestId("widget-verdict-line")).toHaveTextContent(
      /Makasih kopinya Bos/,
    );

    fireEvent.click(screen.getByRole("button", { name: "Elus maskot" }));
    expect(mascot).toHaveAttribute("data-reaction", "love");

    fireEvent.click(screen.getByRole("button", { name: "Check-in mood hari ini" }));
    expect(screen.getByTestId("widget-checkin")).toBeInTheDocument();
    fireEvent.click(screen.getByRole("button", { name: "Mumet" }));
    expect(screen.getByTestId("widget-verdict-line")).toHaveTextContent(
      /napas 15 detik/,
    );

    fireEvent.click(screen.getByRole("button", { name: "Napas 15d" }));
    expect(screen.getByTestId("widget-breathing-guide")).toHaveTextContent(
      /Tarik napas pelan/,
    );
    fireEvent.click(screen.getByRole("button", { name: "Cukup" }));
    expect(screen.queryByTestId("widget-breathing-guide")).toBeNull();
    expect(mocks.windowCommand).not.toHaveBeenCalledWith("open_dashboard");
  });
});
