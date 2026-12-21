import { useCallback, useEffect, useState } from "react";
import {
  deleteWellbeingHistory,
  dismissBreak,
  fetchWellbeingState,
  focusStart as requestFocusStart,
  focusStop as requestFocusStop,
  snoozeBreak,
  startBreak,
} from "../lib/ipc/commands";
import { errorMessage } from "../lib/ipc/errors";
import { listenWellbeingUpdate } from "../lib/ipc/events";
import type { WellbeingStateDto } from "../lib/ipc/types";

export type WellbeingAction =
  | "startBreak"
  | "snooze"
  | "dismiss"
  | "focusStart"
  | "focusStop"
  | "deleteHistory";

export interface WellbeingController {
  wellbeing: WellbeingStateDto;
  busy: WellbeingAction | null;
  error: string | null;
  clearError: () => void;
  startBreak: () => Promise<boolean>;
  snooze: () => Promise<boolean>;
  dismiss: () => Promise<boolean>;
  focusStart: () => Promise<boolean>;
  focusStop: () => Promise<boolean>;
  deleteHistory: () => Promise<boolean>;
}

/** Cached wellbeing state from bootstrap plus `wellbeing:update` broadcasts. */
export function useWellbeing(initial: WellbeingStateDto): WellbeingController {
  const [wellbeing, setWellbeing] = useState<WellbeingStateDto>(initial);
  const [busy, setBusy] = useState<WellbeingAction | null>(null);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    let active = true;
    let unlisten: (() => void) | undefined;
    listenWellbeingUpdate((next) => {
      if (active) setWellbeing(next);
    })
      .then((stop) => {
        if (active) unlisten = stop;
        else stop();
      })
      .catch(() => {
        /* Browser preview mode has no event bridge. */
      });
    return () => {
      active = false;
      unlisten?.();
    };
  }, []);

  const run = useCallback(
    async (
      action: WellbeingAction,
      operation: () => Promise<WellbeingStateDto>,
    ): Promise<boolean> => {
      setBusy(action);
      setError(null);
      try {
        setWellbeing(await operation());
        return true;
      } catch (cause) {
        setError(errorMessage(cause));
        return false;
      } finally {
        setBusy(null);
      }
    },
    [],
  );

  const beginBreak = useCallback(async (): Promise<boolean> => {
    setBusy("startBreak");
    setError(null);
    try {
      await startBreak();
      setWellbeing(await fetchWellbeingState());
      return true;
    } catch (cause) {
      setError(errorMessage(cause));
      return false;
    } finally {
      setBusy(null);
    }
  }, []);

  return {
    wellbeing,
    busy,
    error,
    clearError: () => setError(null),
    startBreak: beginBreak,
    snooze: () => run("snooze", snoozeBreak),
    dismiss: () => run("dismiss", dismissBreak),
    focusStart: () => run("focusStart", requestFocusStart),
    focusStop: () => run("focusStop", requestFocusStop),
    deleteHistory: () => run("deleteHistory", deleteWellbeingHistory),
  };
}
