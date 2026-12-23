import { useCallback, useEffect, useState } from "react";
import {
  widgetSetExpanded,
  widgetSetGeometry,
  windowCommand,
} from "../lib/ipc/commands";
import { errorMessage } from "../lib/ipc/errors";
import { listenSettingsChanged, listenWindowState } from "../lib/ipc/events";
import type {
  WidgetGeometryDto,
  WidgetGeometryInput,
  WindowAction,
  WindowStateEvent,
} from "../lib/ipc/types";

export const WIDGET_WIDTH_MIN = 320;
export const WIDGET_WIDTH_MAX = 640;
export const WIDGET_OPACITY_MIN = 60;
export const WIDGET_OPACITY_MAX = 100;

/** The three resize presets defined by blay-core (logical pixels). */
export const WIDGET_WIDTH_PRESETS = [
  { id: "compact", label: "Compact", width: 340 },
  { id: "standard", label: "Standard", width: 380 },
  { id: "wide", label: "Wide", width: 460 },
] as const;

export function clampWidth(value: number): number {
  if (!Number.isFinite(value)) return WIDGET_WIDTH_MIN;
  return Math.round(
    Math.min(WIDGET_WIDTH_MAX, Math.max(WIDGET_WIDTH_MIN, value)),
  );
}

export function clampOpacityPercent(value: number): number {
  if (!Number.isFinite(value)) return WIDGET_OPACITY_MIN;
  return Math.round(
    Math.min(WIDGET_OPACITY_MAX, Math.max(WIDGET_OPACITY_MIN, value)),
  );
}

export interface WindowManagerState {
  geometry: WidgetGeometryDto;
  windowState: WindowStateEvent | null;
  busyAction: string | null;
  error: string | null;
  clearError: () => void;
  startDragging: () => void;
  resizeRight: () => void;
  openDashboard: () => void;
  hideWidget: () => void;
  showWidget: () => void;
  openRelax: () => void;
  closeRelax: () => void;
  minimizeToWidget: () => void;
  quit: () => void;
  setWidth: (logicalWidth: number) => void;
  setOpacityPercent: (percent: number) => void;
  setAlwaysOnTop: (enabled: boolean) => void;
  toggleAlwaysOnTop: () => void;
  setWidgetExpanded: (expanded: boolean) => void;
}

/**
 * All window and widget operations go through validated Rust commands. The
 * hook listens to `window:state` and `settings:changed` so every window and the
 * tray stay consistent.
 */
export function useWindowManager(
  initialGeometry: WidgetGeometryDto,
): WindowManagerState {
  const [geometry, setGeometry] = useState<WidgetGeometryDto>(initialGeometry);
  const [windowState, setWindowState] = useState<WindowStateEvent | null>(null);
  const [busyAction, setBusyAction] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    let active = true;
    let stopWindow: (() => void) | undefined;
    let stopSettings: (() => void) | undefined;

    listenWindowState((state) => {
      if (!active) return;
      setWindowState(state);
      setGeometry(state.widget);
    })
      .then((stop) => {
        if (active) stopWindow = stop;
        else stop();
      })
      .catch(() => {
        /* Browser preview mode has no event bridge. */
      });

    listenSettingsChanged((settings) => {
      if (!active) return;
      setGeometry((previous) => ({
        ...previous,
        opacity: settings.widgetOpacity,
        alwaysOnTop: settings.widgetAlwaysOnTop,
      }));
    })
      .then((stop) => {
        if (active) stopSettings = stop;
        else stop();
      })
      .catch(() => {
        /* Browser preview mode has no event bridge. */
      });

    return () => {
      active = false;
      stopWindow?.();
      stopSettings?.();
    };
  }, []);

  const run = useCallback(
    async (label: string, operation: () => Promise<void>) => {
      setBusyAction(label);
      setError(null);
      try {
        await operation();
      } catch (cause) {
        setError(errorMessage(cause));
      } finally {
        setBusyAction(null);
      }
    },
    [],
  );

  const command = useCallback(
    (action: WindowAction) => {
      void run(action, () => windowCommand(action));
    },
    [run],
  );

  const applyGeometry = useCallback(
    (label: string, patch: WidgetGeometryInput) => {
      void run(label, async () => {
        const result = await widgetSetGeometry(patch);
        setGeometry(result);
      });
    },
    [run],
  );

  const setWidth = useCallback(
    (logicalWidth: number) => {
      applyGeometry("width", { width: clampWidth(logicalWidth) });
    },
    [applyGeometry],
  );

  const setOpacityPercent = useCallback(
    (percent: number) => {
      const rounded = clampOpacityPercent(percent);
      applyGeometry("opacity", { opacity: rounded / 100 });
    },
    [applyGeometry],
  );

  const setAlwaysOnTop = useCallback(
    (enabled: boolean) => {
      applyGeometry("alwaysOnTop", { alwaysOnTop: enabled });
    },
    [applyGeometry],
  );

  const toggleAlwaysOnTop = useCallback(() => {
    setAlwaysOnTop(!geometry.alwaysOnTop);
  }, [geometry.alwaysOnTop, setAlwaysOnTop]);

  const setWidgetExpanded = useCallback(
    (expanded: boolean) => {
      void run("expand", async () => {
        if (typeof widgetSetExpanded === "function") {
          await widgetSetExpanded(expanded);
        }
      });
    },
    [run],
  );

  return {
    geometry,
    windowState,
    busyAction,
    error,
    clearError: () => setError(null),
    startDragging: () => command("start_dragging"),
    resizeRight: () => command("start_resize_right"),
    openDashboard: () => command("open_dashboard"),
    hideWidget: () => command("hide_widget"),
    showWidget: () => command("show_widget"),
    openRelax: () => command("open_relax"),
    closeRelax: () => command("close_relax"),
    minimizeToWidget: () => command("minimize_to_widget"),
    quit: () => command("quit"),
    setWidth,
    setOpacityPercent,
    setAlwaysOnTop,
    toggleAlwaysOnTop,
    setWidgetExpanded,
  };
}
