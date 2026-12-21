import { useEffect, useState } from "react";
import { fetchTelemetry } from "../lib/ipc/commands";
import { errorMessage } from "../lib/ipc/errors";
import { listenTelemetryUpdate } from "../lib/ipc/events";
import type { TelemetryUpdateDto } from "../lib/ipc/types";

export interface TelemetryState {
  telemetry: TelemetryUpdateDto | null;
  error: string | null;
  clearError: () => void;
}

function isNewer(next: TelemetryUpdateDto, current: TelemetryUpdateDto | null): boolean {
  if (!current) return true;
  return next.snapshot.updatedAt >= current.snapshot.updatedAt;
}

/**
 * Subscribes to throttled `telemetry:update` events and loads the latest
 * snapshot once on mount. The frontend never polls sensor APIs.
 */
export function useTelemetry(initial?: TelemetryUpdateDto): TelemetryState {
  const [state, setState] = useState<Omit<TelemetryState, "clearError">>({
    telemetry: initial ?? null,
    error: null,
  });

  useEffect(() => {
    let active = true;
    let unlisten: (() => void) | undefined;

    const apply = (next: TelemetryUpdateDto) => {
      if (!active) return;
      setState((previous) => {
        if (!isNewer(next, previous.telemetry)) return previous;
        return { telemetry: next, error: null };
      });
    };

    listenTelemetryUpdate(apply)
      .then((stop) => {
        if (active) unlisten = stop;
        else stop();
      })
      .catch(() => {
        /* Event bridge errors surface through the initial fetch below. */
      });

    fetchTelemetry()
      .then(apply)
      .catch((cause: unknown) => {
        if (active) {
          setState((previous) => ({
            ...previous,
            error: errorMessage(cause),
          }));
        }
      });

    return () => {
      active = false;
      unlisten?.();
    };
  }, []);

  const clearError = () => {
    setState((previous) =>
      previous.error === null ? previous : { ...previous, error: null },
    );
  };

  return { ...state, clearError };
}
